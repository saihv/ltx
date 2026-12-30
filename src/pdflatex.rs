//! Documents for pdfLaTeX, typeset in this process.
//!
//! The engine sees a world of our making. It finds the project's files where they are,
//! edits that nobody has saved, and all of TeX Live, a package at a time. What it writes
//! stays in memory. No document can touch the disk, or start a program.

use crate::figures::{convert, original};
use crate::project::{is_product, Overlay, Project, Stamp, Stamps};
use crate::run::{is_database, is_memory, Memory, Run};
use crate::texlive::{cache_dir, slashed, tell, write_whole, TexLive};
use anyhow::{anyhow, bail, Context, Result};
use engine::session::digest;
use engine::{File, Kind, Now, Session, Tex, World};
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

/// Told to LaTeX before the document, so that it tells us what it is doing.
const LOOK: &str = "ltx-look.tex";

/// What LaTeX is made of. Listed so that it all arrives at once.
const STARTERS: &[&str] = &[
    "amsfonts",
    "babel",
    "cm",
    "firstaid",
    "hyph-utf8",
    "hyphen-base",
    "knuth-lib",
    "l3backend",
    "l3kernel",
    "latex",
    "latex-fonts",
    "latexconfig",
    "pdftex",
    "tex-ini-files",
    "unicode-data",
];

/// Deep nesting in a document is deep recursion here. Only what is used costs anything.
const STACK: usize = 256 << 20;

/// This very program: what it made for itself is of no use to another build.
pub fn build_id() -> String {
    let made = std::env::current_exe().and_then(fs::metadata).ok();
    let mut hasher = DefaultHasher::new();
    made.map(|m| (m.len(), m.modified().ok())).hash(&mut hasher);
    format!("{:08x}", hasher.finish() as u32)
}

/// LaTeX, ready to load.
struct Format {
    file: PathBuf,
    /// Read when it is needed. A document that goes on from where it was does not.
    bytes: OnceLock<Option<Arc<[u8]>>>,
    /// The packages it was made from.
    base: BTreeSet<String>,
    /// Those it can hyphenate besides English. They are in the name, so equal names mean equal formats.
    languages: BTreeSet<String>,
    name: String,
}

impl Format {
    /// LaTeX for a document. It can only hyphenate languages that were built in, so there
    /// is one for every set of languages that a document has asked for.
    fn get(texlive: &Arc<TexLive>, languages: &BTreeSet<String>) -> Result<Arc<Self>> {
        let home = texlive.home().join("pdflatex");
        let mut hasher = DefaultHasher::new();
        languages.hash(&mut hasher);
        let name = format!("{}-{:08x}", build_id(), hasher.finish() as u32);
        let file = home.join(&name).with_extension("fmt");
        let list = home.join(&name).with_extension("packages");
        if !list.exists() {
            tell("getting ready, once");
            texlive.prefetch(STARTERS.iter().map(|s| s.to_string()));
            let (bytes, base) = Self::make(texlive, languages)?;
            // Other builds left theirs. If one is still in use it makes another.
            for old in fs::read_dir(&home).into_iter().flatten().flatten() {
                let ours = old.file_name().to_string_lossy().starts_with(&build_id());
                if !ours && old.path().extension().is_some_and(|e| e == "fmt" || e == "packages") {
                    let _ = fs::remove_file(old.path());
                }
            }
            write_whole(&file, &bytes)?;
            // Written last: its presence says that the rest is complete.
            write_whole(&list, Vec::from_iter(base).join("\n").as_bytes())?;
        }
        let base = fs::read_to_string(&list)?.lines().map(String::from).collect();
        Ok(Arc::new(Self { file, bytes: OnceLock::new(), base, languages: languages.clone(), name }))
    }

    fn bytes(&self) -> Option<Arc<[u8]>> {
        self.bytes.get_or_init(|| fs::read(&self.file).ok().map(Arc::from)).clone()
    }

