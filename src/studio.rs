//! A document being worked on: its engine, what the last run remembered,
//! and the means to try edits without making them.

use crate::digest::digest;
use crate::lualatex::{Engine, Kit};
use crate::pdflatex::{build_id, Document};
use crate::project::{Dialect, Overlay, Project, Stamps};
use crate::report::Report;
use crate::run::{is_memory, place, recall, Memory, Run};
use crate::texlive::{cache_dir, slashed, write_whole, Lock, TexLive, EDITION};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::hash_map::DefaultHasher;
use std::collections::BTreeSet;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

const MOST_PASSES: usize = 5;

/// How many documents to remember between processes. Each takes some megabytes.
const REMEMBERED: usize = 20;

/// What BibTeX will not start without. The limits are TeX Live's.
const TEXMF_CNF: &str = "\
openout_any = p
openin_any = a
max_print_line = 10000
hash_extra = 600000
max_strings = 500000
ent_str_size = 250
glob_str_size = 200000
max_cites = 5000
";

pub struct Studio {
    pub texlive: Arc<TexLive>,
    pub project: Project,
    pub limit: Duration,
    pub preview: bool,
    memory: Memory,
    /// The languages in the lock.
    languages: BTreeSet<String>,
    /// Where an earlier process left a document that had just begun.
    begun: Option<PathBuf>,
    /// The document, if it is one for pdfLaTeX.
    document: Option<Document>,
    /// What runs the others.
    kit: OnceLock<Kit>,
    /// How many engines to keep parked between builds, and those that are.
    warm: usize,
    idle: Mutex<Vec<Engine>>,
    latest: Option<Proof>,
}

/// A report, and the PDF it describes.
pub struct Proof {
    pub report: Report,
    pub pdf: Option<Arc<[u8]>>,
    /// What the document needs from TeX Live.
    pub packages: BTreeSet<String>,
    languages: BTreeSet<String>,
    stamps: Stamps,
}

impl Proof {
    fn new(run: Run, project: &Project, overlay: &Overlay, stamps: &Stamps, passes: usize, start: Instant) -> Self {
        let mut report = digest(&run, project, overlay);
        report.passes = passes;
        report.millis = start.elapsed().as_millis();
        Self { report, pdf: run.pdf, packages: run.packages, languages: run.languages, stamps: stamps.clone() }
    }
}

/// Replace `old`, which must occur exactly once, with `new`.
#[derive(Deserialize, Clone, Debug)]
pub struct Edit {
    /// Relative to the project; the main file if omitted.
    pub file: Option<PathBuf>,
    pub old: String,
    pub new: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Variant {
    pub name: String,
    pub edits: Vec<Edit>,
}

#[derive(Serialize, Debug)]
pub struct Trial {
    pub name: String,
    #[serde(flatten)]
    pub outcome: Outcome,
}

#[derive(Serialize, Debug)]
#[serde(untagged)]
pub enum Outcome {
    Typeset(Change),
    Failed { error: String },
}

/// How a variant differs from the document as it stands.
#[derive(Serialize, Debug, PartialEq)]
pub struct Change {
    pub ok: bool,
    pub pages: usize,
    /// Lines of body text gained (positive) or saved (negative).
    pub lines: isize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub moved: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fixed: Vec<String>,
    /// Problems that remain but got better or worse.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub changed: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub introduced: Vec<String>,
}

impl Studio {
    pub fn open(path: &Path, warm: usize) -> Result<Self> {
        let project = Project::open(path)?;
        let lock = Lock::read(&project.root)?;
        let texlive = TexLive::open(lock.as_ref().map_or(EDITION, |l| &l.edition))?;
        if let Some(lock) = &lock {
            if lock.index != texlive.digest {
                bail!("the {} packages here are not the ones in ltx.lock; is LTX_MIRROR set?", lock.edition);
            }
            texlive.prefetch(lock.packages.iter().cloned());
        }
        Ok(Self {
            texlive,
            project,
            preview: false,
            limit: Duration::from_secs(120),
            memory: Memory::new(),
            languages: lock.map(|l| l.languages).unwrap_or_default(),
            begun: None,
            document: None,
            kit: OnceLock::new(),
            warm,
            idle: Mutex::default(),
            latest: None,
        })
    }

