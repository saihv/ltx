//! All of TeX Live, as if it were installed.
//!
//! An edition is one frozen year of TeX Live. Its index says which package
//! holds each file. Asking for a file downloads that package, once, into a
//! store that every project shares.

use anyhow::{anyhow, bail, Context, Result};
use liblzma::read::XzDecoder;
use sha2::{Digest, Sha512};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::io::{IsTerminal, Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

/// The newest year that will not change again.
pub const EDITION: &str = "2025";

/// Frozen editions, one directory per year.
const ARCHIVE: &str = "https://ftp.math.utah.edu/pub/tex/historic/systems/texlive";

/// Some metrics are packaged apart from the outlines that draw them, or from their map.
const OUTLINES: &[(&str, &str)] = &[
    ("cm", "amsfonts"),
    ("latex-fonts", "amsfonts"),
    ("ec", "cm-super"),
    ("lh", "cm-super"),
    ("charter", "psnfss"),
    ("fpl", "psnfss"),
    ("mathpazo", "psnfss"),
    ("palatino", "psnfss"),
    ("palatino", "texlive-scripts"),
    ("utopia", "psnfss"),
];

/// Downloads in flight at once.
const LANES: usize = 16;

/// How long a server may say nothing before the connection counts as lost.
const SILENCE: Duration = Duration::from_secs(20);

pub struct TexLive {
    pub edition: String,
    /// Identifies the index, and through it every file in the edition.
    pub digest: String,
    index: Index,
    root: PathBuf,
    mirror: String,
    http: ureq::Agent,
    /// One cell per package: the first to ask downloads, the rest wait.
    present: Vec<OnceLock<Result<PathBuf, String>>>,
}

#[derive(Debug, Default, Clone, PartialEq)]
struct Package {
    name: String,
    revision: String,
    sha512: String,
    maps: Vec<String>,
    depends: Vec<String>,
}

/// What TeX gets for its question.
pub struct Answer {
    pub path: PathBuf,
    pub package: String,
    pub maps: Vec<String>,
}

impl TexLive {
    pub fn open(edition: &str) -> Result<Arc<Self>> {
        let root = cache_dir().join("ltx");
        let mirror = std::env::var("LTX_MIRROR").unwrap_or_else(|_| format!("{ARCHIVE}/{edition}/tlnet-final"));
        let mirror = mirror.trim_end_matches('/').to_string();
        let http = agent(SILENCE);
        let home = root.join("editions").join(edition);
        if !home.join("packages").exists() {
            fs::create_dir_all(&home)?;
            let packed = download(&http, &mirror, "tlpkg/texlive.tlpdb.xz", 64 << 20)
                .context("cannot reach the package archive; are you online?")?;
            let mut database = String::new();
            XzDecoder::new(&packed[..]).read_to_string(&mut database)?;
            write_whole(&home.join("languages.lua"), languages(&database).as_bytes())?;
            write_whole(&home.join("digest"), hex(&Sha512::digest(&packed)).as_bytes())?;
            write_whole(&home.join("packages"), Index::condense(&database).as_bytes())?;
        }
        let index = Index::read(fs::read(home.join("packages"))?)?;
        let digest = fs::read_to_string(home.join("digest"))?;
        let present = index.packages.iter().map(|_| OnceLock::new()).collect();
        Ok(Arc::new(Self { edition: edition.into(), digest, index, root, mirror, http, present }))
    }

    /// Where this edition keeps things made from its packages.
    pub fn home(&self) -> PathBuf {
        self.root.join("editions").join(&self.edition)
    }

    /// Find a file anywhere in TeX Live.
    pub fn resolve(self: &Arc<Self>, name: &str) -> Result<Option<Answer>> {
        // TeX Live writes these at install time, from what is installed.
        if let "language.dat" | "language.def" | "language.dat.lua" = name {
            return self.language_file(name).map(Some);
        }
        // The map every engine starts from: the standard 35 fonts, embedded.
        let name = if name == "pdftex.map" { "ps2pk35.map" } else { name };
        let Some((i, inside)) = self.index.find(name) else { return Ok(None) };
        let package = &self.index.packages[i];
        if self.present[i].get().is_none() {
            // What it depends on will be asked for next.
            self.prefetch(package.depends.iter().cloned());
        }
        let path = self.ensure(i)?.join(inside);
        let mut maps = package.maps.clone();
        for outlines in Self::outlines(&package.name) {
            maps.extend(self.maps(outlines));
        }
        Ok(Some(Answer { path, package: package.name.clone(), maps }))
    }

    /// The package that draws the fonts this one measures, or maps them, if it is another.
    pub fn outlines(package: &str) -> impl Iterator<Item = &'static str> + '_ {
        OUTLINES.iter().filter(move |(metrics, _)| *metrics == package).map(|(_, outlines)| *outlines)
    }

    /// The font maps a package brings.
    pub fn maps(&self, package: &str) -> Vec<String> {
        self.index.package(package).map(|i| self.index.packages[i].maps.clone()).unwrap_or_default()
    }

    /// A language by any of its names: its own name, and its entry for
    /// `language.dat`.
    pub fn language(&self, name: &str) -> Option<(String, String)> {
        let list = fs::read_to_string(self.home().join("languages.lua")).ok()?;
        let quoted = format!("'{name}'");
        let line = list.lines().find(|line| {
            let (head, rest) = line.split_once(" = {").unwrap_or_default();
            let synonyms = rest.split("synonyms = {").nth(1).and_then(|s| s.split('}').next()).unwrap_or_default();
            head.contains(&quoted) || synonyms.contains(&quoted)
        })?;
        language_entry(line)
    }

    /// The languages a package has hyphenation for.
    pub fn languages(&self, package: &str) -> Vec<String> {
        let list = fs::read_to_string(self.home().join("languages.lua")).unwrap_or_default();
        let inside =
            |loader: &str| self.index.find(loader).is_some_and(|(i, _)| self.index.packages[i].name == package);
        let entries = list.lines().filter_map(language_entry);
        let here = entries.filter(|(_, entry)| entry.split_whitespace().nth(1).is_some_and(inside));
        here.map(|(name, _)| name).collect()
    }

    /// The path of a program built for this machine.
    pub fn program(self: &Arc<Self>, name: &str) -> Result<PathBuf> {
        let arch = arch()?;
        let i = self
            .index
            .package(&format!("{name}.{arch}"))
            .with_context(|| format!("the {} packages have no {name} for {arch}", self.edition))?;
        Ok(self.ensure(i)?.join("bin").join(arch).join(name).with_extension(std::env::consts::EXE_EXTENSION))
    }

    /// Any of the edition's programs, ready to run in a folder, without a word.
    pub fn command(self: &Arc<Self>, program: &Path, dir: &Path) -> Command {
        let mut command = Command::new(program);
        // Windows builds share libraries between packages: LuaTeX has Lua's.
        if cfg!(windows) {
            let arch = arch().unwrap_or_default();
            let lua = program.file_stem().is_some_and(|name| name == "luahbtex");
            let mut path = std::ffi::OsString::new();
            for package in ["kpathsea", "luatex"].into_iter().take(if lua { 2 } else { 1 }) {
                if let Some(Ok(package)) = self.index.package(&format!("{package}.{arch}")).map(|i| self.ensure(i)) {
                    path.push(package.join("bin").join(arch));
                    path.push(";");
                }
            }
            path.push(std::env::var_os("PATH").unwrap_or_default());
            command.env("PATH", path);
        }
        command.current_dir(dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        command
    }

    /// Start downloading packages and everything they depend on. Returns at once.
    pub fn prefetch(self: &Arc<Self>, names: impl Iterator<Item = String>) {
        let mut wanted = BTreeSet::new();
        let mut pending: Vec<usize> = names.filter_map(|n| self.index.package(&n)).collect();
        while let Some(i) = pending.pop() {
            if self.present[i].get().is_none() && wanted.insert(i) {
                pending.extend(self.index.packages[i].depends.iter().filter_map(|n| self.index.package(n)));
            }
        }
        let queue = Arc::new(Mutex::new(wanted.into_iter()));
        for _ in 0..LANES.min(queue.lock().unwrap().len()) {
            let (this, queue) = (self.clone(), queue.clone());
            thread::spawn(move || loop {
                let Some(i) = queue.lock().unwrap().next() else { break };
                let _ = this.ensure(i); // a failure is reported to whoever asks
            });
        }
    }

    /// Download packages and wait for them.
    pub fn sync(self: &Arc<Self>, names: &BTreeSet<String>) -> Result<()> {
        self.prefetch(names.iter().cloned());
        for name in names {
            let i = self
                .index
                .package(name)
                .with_context(|| format!("the {} packages do not include {name}", self.edition))?;
            self.ensure(i)?;
        }
        Ok(())
    }

    /// Make sure a package is in the store. Its directory name includes its
    /// checksum, so what is there is what the index describes.
    fn ensure(&self, i: usize) -> Result<PathBuf> {
        let outcome = self.present[i].get_or_init(|| self.install(i).map_err(|e| format!("{e:#}")));
        outcome.clone().map_err(|e| anyhow!(e))
    }

    fn install(&self, i: usize) -> Result<PathBuf> {
        let package = &self.index.packages[i];
        let store = self.root.join("store");
        let target = store.join(format!("{}-{}", package.name, &package.sha512[..12]));
        if target.exists() {
            return Ok(target);
        }
        tell(&format!("getting {}", package.name));
        let packed = download(&self.http, &self.mirror, &format!("archive/{}.tar.xz", package.name), 1 << 30)?;
        if hex(&Sha512::digest(&packed)) != package.sha512 {
            bail!("the download of {} does not match its checksum", package.name);
        }
        fs::create_dir_all(&store)?;
        let staging = tempfile::Builder::new().prefix(".unpacking-").tempdir_in(&store)?;
        let mut archive = tar::Archive::new(XzDecoder::new(&packed[..]));
        archive.set_preserve_mtime(false);
        archive.unpack(staging.path())?;
        // Another process may have finished first; its copy is the same, and ours goes.
        if let Err(e) = fs::rename(staging.path(), &target) {
            if !target.exists() {
                return Err(e).with_context(|| format!("cannot store {}", package.name));
            }
        }
        Ok(target)
    }

    /// LuaTeX loads a language when a document asks, so list them all.
    fn language_file(self: &Arc<Self>, name: &str) -> Result<Answer> {
        let english = match name {
            "language.dat.lua" => "language.us.lua",
            "language.def" => "language.us.def",
            _ => "language.us",
        };
        let mut answer = self.resolve(english)?.context("the package archive has no English")?;
        if name != "language.def" {
            let path = self.home().join(name);
            if !path.exists() {
                let english = fs::read_to_string(&answer.path)?;
                let others = fs::read_to_string(self.home().join("languages.lua"))?;
                let whole = if name == "language.dat.lua" {
                    format!("{}\n{others}}}\n", english.trim_end().trim_end_matches('}'))
                } else {
                    let entries = others.lines().filter_map(language_entry).map(|(_, entry)| entry);
                    format!("{english}\n{}", entries.collect::<String>())
                };
                write_whole(&path, whole.as_bytes())?;
            }
            answer.path = path;
        }
        Ok(answer)
    }
}

/// Which package holds which file. Kept as sorted text and searched in place,
/// so opening it costs a file read.
struct Index {
    packages: Vec<Package>,
    names: HashMap<String, usize>,
    text: Vec<u8>,
    /// Where the file lines start.
    files: usize,
}

impl Index {
    /// From TeX Live's own database. One line per package, a blank line, then
    /// one line per file: name, preference, package number, path.
    fn condense(database: &str) -> String {
        let mut head = String::new();
        let mut files: BTreeSet<(String, u8, usize, String)> = BTreeSet::new();
        let mut count = 0;
        for record in database.split("\n\n") {
            let mut p = Package::default();
            let mut section = "";
            for line in record.lines() {
                if let Some(path) = line.strip_prefix(' ') {
                    if section == "runfiles" {
                        let path = path.split_once(" details=").map_or(path, |(path, _)| path);
                        let path = path.strip_prefix("RELOC/").unwrap_or(path);
                        let (base, tree) =
                            (path.rsplit('/').next().unwrap(), path.strip_prefix("texmf-dist/").unwrap_or(path));
                        if let Some(rank) = preference(tree) {
                            files.insert((base.into(), rank, count, path.into()));
                        }
                    }
                    continue;
                }
                let (key, value) = line.split_once(' ').unwrap_or((line, ""));
                section = key;
                match key {
                    "name" => p.name = value.into(),
                    "revision" => p.revision = value.into(),
                    "containerchecksum" => p.sha512 = value.into(),
                    "depend" => p.depends.push(value.into()),
                    "execute" => {
                        let words: Vec<&str> = value.split_whitespace().collect();
                        if let ["addMap" | "addMixedMap", map] = words[..] {
                            p.maps.push(map.into());
                        }
                    }
                    _ => {}
                }
            }
            if p.sha512.len() < 12 {
                continue; // collections, schemes and settings hold no files
            }
            let _ = writeln!(
                head,
                "{}\t{}\t{}\t{}\t{}",
                p.name,
                p.revision,
                p.sha512,
                p.maps.join(","),
                p.depends.join(",")
            );
            count += 1;
        }
        let mut text = head + "\n";
        for (base, rank, package, path) in files {
            let _ = writeln!(text, "{base}\t{rank}\t{package}\t{path}");
        }
        text
    }

    fn read(text: Vec<u8>) -> Result<Self> {
        let files =
            text.windows(2).position(|w| w == b"\n\n").context("the package index is damaged; delete the ltx cache")?
                + 2;
        let list = |s: &str| s.split(',').filter(|s| !s.is_empty()).map(String::from).collect();
        let packages: Vec<Package> = std::str::from_utf8(&text[..files])?
            .lines()
            .filter_map(|line| {
                let mut f = line.split('\t');
                Some(Package {
                    name: f.next()?.into(),
                    revision: f.next()?.into(),
                    sha512: f.next()?.into(),
                    maps: list(f.next()?),
                    depends: list(f.next()?),
                })
            })
            .collect();
        let names = packages.iter().enumerate().map(|(i, p)| (p.name.clone(), i)).collect();
        Ok(Self { packages, names, text, files })
    }

    fn package(&self, name: &str) -> Option<usize> {
        self.names.get(name).copied()
    }

    /// The best file with this name. A name may carry directories, which then
    /// have to match the end of the path.
    fn find(&self, name: &str) -> Option<(usize, &str)> {
        let base = name.rsplit('/').next()?;
        let key = format!("{base}\t").into_bytes();
        let lines = &self.text[self.files..];
        let start_of = |at: usize| lines[..at].iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        let end_of = |at: usize| lines[at..].iter().position(|&b| b == b'\n').map_or(lines.len(), |i| at + i);
        // The first line not less than the key.
        let (mut low, mut high) = (0, lines.len());
        while low < high {
            let start = start_of(low + (high - low) / 2);
            if lines[start..end_of(start)] < key[..] {
                low = (end_of(start) + 1).min(high);
            } else {
                high = start;
            }
        }
        let mut at = low;
        while at < lines.len() && lines[at..].starts_with(&key) {
            let line = std::str::from_utf8(&lines[at..end_of(at)]).ok()?;
            let mut fields = line.split('\t').skip(2);
            let (package, path) = (fields.next()?.parse().ok()?, fields.next()?);
            if name == base || path.strip_suffix(name).is_some_and(|p| p.ends_with('/')) {
                return Some((package, path));
            }
            at = end_of(at) + 1;
        }
        None
    }
}

/// The order in which LuaLaTeX searches TeX Live. Lower wins; none is hidden.
fn preference(path: &str) -> Option<u8> {
    let mut parts = path.split('/');
    Some(match (parts.next()?, parts.next().unwrap_or_default()) {
        ("tex", "lualatex") => 0,
        ("tex", "latex") => 1,
        ("tex", "luatex") => 2,
        ("tex", "generic") => 3,
        ("tex", "latex-dev" | "context" | "plain" | "optex" | "xetex" | "xelatex" | "platex" | "uplatex") => 8,
        ("tex", _) => 5,
        // Programs that draw fonts, for those that have nothing else.
        ("metafont", _) | ("fonts", "source") if path.ends_with(".mf") => 7,
        ("fonts", "afm" | "source" | "pk" | "ofm") => return None,
        ("fonts" | "bibtex" | "biber", _) => 4,
        ("scripts" | "web2c", _) => 9,
        _ => return None,
    })
}

/// From a line of `languages.lua`: the language's name, and its entry for
/// `language.dat`.
fn language_entry(line: &str) -> Option<(String, String)> {
    let words: Vec<&str> = line.split('\'').skip(1).step_by(2).collect();
    let [name, loader, synonyms @ .., _patterns, _exceptions] = &words[..] else { return None };
    let synonyms = synonyms.iter().map(|s| format!("={s}\n")).collect::<String>();
    Some((name.to_string(), format!("{name} {loader}\n{synonyms}")))
}

/// Hyphenation for every language, from the lines TeX Live would have used to
/// write `language.dat.lua`. LuaTeX loads each one when a document asks.
fn languages(database: &str) -> String {
    let mut out = String::new();
    for line in database.lines().filter_map(|l| l.strip_prefix("execute AddHyphen ")) {
        let words = quoted_words(line);
        let get = |key: &str| {
            words.iter().find_map(|w| w.strip_prefix(key)?.strip_prefix('=')).unwrap_or_default().to_string()
        };
        let synonyms: Vec<String> =
            get("synonyms").split(',').filter(|s| !s.is_empty()).map(|s| format!("'{s}'")).collect();
        let or = |value: String, default: &str| if value.is_empty() { default.to_string() } else { value };
        let _ = writeln!(
            out,
            "\t['{}'] = {{ loader = '{}', lefthyphenmin = {}, righthyphenmin = {}, synonyms = {{ {} }}, patterns = '{}', hyphenation = '{}' }},",
            get("name"),
            get("file"),
            or(get("lefthyphenmin"), "2"),
            or(get("righthyphenmin"), "3"),
            synonyms.join(", "),
            get("file_patterns"),
            get("file_exceptions"),
        );
    }
    out
}

fn quoted_words(line: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut quoted = false;
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ' ' | '\t' if !quoted => words.push(String::new()),
            '\\' => {}
            _ => words.last_mut().unwrap().push(c),
        }
    }
    words
}