    fn make(texlive: &Arc<TexLive>, languages: &BTreeSet<String>) -> Result<(Arc<[u8]>, BTreeSet<String>)> {
        let english = texlive.resolve("language.us")?.context("the package archive has no English")?;
        let others = languages.iter().filter_map(|name| texlive.language(name));
        let list = others.fold(fs::read_to_string(english.path)?, |list, (_, entry)| list + "\n" + &entry);
        let desk = Arc::new(Desk::new(texlive.clone(), None, None, Overlay::new()));
        desk.write("language.dat", list.as_bytes());
        let mut tex = Tex::latex(desk.clone());
        tex.host.job = Some("pdflatex".into());
        tex.host.typed.push_back(b"*\\nonstopmode\\input pdflatex.ini".to_vec());
        deep(|| tex.go())?;
        desk.trouble()?;
        let made = desk.written.lock().unwrap().remove("pdflatex.fmt");
        let Some((bytes, _)) = made else {
            let said = String::from_utf8_lossy(tex.host.transcript()).into_owned();
            let start = said.find("\n! ").unwrap_or(said.len().saturating_sub(800));
            bail!("cannot prepare LaTeX: {}", said[start..].chars().take(600).collect::<String>().trim());
        };
        let base = std::mem::take(&mut *desk.used.lock().unwrap());
        Ok((bytes, base))
    }
}

/// The languages babel found no hyphenation for.
fn unhyphenated(log: &str) -> impl Iterator<Item = String> + '_ {
    let messages = log.split("No hyphenation patterns were preloaded").skip(1);
    messages.filter_map(|after| Some(after.split(['`', '\'']).nth(1)?.to_lowercase()))
}

/// What TeX stopped at if it was the hyphenation of some language, as in `\l@french`.
fn unknown(log: &str) -> impl Iterator<Item = &str> {
    let messages = log.split("! Undefined control sequence.\n").skip(1);
    messages.filter_map(|after| Some(after.lines().next()?.rsplit_once("\\l@")?.1.trim()))
}

/// Bytes, and a digest of them.
type Written = (Arc<[u8]>, u64);

/// Where a run of TeX finds its files, and leaves them.
struct Desk {
    texlive: Arc<TexLive>,
    /// None while LaTeX itself is made.
    project: Option<Project>,
    format: Option<Arc<Format>>,
    overlay: Overlay,
    /// What TeX has written, with a digest of each.
    written: Mutex<HashMap<String, Written>>,
    /// The project's files that were looked at, and their digests then.
    // Project probes include failed lookups that could shadow package files.
    probes: Mutex<HashMap<PathBuf, Option<Spot>>>,
    dependencies: Mutex<BTreeSet<PathBuf>>,
    known: Mutex<HashMap<PathBuf, (Stamp, u64)>>,
    /// What TeX Live said. It never changes its mind.
    answers: Mutex<HashMap<String, Option<PathBuf>>>,
    used: Mutex<BTreeSet<String>>,
    trouble: Mutex<Option<anyhow::Error>>,
}

/// Where a file is.
#[derive(Clone)]
enum Spot {
    /// Written by TeX, or an edit that was not saved.
    Memory(Arc<[u8]>, u64),
    Project(PathBuf),
    /// The PDF that LaTeX wants of an EPS figure that is there.
    Drawing(PathBuf),
    Package(PathBuf),
}

impl Desk {
    fn new(texlive: Arc<TexLive>, project: Option<Project>, format: Option<Arc<Format>>, overlay: Overlay) -> Self {
        Self {
            texlive,
            project,
            format,
            overlay,
            written: Mutex::default(),
            dependencies: Mutex::default(),
            known: Mutex::default(),
            probes: Mutex::default(),
            answers: Mutex::default(),
            used: Mutex::default(),
            trouble: Mutex::default(),
        }
    }

    /// The first thing that went wrong outside TeX, if anything did.
    fn trouble(&self) -> Result<()> {
        self.trouble.lock().unwrap().take().map_or(Ok(()), Err)
    }