    /// Typeset the project as it is on disk.
    pub fn build(&mut self) -> Result<&Proof> {
        self.build_at(self.project.stamps()?)
    }

    pub fn build_at(&mut self, stamps: Stamps) -> Result<&Proof> {
        if self.latest.as_ref().is_none_or(|p| p.stamps != stamps) {
            let proof = match self.dialect()? {
                Dialect::PdfLatex => {
                    let mut document = match self.document.take() {
                        Some(document) => document,
                        None => {
                            let mut document = Document::open(
                                &self.texlive,
                                &self.project,
                                &self.languages,
                                Overlay::new(),
                                &self.memory,
                                self.warm > 0,
                            )?;
                            document.preview(self.preview);
                            if let Some(begun) = self.begun.take() {
                                document.resume(&begun);
                            }
                            document
                        }
                    };
                    let proof = self.typeset(&mut document, &stamps)?;
                    self.memory = document.memory();
                    self.document = Some(document);
                    proof
                }
                Dialect::LuaLatex => {
                    let (proof, memory) = self.typeset_with_lua(&stamps, &Overlay::new(), self.memory.clone())?;
                    self.memory = memory;
                    self.refill(&stamps)?;
                    proof
                }
            };
            self.latest = Some(proof);
        }
        Ok(self.latest.as_ref().expect("just built"))
    }

    pub fn unaffected(&self, before: &Stamps, after: &Stamps) -> bool {
        self.latest.as_ref().is_some_and(|p| p.report.ok)
            && self.document.as_ref().is_some_and(|d| d.unaffected(before, after))
            && matches!(self.dialect(), Ok(Dialect::PdfLatex))
    }

    fn dialect(&self) -> Result<Dialect> {
        Ok(self.project.dialect(&self.project.source(&Overlay::new())?))
    }

    fn typeset(&self, document: &mut Document, stamps: &Stamps) -> Result<Proof> {
        let start = Instant::now();
        let overlay = document.overlay().clone();
        let cite = |written: &Memory, packages: &mut _| self.cite(written, stamps, &overlay, packages);
        let (run, passes) = document.typeset(self.limit, MOST_PASSES, cite)?;
        Ok(Proof::new(run, &self.project, &overlay, stamps, passes, start))
    }