fn agent(silence: Duration) -> ureq::Agent {
    let config = ureq::Agent::config_builder().max_idle_connections_per_host(LANES);
    config.timeout_connect(Some(silence)).timeout_per_read(Some(silence)).build().into()
}

fn download(http: &ureq::Agent, mirror: &str, path: &str, limit: u64) -> Result<Vec<u8>> {
    let url = format!("{mirror}/{path}");
    let get = || http.get(&url).call().and_then(|mut r| r.body_mut().with_config().limit(limit).read_to_vec());
    let mut got = get();
    // One busy server serves everyone, so a connection that fails gets two more chances.
    for pause in [1, 4] {
        match got {
            Ok(_) | Err(ureq::Error::StatusCode(400..=499) | ureq::Error::HostNotFound) => break,
            Err(_) => thread::sleep(Duration::from_secs(pause)),
        }
        got = get();
    }
    got.map_err(|e| anyhow!(e).context(format!("cannot download {url}")))
}

/// A path as TeX writes it, on every system.
pub fn slashed(path: &Path) -> String {
    let text = path.to_string_lossy();
    if cfg!(windows) {
        text.trim_start_matches(r"\\?\").replace('\\', "/")
    } else {
        text.into_owned()
    }
}

/// Canonical, but without the `\\?\` prefix that Windows adds and few programs
/// understand.
pub fn canonical(path: &Path) -> std::io::Result<PathBuf> {
    let path = path.canonicalize()?;
    let text = path.to_string_lossy();
    Ok(match text.strip_prefix(r"\\?\") {
        Some(plain) if cfg!(windows) && !plain.starts_with("UNC") => PathBuf::from(plain),
        _ => path,
    })
}

/// One line that says what is taking so long, for a person at a terminal.
/// An empty message clears it.
pub fn tell(message: &str) {
    if std::io::stderr().is_terminal() {
        eprint!("\r\x1b[2K\x1b[2m{message}\x1b[0m");
    }
}

/// Write a file that is either all there or not there. One that already says the
/// same is left alone: Windows will not replace a file that someone has open.
pub fn write_whole(path: &Path, bytes: &[u8]) -> Result<()> {
    let same = || fs::read(path).is_ok_and(|there| there == bytes);
    if same() {
        return Ok(());
    }
    let dir = path.parent().context("no parent directory")?;
    fs::create_dir_all(dir)?;
    let mut staging = tempfile::NamedTempFile::new_in(dir)?;
    staging.write_all(bytes)?;
    match staging.persist(path) {
        Err(e) if !same() => Err(e).with_context(|| format!("cannot write {}", path.display())),
        _ => Ok(()),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// TeX Live's name for this machine.
fn arch() -> Result<&'static str> {
    Ok(match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", _) => "universal-darwin",
        ("linux", "x86_64") => "x86_64-linux",
        ("linux", "aarch64") => "aarch64-linux",
        ("windows", _) => "windows",
        (os, arch) => bail!("ltx does not support {arch} {os} yet"),
    })
}

/// Private to the user: `.aux` files and packages are programs.
pub fn cache_dir() -> PathBuf {
    let var = |name| std::env::var_os(name).map(PathBuf::from);
    var("XDG_CACHE_HOME")
        .or_else(|| var("LOCALAPPDATA"))
        .or_else(|| {
            var("HOME").map(|home| home.join(if cfg!(target_os = "macos") { "Library/Caches" } else { ".cache" }))
        })
        .unwrap_or_else(std::env::temp_dir)
}

/// What the lockfile says, and all it needs to say: the digest pins the index,
/// and the index pins every package.
#[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug, Clone)]
pub struct Lock {
    pub edition: String,
    pub index: String,
    /// Those it hyphenates, other than English.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub languages: BTreeSet<String>,
    pub packages: BTreeSet<String>,
}

impl Lock {
    pub const NAME: &'static str = "ltx.lock";

    pub fn read(root: &Path) -> Result<Option<Self>> {
        match fs::read_to_string(root.join(Self::NAME)) {
            Ok(text) => Ok(Some(toml::from_str(&text).context("ltx.lock is malformed")?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn write(&self, root: &Path) -> Result<()> {
        let text = format!("# What this document uses. Written by ltx; commit it.\n{}", toml::to_string_pretty(self)?);
        fs::write(root.join(Self::NAME), text).context("cannot write ltx.lock")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATABASE: &str = "\
name 00texlive.config
depend release/2025

name alpha
revision 7
relocated 1
depend beta
containerchecksum aaaaaaaaaaaaaaaa
execute addMap      alpha.map
docfiles size=1
 RELOC/doc/latex/alpha/shared.sty
runfiles size=2
 RELOC/tex/latex/alpha/shared.sty
 RELOC/fonts/tfm/public/alpha/alpha.tfm

name beta
revision 8
containerchecksum bbbbbbbbbbbbbbbb
execute AddHyphen \tname=french synonyms=patois,francais \tlefthyphenmin=2 \trighthyphenmin=2 \tfile=loadhyph-fr.tex \tfile_patterns=hyph-fr.pat.txt \tfile_exceptions=
runfiles size=1
 texmf-dist/tex/plain/beta/shared.sty
 texmf-dist/tex/generic/beta/locale/en/en.ini
";

    #[test]
    fn finds_files_the_way_lualatex_would() {
        let index = Index::read(Index::condense(DATABASE).into_bytes()).unwrap();
        let find = |name| index.find(name).map(|(p, path)| (index.packages[p].name.as_str(), path));
        assert_eq!(find("shared.sty"), Some(("alpha", "tex/latex/alpha/shared.sty")));
        assert_eq!(find("alpha.tfm"), Some(("alpha", "fonts/tfm/public/alpha/alpha.tfm")));
        assert_eq!(find("locale/en/en.ini"), Some(("beta", "texmf-dist/tex/generic/beta/locale/en/en.ini")));
        assert_eq!(find("other/en.ini"), None);
        for missing in ["", "a", "share", "shared.st", "zzz"] {
            assert_eq!(find(missing), None, "{missing}");
        }
        assert_eq!(index.packages[0].maps, ["alpha.map"]);
        assert_eq!(index.packages[0].depends, ["beta"]);
    }

    #[test]
    fn every_language_can_hyphenate() {
        let lua = languages(DATABASE);
        let entry = lua.lines().find_map(language_entry).unwrap();
        assert_eq!(entry, ("french".into(), "french loadhyph-fr.tex\n=patois\n=francais\n".into()));
        assert!(lua.contains("['french'] = { loader = 'loadhyph-fr.tex', lefthyphenmin = 2, righthyphenmin = 2, synonyms = { 'patois', 'francais' }"), "{lua}");
    }

    #[test]
    fn a_download_survives_lost_and_silent_connections() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mirror = format!("http://{}", server.local_addr().unwrap());
        thread::spawn(move || {
            drop(server.accept());
            let _silent = server.accept();
            let (mut stream, _) = server.accept().unwrap();
            let _ = stream.read(&mut [0; 1024]);
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nhi").unwrap();
        });
        assert_eq!(download(&agent(Duration::from_millis(300)), &mirror, "file", 10).unwrap(), b"hi");
    }

    #[test]
    fn a_lock_survives_the_round_trip() {
        let packages: BTreeSet<_> = ["b", "a"].map(String::from).into();
        for languages in [BTreeSet::new(), ["french".to_string()].into()] {
            let lock = Lock { edition: "2025".into(), index: "ab".into(), languages, packages: packages.clone() };
            assert_eq!(toml::from_str::<Lock>(&toml::to_string_pretty(&lock).unwrap()).unwrap(), lock);
        }
    }
}