    /// The project comes first, then TeX Live.
    fn find(&self, name: &str) -> Option<Spot> {
        let plain = name.trim_start_matches("./");
        if let Some((bytes, digest)) = self.written.lock().unwrap().get(plain) {
            return Some(Spot::Memory(bytes.clone(), *digest));
        }
        let path = Path::new(plain);
        if let Some(bytes) = self.overlay.get(path) {
            return Some(Spot::Memory(bytes.as_slice().into(), digest(bytes)));
        }
        if let Some(project) = self.project.as_ref().filter(|_| !plain.is_empty() && !is_product(path)) {
            let here = project.root.join(path);
            // Resolve once per build. Writes and overlays above always win.
            let mut probes = self.probes.lock().unwrap();
            let spot = probes.entry(here).or_insert_with_key(|path| {
                let spot = if path.is_file() { Spot::Project(path.clone()) } else { Spot::Drawing(original(path)?) };
                // Keep dependencies inherited from checkpoints and cached fonts.
                if let Spot::Project(input) | Spot::Drawing(input) = &spot {
                    self.dependencies.lock().unwrap().insert(input.clone());
                }
                Some(spot)
            });
            if spot.is_some() {
                return spot.clone();
            }
        }
        let elsewhere = name.is_empty() || name.starts_with(['/', '~', '.']) || name.as_bytes().get(1) == Some(&b':');
        if elsewhere {
            return None;
        }
        self.package(name).map(Spot::Package)
    }

    fn package(&self, name: &str) -> Option<PathBuf> {
        if let Some(answer) = self.answers.lock().unwrap().get(name) {
            return answer.clone();
        }
        let answer = self.texlive.resolve(name).unwrap_or_else(|e| {
            self.trouble.lock().unwrap().get_or_insert(e);
            None
        });
        let path = answer.map(|answer| {
            if !answer.package.is_empty() {
                self.used.lock().unwrap().insert(answer.package);
            }
            answer.path
        });
        let path = path.or_else(|| self.composed(name));
        self.answers.lock().unwrap().insert(name.into(), path.clone());
        path
    }

    /// Cyrillic fonts are in TeX Live only as a kit. It has an encoding for the first two
    /// letters of a font's name, and `fikparm` makes the font from the rest.
    fn composed(&self, name: &str) -> Option<PathBuf> {
        let (font, kind) = name.rsplit_once('.').filter(|n| matches!(n.1, "tfm" | "mf"))?;
        let plain = font.bytes().all(|b| b.is_ascii_alphanumeric()) && font.ends_with(|c: char| c.is_ascii_digit());
        let kit = self.texlive.resolve(&format!("{}codes.mf", font.get(..2).filter(|_| plain)?)).ok()??;
        if kit.package != "lh" {
            return None;
        }
        // All that it is made from, for the lock, even if it was made before.
        for part in ["fikparm.mf", "plain.mf", "cmbase.mf", "exbase.mf"] {
            self.package(part)?;
        }
        let home = kit.path.ancestors().find(|p| p.ends_with("fonts"))?.parent()?.file_name()?;
        let path = cache_dir().join("ltx").join("drawings").join(home).join(name);
        if !path.exists() {
            let made = if kind == "mf" {
                b"input fikparm\n".to_vec()
            } else {
                let desk = Desk::new(self.texlive.clone(), None, None, Overlay::new());
                engine::metafont::make(Arc::new(desk), font)?.ok()?.metrics
            };
            write_whole(&path, &made).ok()?;
        }
        Some(path)
    }

    fn digest(&self, path: &Path) -> Option<u64> {
        let stamp = Stamp::of(path)?;
        if let Some((_, digest)) = self.known.lock().unwrap().get(path).filter(|k| k.0 == stamp) {
            return Some(*digest);
        }
        let digest = digest(&fs::read(path).ok()?);
        self.known.lock().unwrap().insert(path.into(), (stamp, digest));
        Some(digest)
    }

    fn memory(&self) -> Memory {
        self.recall(is_memory)
    }