    /// Typeset every variant at once, touching nothing on disk.
    pub fn attempt(&mut self, variants: &[Variant]) -> Result<Vec<Trial>> {
        self.build()?;
        let this = &*self;
        let base = this.latest.as_ref().expect("just built");
        let typeset = |overlay: Overlay| match (this.dialect()?, &this.document) {
            (Dialect::PdfLatex, Some(document)) => this.typeset(&mut document.with(overlay), &base.stamps),
            _ => Ok(this.typeset_with_lua(&base.stamps, &overlay, this.memory.clone())?.0),
        };
        let queue = Mutex::new(variants.iter().enumerate());
        let trials = Mutex::new(Vec::new());
        let workers = thread::available_parallelism().map_or(2, |n| n.get()).min(variants.len());

        thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| loop {
                    let Some((i, variant)) = queue.lock().unwrap().next() else { break };
                    let outcome = match this.overlay(&variant.edits).and_then(typeset) {
                        Ok(proof) => Outcome::Typeset(compare(&base.report, &proof.report)),
                        Err(e) => Outcome::Failed { error: format!("{e:#}") },
                    };
                    trials.lock().unwrap().push((i, Trial { name: variant.name.clone(), outcome }));
                });
            }
        });

        if self.kit.get().is_some() {
            self.refill(&base.stamps)?;
        }
        let mut trials = trials.into_inner().unwrap();
        trials.sort_by_key(|(i, _)| *i);
        Ok(trials.into_iter().map(|(_, trial)| trial).collect())
    }

    /// The files these edits would produce.
    fn overlay(&self, edits: &[Edit]) -> Result<Overlay> {
        let mut overlay = Overlay::new();
        for edit in edits {
            let path = edit.file.clone().unwrap_or_else(|| self.project.main.clone());
            if path.is_absolute() || path.components().any(|c| c.as_os_str() == "..") {
                bail!("{} is outside the project", path.display());
            }
            let text = match overlay.remove(&path) {
                Some(bytes) => String::from_utf8(bytes)?,
                None => fs::read_to_string(self.project.root.join(&path))
                    .with_context(|| format!("cannot read {}", path.display()))?,
            };
            match text.matches(&edit.old).count() {
                1 => overlay.insert(path, text.replacen(&edit.old, &edit.new, 1).into_bytes()),
                0 => bail!("`old` does not occur in {}", path.display()),
                n => bail!("`old` occurs {n} times in {}; include more context", path.display()),
            };
        }
        Ok(overlay)
    }

    /// Run LuaLaTeX until what it writes is what it read. Returns also what it remembers.
    fn typeset_with_lua(&self, stamps: &Stamps, overlay: &Overlay, mut memory: Memory) -> Result<(Proof, Memory)> {
        let start = Instant::now();
        let mut pass = 0;
        loop {
            pass += 1;
            let engine = self.engine(stamps, overlay)?;
            if pass == 1 && memory.is_empty() && overlay.is_empty() {
                // A first build always needs a second pass. Let its preamble
                // run alongside this one.
                self.idle.lock().unwrap().push(Engine::start(self.kit()?, &self.project, stamps.clone(), overlay)?);
            }
            let mut run = engine.typeset(&self.project, stamps, overlay, &memory, self.limit)?;
            let mut written = std::mem::take(&mut run.databases);
            written.extend(run.memory.clone());
            run.memory.extend(self.cite(&written, stamps, overlay, &mut run.packages)?);
            let settled = run.memory == memory;
            memory = run.memory.clone();
            if settled || run.timed_out || pass == MOST_PASSES {
                return Ok((Proof::new(run, &self.project, overlay, stamps, pass, start), memory));
            }
        }
    }

    /// Make the bibliography, if it should be another than the one there is. The same
    /// citations from the same databases have the same one, so each is only made once.
    fn cite(
        &self,
        written: &Memory,
        stamps: &Stamps,
        overlay: &Overlay,
        packages: &mut BTreeSet<String>,
    ) -> Result<Option<(PathBuf, Vec<u8>)>> {
        let job = self.project.jobname();
        let named = |extension: &str| PathBuf::from(self.project.product(extension));
        let has =
            |path: &Path, extensions: &[&str]| extensions.iter().any(|e| path.extension().is_some_and(|x| x == *e));
        let asks = |line: &&str| ["\\citation", "\\bibdata", "\\bibstyle"].iter().any(|p| line.starts_with(p));

        let mut hasher = Sha256::new_with_prefix(TEXMF_CNF);
        let (mut wanted, mut styles) = (BTreeSet::new(), Vec::new());
        for (path, bytes) in written.iter().filter(|w| has(w.0, &["aux"])) {
            hasher.update(slashed(path));
            for line in String::from_utf8_lossy(bytes).lines().filter(asks) {
                hasher.update(line);
                let named = |what: &str| line.strip_prefix(what).and_then(|l| l.strip_suffix('}'));
                wanted.extend(named("\\bibdata{").into_iter().flat_map(|l| l.split(',')).map(database));
                styles.extend(named("\\bibstyle{").map(|style| format!("{style}.bst")));
            }
        }
        let control = written.get(&named("bcf"));
        let sources = stamps.keys().chain(overlay.keys()).chain(written.keys()).collect::<BTreeSet<_>>();
        let sources: Vec<_> = sources.into_iter().filter(|p| has(p, &["bib", "bst"])).collect();
        // Databases and styles that are not here come from TeX Live like everything else.
        let mut theirs = Vec::new();
        for name in wanted.iter().chain(&styles).filter(|n| !sources.contains(&&PathBuf::from(n))) {
            theirs.extend(self.texlive.resolve(name)?.map(|answer| (name, answer)));
        }
        let found = |name: &String| sources.contains(&&PathBuf::from(name)) || theirs.iter().any(|t| t.0 == name);
        // Papers are often sent with a finished bibliography and without what it was made from.
        let finished = self.project.root.join(named("bbl")).exists();
        let tool = match control {
            Some(control) => {
                hasher.update(control);
                "biber"
            }
            None if wanted.iter().any(found) && (!finished || wanted.iter().chain(&styles).all(found)) => "bibtex",
            None => return Ok(None),
        };
        // A folder with only what these programs read.
        let dir = tempfile::Builder::new().prefix("ltx-").tempdir()?;
        for path in sources {
            let bytes = match written.get(path).or_else(|| overlay.get(path)) {
                Some(bytes) => bytes.clone(),
                None => fs::read(self.project.root.join(path))?,
            };
            hasher.update(slashed(path));
            hasher.update(&bytes);
            place(dir.path(), path, &bytes)?;
        }
        let mut search = std::ffi::OsString::from(".");
        for (_, answer) in theirs {
            hasher.update(slashed(&answer.path));
            search.push(if cfg!(windows) { ";" } else { ":" });
            search.push(answer.path.parent().expect("files have parents"));
            packages.insert(answer.package);
        }

        let key: String = hasher.finalize().iter().take(16).map(|b| format!("{b:02x}")).collect();
        let kept = cache_dir().join("ltx").join("bibliographies").join(key).with_extension("bbl");
        let made = match fs::read(&kept) {
            Ok(made) => made,
            Err(_) => {
                for (path, bytes) in written.iter().filter(|w| has(w.0, &["aux", "bcf"])) {
                    place(dir.path(), path, bytes)?;
                }
                fs::write(dir.path().join("texmf.cnf"), TEXMF_CNF)?;
                let program = self.texlive.program(tool)?;
                let mut command = self.texlive.command(&program, dir.path());
                if cfg!(target_os = "macos") {
                    // Without a slash at the end biber cannot unpack itself.
                    command.env("TMPDIR", std::env::temp_dir().join(""));
                }
                command
                    .arg(&job)
                    .env("TEXMFCNF", slashed(dir.path()))
                    .env("BSTINPUTS", &search)
                    .env("BIBINPUTS", &search)
                    .status()
                    .with_context(|| format!("cannot run {tool}"))?;
                if !dir.path().join(named("blg")).exists() {
                    bail!("{tool} did not start");
                }
                let made = fs::read(dir.path().join(named("bbl"))).unwrap_or_default();
                write_whole(&kept, &made)?;
                made
            }
        };
        Ok((written.get(&named("bbl")) != Some(&made)).then(|| (named("bbl"), made)))
    }

    /// LuaLaTeX, got ready the first time a document needs it.
    fn kit(&self) -> Result<&Kit> {
        if let Some(kit) = self.kit.get() {
            return Ok(kit);
        }
        let kit = Kit::new(self.texlive.clone())?;
        Ok(self.kit.get_or_init(|| kit))
    }

    /// A parked engine if one fits, or a new one.
    fn engine(&self, stamps: &Stamps, overlay: &Overlay) -> Result<Engine> {
        let mut idle = self.idle.lock().unwrap();
        if let Some(i) = idle.iter().position(|e| e.suits(&self.project, stamps, overlay)) {
            return Ok(idle.remove(i));
        }
        drop(idle);
        Engine::start(self.kit()?, &self.project, stamps.clone(), overlay)
    }

    /// Replace the engines that were used or went stale. Returns at once; they
    /// run their preambles while nobody is waiting.
    fn refill(&self, stamps: &Stamps) -> Result<()> {
        let mut idle = self.idle.lock().unwrap();
        idle.retain(|e| e.suits(&self.project, stamps, &Overlay::new()));
        while idle.len() < self.warm {
            idle.push(Engine::start(self.kit()?, &self.project, stamps.clone(), &Overlay::new())?);
        }
        Ok(())
    }

    /// Record what the latest build used, if that has changed.
    pub fn lock(&self) -> Result<()> {
        let Some(proof) = self.latest.as_ref().filter(|p| p.report.ok) else { return Ok(()) };
        let (edition, index) = (self.texlive.edition.clone(), self.texlive.digest.clone());
        let lock = Lock { edition, index, languages: proof.languages.clone(), packages: proof.packages.clone() };
        if Lock::read(&self.project.root)?.as_ref() != Some(&lock) {
            lock.write(&self.project.root)?;
        }
        Ok(())
    }

    /// Where this document's `.aux` files wait for the next process.
    pub fn cache(&self) -> PathBuf {
        let mut hasher = DefaultHasher::new();
        self.project.root.join(&self.project.main).hash(&mut hasher);
        cache_dir().join("ltx").join("memory").join(format!("{:016x}", hasher.finish()))
    }

    /// Bring back what an earlier process remembered.
    pub fn remember(&mut self, cache: &Path) {
        self.memory = recall(&cache.join("memory"), is_memory).unwrap_or_default();
        self.begun = Some(cache.join(build_id()));
    }

    pub fn save(&self, cache: &Path) -> Result<()> {
        // What another build of this program left is of no use now.
        for old in fs::read_dir(cache).into_iter().flatten().flatten() {
            if old.file_name() == "memory" {
                fs::remove_dir_all(old.path())?;
            } else if old.file_name() != build_id().as_str() {
                fs::remove_file(old.path())?;
            }
        }
        fs::create_dir_all(cache)?;
        for (path, bytes) in &self.memory {
            place(&cache.join("memory"), path, bytes)?;
        }
        self.document.as_ref().map_or(Ok(()), |d| d.leave(&cache.join(build_id())))?;
        forget(cache.parent().expect("documents share a folder"), REMEMBERED)
    }
}

/// The file that BibTeX reads for a name in `\bibliography`.
fn database(name: &str) -> String {
    let name = name.trim();
    let name = name.strip_prefix("./").unwrap_or(name);
    format!("{}.bib", name.strip_suffix(".bib").unwrap_or(name))
}

/// Delete all but the newest folders in a folder.
fn forget(dir: &Path, keep: usize) -> Result<()> {
    let folders = fs::read_dir(dir)?.flatten();
    let mut folders: Vec<_> = folders.filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path()))).collect();
    folders.sort();
    for (_, old) in folders.iter().rev().skip(keep) {
        let _ = fs::remove_dir_all(old); // another process may have been quicker
    }
    Ok(())
}

fn compare(before: &Report, after: &Report) -> Change {
    let complaints =
        |r: &Report| -> Vec<String> { r.diagnostics.iter().map(|d| format!("{}: {}", d.code, d.message)).collect() };
    let (mut old, mut new) = (complaints(before), complaints(after));
    old.retain(|d| new.iter().position(|n| n == d).map(|i| new.remove(i)).is_none());
    // What is left may be the same problem at a different size.
    let mut changed = Vec::new();
    old.retain(|was| {
        let Some((problem, size)) = was.split_once(" sticks out ") else { return true };
        let Some(i) = new.iter().position(|n| n.starts_with(&format!("{problem} sticks out "))) else { return true };
        let now = new.remove(i);
        changed.push(format!("{problem} sticks out {size}, now {}", &now[problem.len() + " sticks out ".len()..]));
        false
    });
    // Titles can repeat, so pair elements in order and use each one once.
    let mut unpaired: Vec<_> = before.elements.iter().collect();
    let moved = after
        .elements
        .iter()
        .filter(|e| e.floats() || e.kind == "heading")
        .filter_map(|e| {
            let i = unpaired.iter().position(|b| b.kind == e.kind && b.title == e.title && b.labels == e.labels)?;
            let was = unpaired.remove(i);
            let (from, to) = (was.page()?, e.page()?);
            (from != to).then(|| format!("{}: page {from} to {to}", e.name()))
        })
        .collect();
    Change {
        ok: after.ok,
        pages: after.pages,
        lines: (crate::budget::extent(after) - crate::budget::extent(before)).round() as isize,
        moved,
        fixed: old,
        changed,
        introduced: new,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forgets_the_oldest_documents() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["c", "a", "b"] {
            place(&dir.path().join(name), Path::new("memory/main.aux"), b"").unwrap();
            thread::sleep(Duration::from_millis(20));
        }
        forget(dir.path(), 2).unwrap();
        let left = ["a", "b", "c"].map(|name| dir.path().join(name).exists());
        assert_eq!(left, [true, true, false]);
    }
}