    fn recall(&self, wanted: impl Fn(&Path) -> bool) -> Memory {
        let written = self.written.lock().unwrap();
        written.iter().map(|(n, w)| (PathBuf::from(n), w.0.to_vec())).filter(|(p, _)| wanted(p)).collect()
    }
}

impl World for Desk {
    fn read(&self, name: &str, kind: Kind) -> Option<File> {
        if kind == Kind::Format {
            return self.format.as_ref().and_then(|f| Some(File { name: f.name.clone(), bytes: f.bytes()? }));
        }
        if name == LOOK {
            return Some(File { name: name.into(), bytes: engine::LOOK.as_bytes().into() });
        }
        let plain = || name.trim_start_matches("./").to_string();
        Some(match self.find(name)? {
            Spot::Memory(bytes, _) => File { name: plain(), bytes },
            Spot::Project(path) => File { name: plain(), bytes: fs::read(path).ok()?.into() },
            Spot::Drawing(figure) => File { name: plain(), bytes: convert(&fs::read(figure).ok()?).ok()?.into() },
            Spot::Package(path) => File { name: slashed(&path), bytes: fs::read(path).ok()?.into() },
        })
    }

    fn stamp(&self, name: &str, kind: Kind) -> Option<u64> {
        if kind == Kind::Format {
            return self.format.as_ref().map(|f| digest(f.name.as_bytes()));
        }
        if name == LOOK {
            return Some(digest(engine::LOOK.as_bytes()));
        }
        match self.find(name)? {
            Spot::Memory(_, digest) => Some(digest),
            Spot::Project(path) => self.digest(&path),
            Spot::Drawing(figure) => {
                let bytes = fs::read(&figure).ok()?;
                convert(&bytes).is_ok().then(|| digest(&bytes))
            }
            // Its folder is named after a checksum of what is in it.
            Spot::Package(path) => Some(digest(slashed(&path).as_bytes())),
        }
    }

    fn modified(&self, name: &str) -> Option<Now> {
        match self.find(name)? {
            Spot::Memory(..) => Some(self.now()),
            Spot::Project(path) | Spot::Drawing(path) | Spot::Package(path) => {
                Some(Now::local(fs::metadata(path).ok()?.modified().ok()?))
            }
        }
    }

    /// The package that measures a font brings the map that says how to draw it.
    fn map_line(&self, font: &str) -> Option<String> {
        let metrics = format!("{font}.tfm");
        let answer = match self.texlive.resolve(&metrics).ok()? {
            Some(answer) => answer,
            None => self.package(&metrics).and_then(|_| self.texlive.resolve("fikparm.mf").ok()?)?,
        };
        answer.maps.iter().find_map(|map| {
            let map = fs::read(self.package(map)?).ok()?;
            let map = String::from_utf8_lossy(&map);
            map.lines().find(|l| l.split_whitespace().next() == Some(font)).map(String::from)
        })
    }

    /// Drawing a font takes a good part of a second, so each is drawn once.
    fn drawing(
        &self,
        font: &str,
        draw: &dyn Fn() -> Option<Result<Vec<u8>, String>>,
    ) -> Option<Result<Vec<u8>, String>> {
        let Some(Spot::Package(program)) = self.find(&format!("{font}.mf")) else { return draw() };
        let key = digest(format!("{} {}", slashed(&program), engine::metafont::FINE).as_bytes());
        let kept = cache_dir().join("ltx").join("drawings").join(format!("{font}-{key:016x}.gf"));
        self.package("plain.mf"); // it is needed to draw this again, so the lock should say so
        if let Ok(drawn) = fs::read(&kept) {
            return Some(Ok(drawn));
        }
        let drawn = draw()?;
        if let Ok(drawn) = &drawn {
            let _ = write_whole(&kept, drawn);
        }
        Some(drawn)
    }

    fn write(&self, name: &str, bytes: &[u8]) -> bool {
        let name = name.trim_start_matches("./");
        self.written.lock().unwrap().insert(name.into(), (bytes.into(), digest(bytes)));
        true
    }

    fn ask(&self) -> Option<Vec<u8>> {
        None
    }

    fn say(&self, _: &[u8]) {}
}

/// A document, and all that the engine can reuse from one run to the next.
pub struct Document {
    desk: Arc<Desk>,
    session: Session,
}

impl Document {
    /// A successful watch build can survive edits to unrelated existing
    /// files. Additions and removals may change search order. Bibliographies
    /// and engine selection also have readers outside this Desk.
    pub fn unaffected(&self, before: &Stamps, after: &Stamps) -> bool {
        if !before.keys().eq(after.keys()) {
            return false;
        }
        let dependencies = self.desk.dependencies.lock().unwrap();
        let Some(project) = &self.desk.project else { return false };
        let mut local = BTreeSet::new();
        for path in dependencies.iter() {
            let Ok(relative) = path.strip_prefix(&project.root) else { return false };
            // Unknown aliases and paths outside the stamp inventory are unsafe.
            if !before.contains_key(relative) {
                return false;
            }
            local.insert(relative);
        }
        !local.is_empty()
            && after.iter().all(|(path, stamp)| {
                before.get(path) == Some(stamp)
                    || (!local.contains(path.as_path())
                        && !matches!(
                            path.extension().and_then(|s| s.to_str()),
                            Some("bib" | "bst" | "bbl" | "eps" | "EPS")
                        ))
            })
    }

    pub fn preview(&mut self, enabled: bool) {
        self.session.preview = enabled;
    }

    /// `lasting` is whether there will be more runs, so that more is worth keeping.
    pub fn open(
        texlive: &Arc<TexLive>,
        project: &Project,
        languages: &BTreeSet<String>,
        overlay: Overlay,
        memory: &Memory,
        lasting: bool,
    ) -> Result<Self> {
        let format = Format::get(texlive, languages)?;
        let desk = Arc::new(Desk::new(texlive.clone(), Some(project.clone()), Some(format), overlay));
        for (path, bytes) in memory {
            desk.write(&slashed(path), bytes);
        }
        let seeing = std::env::var_os("LTX_BLINDFOLD").is_none();
        let look = if seeing { format!("\\input {LOOK} ") } else { String::new() };
        let line = format!("&pdflatex \\nonstopmode{look}\\input{{{}}}", slashed(&project.main));
        let mut session = Session::new(desk.clone(), line);
        session.watch = seeing;
        session.lasting = lasting;
        session.job = Some(project.jobname());
        Ok(Self { desk, session })
    }

    /// The same document with other text. It goes on from what they have in common.
    pub fn with(&self, overlay: Overlay) -> Self {
        let desk = Desk::new(self.desk.texlive.clone(), self.desk.project.clone(), self.desk.format.clone(), overlay);
        *desk.written.lock().unwrap() = self.desk.written.lock().unwrap().clone();
        *desk.known.lock().unwrap() = self.desk.known.lock().unwrap().clone();
        *desk.answers.lock().unwrap() = self.desk.answers.lock().unwrap().clone();
        *desk.used.lock().unwrap() = self.desk.used.lock().unwrap().clone();
        let desk = Arc::new(desk);
        Self { session: self.session.fork(desk.clone()), desk }
    }

    /// The languages babel had no hyphenation for. Its message may not name one: for
    /// `ngerman` it says "German (current orthography)". Then it is what belongs to the
    /// babel packages that were read.
    fn missing(&self, log: &str) -> BTreeSet<String> {
        let texlive = &self.desk.texlive;
        let mut missing: BTreeSet<_> = unknown(log).filter_map(|name| Some(texlive.language(name)?.0)).collect();
        for name in unhyphenated(log) {
            match texlive.language(&name) {
                Some((name, _)) => missing.extend([name]),
                None => {
                    let used = self.desk.used.lock().unwrap();
                    let read = used.iter().filter_map(|package| package.strip_prefix("babel-"));
                    missing.extend(read.flat_map(|name| texlive.languages(&format!("hyphen-{name}"))));
                }
            }
        }
        missing
    }

    fn languages(&self) -> &BTreeSet<String> {
        &self.desk.format.as_ref().expect("documents have formats").languages
    }

    pub fn overlay(&self) -> &Overlay {
        &self.desk.overlay
    }

    /// Run TeX, and `cite` after it, until what it writes is what it read. Returns how many
    /// runs that took. `cite` gets what was written, and may add to it.
    pub fn typeset(
        &mut self,
        limit: Duration,
        most: usize,
        cite: impl Fn(&Memory, &mut BTreeSet<String>) -> Result<Option<(PathBuf, Vec<u8>)>>,
    ) -> Result<(Run, usize)> {
        self.desk.probes.lock().unwrap().clear();
        self.session.limit = Some(limit);
        let mut pass = 0;
        loop {
            pass += 1;
            self.desk.written.lock().unwrap().retain(|name, _| !name.ends_with(".pdf"));
            let session = &mut self.session;
            let outcome = deep(|| session.run())?;
            self.desk.trouble()?;
            let log = String::from_utf8_lossy(self.session.log()).into_owned();
            let texlive = &self.desk.texlive;
            let mut languages = self.languages().clone();
            languages.extend(self.missing(&log));
            if !outcome.timed_out && languages != *self.languages() {
                let project = self.desk.project.as_ref().expect("documents have projects");
                let (overlay, memory) = (self.overlay().clone(), self.desk.memory());
                let preview = self.session.preview;
                *self = Self::open(texlive, project, &languages, overlay, &memory, self.session.lasting)?;
                self.preview(preview);
                self.session.limit = Some(limit);
                continue;
            }
            let mut added = BTreeSet::new();
            let cited = cite(&self.desk.recall(|p| is_memory(p) || is_database(p)), &mut added)?;
            self.desk.used.lock().unwrap().extend(added);
            let settled = cited.is_none() && !outcome.unsettled;
            if let Some((path, bytes)) = cited {
                self.desk.write(&slashed(&path), &bytes);
            }
            if settled || outcome.timed_out || outcome.history > 2 || pass == most {
                return Ok((self.report(outcome.timed_out), pass));
            }
        }
    }

    fn report(&self, timed_out: bool) -> Run {
        let project = self.desk.project.as_ref().expect("documents have projects");
        let mut packages = self.desk.used.lock().unwrap().clone();
        packages.extend(self.desk.format.iter().flat_map(|f| f.base.iter().cloned()));
        let files = self.session.files().iter().enumerate();
        let pdf = self.desk.written.lock().unwrap().get(&project.product("pdf")).map(|w| w.0.clone());
        Run {
            events: self.session.events().to_vec(),
            files: files.filter(|f| !Path::new(f.1).is_absolute()).map(|(i, f)| (i, f.clone())).collect(),
            memory: self.desk.memory(),
            databases: Memory::new(),
            packages,
            languages: self.languages().clone(),
            timed_out,
            farewell: self.session.last_words(),
            pdf,
        }
    }

    /// What the next run will read of what this one wrote.
    pub fn memory(&self) -> Memory {
        self.desk.memory()
    }

    /// Leave what is worth keeping for the next process, and take it up again.
    pub fn leave(&self, path: &Path) -> Result<()> {
        Ok(self.session.leave(path)?)
    }
    pub fn resume(&mut self, path: &Path) {
        self.session.bring(path);
    }
}

/// Do something that may need a deep stack, and may have a bug in it.
fn deep<T: Send>(work: impl FnOnce() -> T + Send) -> Result<T> {
    thread::scope(|scope| {
        let worker = thread::Builder::new().stack_size(STACK).spawn_scoped(scope, work)?;
        worker.join().map_err(|_| anyhow!("typesetting crashed; this is a bug, please report it"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hears_which_languages_are_missing() {
        let log = "Package babel Warning: No hyphenation patterns were preloaded for\n(babel)                the language 'French' into the format.\n";
        assert_eq!(unhyphenated(log).collect::<Vec<_>>(), ["french"]);
    }
}
