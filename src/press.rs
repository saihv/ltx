//! The final PDF.
//!
//! LuaTeX answers questions, but most papers are written for pdfTeX, and
//! publishers run pdfTeX. The two agree on nearly every line. This removes the
//! "nearly": the PDF you keep comes from the engine your publisher will use.
//!
//! pdfTeX cannot ask for files, but it can say where it looked. So we give it a
//! folder of what the document is known to need, listen for what it failed to
//! find, add what TeX Live has, and run it again. The folder is shared and only
//! grows, so this soon stops happening.

use crate::engine::{place, recall, Memory, Run};
use crate::project::{Project, Stamps};
use crate::texlive::{slashed, write_whole, TexLive};
use anyhow::{bail, Context, Result};
use std::collections::hash_map::DefaultHasher;
use std::collections::BTreeSet;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const MOST_ROUNDS: usize = 40;

/// Files that LaTeX needs from packages it does not share with LuaLaTeX.
const STARTERS: &[&str] = &["cp227.tcx", "pdftexconfig.tex", "glyphtounicode.tex", "babel.def"];

pub struct Press {
    texlive: Arc<TexLive>,
    pdftex: PathBuf,
    home: PathBuf,
    /// Every file pdfTeX may see, by name, in one folder.
    shelf: PathBuf,
}

/// What pdfTeX said, and what it went looking for.
struct Outcome {
    said: Vec<String>,
    found: BTreeSet<String>,
    missed: BTreeSet<String>,
    timed_out: bool,
}

impl Press {
    /// `base` is what LaTeX itself is made of.
    pub fn new(texlive: Arc<TexLive>, base: &BTreeSet<String>) -> Result<Self> {
        let home = texlive.home().join("press");
        let press = Self { pdftex: texlive.program("pdftex")?, shelf: home.join("shelf"), home, texlive };
        fs::create_dir_all(&press.shelf)?;
        write_whole(&press.home.join("texmf.cnf"), press.settings().as_bytes())?;
        if !press.format().exists() {
            // Found by listening, listed to save listening again.
            let starters = STARTERS.iter().filter_map(|name| press.texlive.owner(name));
            press.stock(&base.iter().cloned().chain(starters).collect())?;
            press.compile_latex()?;
        }
        Ok(press)
    }

    /// LaTeX with the languages known so far. Each set has its own file, so one
    /// that is in use never changes.
    fn format(&self) -> PathBuf {
        let mut hasher = DefaultHasher::new();
        self.languages().hash(&mut hasher);
        self.home.join(format!("latex-{:08x}.fmt", hasher.finish() as u32))
    }

    /// Every kind of file is in the project or on the shelf.
    fn settings(&self) -> String {
        const KINDS: &[&str] = &[
            "TEXINPUTS",
            "TEXFORMATS",
            "TFMFONTS",
            "VFFONTS",
            "T1FONTS",
            "TTFONTS",
            "OPENTYPEFONTS",
            "ENCFONTS",
            "TEXFONTMAPS",
            "PKFONTS",
            "GFFONTS",
            "MISCFONTS",
            "WEB2C",
            "TEXPSHEADERS",
        ];
        const LIMITS: &str = "\
openout_any = p
openin_any = a
shell_escape = p
shell_escape_commands = ,
max_print_line = 10000
main_memory = 12000000
extra_mem_bot = 4000000
font_mem_size = 8000000
font_max = 9000
hash_extra = 600000
pool_size = 6250000
string_vacancies = 90000
max_strings = 500000
pool_free = 47500
buf_size = 200000
trie_size = 1100000
hyph_size = 8191
nest_size = 1000
max_in_open = 15
param_size = 20000
save_size = 200000
stack_size = 10000
expand_depth = 10000
";
        let shelf = slashed(&self.shelf);
        KINDS.iter().map(|kind| format!("{kind} = .;{shelf}\n")).collect::<String>() + LIMITS
    }

    fn command(&self, dir: &Path) -> Command {
        let mut command = Command::new(&self.pdftex);
        command
            .current_dir(dir)
            .args(["-interaction=nonstopmode", "-shell-restricted", "-progname=pdflatex"])
            .env("TEXMFCNF", slashed(&self.home))
            .env("KPATHSEA_DEBUG", "32") // say what you look for
            .env("MKTEXPK", "0")
            .env("MKTEXTFM", "0");
        for variable in ["TEXINPUTS", "TFMFONTS", "TEXFORMATS", "WEB2C"] {
            command.env_remove(variable);
        }
        if let Ok(Some(libraries)) = self.texlive.libraries() {
            let mut path = libraries.into_os_string();
            path.push(";");
            path.push(std::env::var_os("PATH").unwrap_or_default());
            command.env("PATH", path);
        }
        command
    }

    /// pdfTeX can only hyphenate languages that were compiled in. It starts with
    /// English and learns the others as documents use them.
    fn languages(&self) -> BTreeSet<String> {
        let known = fs::read_to_string(self.home.join("languages")).unwrap_or_default();
        known.lines().map(String::from).collect()
    }

    /// Learn the languages TeX complained about. True if there were any.
    fn learn(&self, said: &[String]) -> Result<bool> {
        let mut known = self.languages();
        let before = known.len();
        known.extend(unhyphenated(said).filter_map(|name| self.texlive.language(&name)).map(|(name, _)| name));
        if known.len() == before {
            return Ok(false);
        }
        write_whole(&self.home.join("languages"), Vec::from_iter(known).join("\n").as_bytes())?;
        self.compile_latex()?;
        Ok(true)
    }

    fn compile_latex(&self) -> Result<()> {
        let dir = tempfile::tempdir()?;
        let english = self.texlive.resolve("language.us")?.context("the package archive has no English")?;
        let others = self.languages().into_iter().filter_map(|name| self.texlive.language(&name));
        let list = others.fold(fs::read_to_string(english.path)?, |list, (_, entry)| list + "\n" + &entry);
        fs::write(dir.path().join("language.dat"), list)?;
        let outcome = self.supply(|| {
            let mut command = self.command(dir.path());
            command.args(["-ini", "-etex", "-jobname=pdflatex", "-translate-file=cp227.tcx", "*pdflatex.ini"]);
            run(command, Duration::from_secs(300))
        })?;
        let made = dir.path().join("pdflatex.fmt");
        if !made.exists() {
            bail!("cannot prepare LaTeX: {}", outcome.said.join(" ").chars().take(400).collect::<String>());
        }
        write_whole(&self.format(), &fs::read(made)?)
    }

    /// One pass over the document.
    pub fn typeset(&self, project: &Project, now: &Stamps, memory: &Memory, limit: Duration) -> Result<Run> {
        let mut dir = tempfile::Builder::new().prefix("ltx-").tempdir()?;
        let outcome = self.supply(|| {
            // Start clean each time: a failed attempt leaves half-written files.
            dir = tempfile::Builder::new().prefix("ltx-").tempdir()?;
            project.mirror(now, dir.path())?;
            for (path, bytes) in memory {
                place(dir.path(), path, bytes)?;
            }
            fs::write(dir.path().join("pdftex.map"), self.font_map()?)?;
            let mut command = self.command(dir.path());
            command
                .arg(format!("-fmt={}", slashed(&self.format())))
                .arg(format!("-jobname={}", project.jobname()))
                .arg("-synctex=-1")
                .arg(slashed(&project.main));
            run(command, limit)
        })?;
        if !outcome.timed_out && self.learn(&outcome.said)? {
            return self.typeset(project, now, memory, limit);
        }
        let packages = outcome.found.iter().filter_map(|name| self.texlive.owner(name)).collect();
        let memory = recall(dir.path())?;
        let farewell = first_error(&outcome.said);
        Ok(Run { dir, events: vec![], memory, packages, timed_out: outcome.timed_out, farewell })
    }

    /// Run pdfTeX until it finds everything that TeX Live has.
    fn supply(&self, mut attempt: impl FnMut() -> Result<Outcome>) -> Result<Outcome> {
        for _ in 0..MOST_ROUNDS {
            let outcome = attempt()?;
            let mut wanted = BTreeSet::new();
            let mut stocked = false;
            for name in &outcome.missed {
                // These are ours to write, not TeX Live's.
                if name == "pdftex.map" {
                    continue;
                }
                let Some(answer) = self.texlive.resolve(name)? else { continue };
                if !answer.package.is_empty() {
                    wanted.insert(answer.package);
                }
                // Covers names with folders in them, and files we make up.
                stocked |= shelve(&answer.path, &self.shelf.join(name))?;
            }
            stocked |= self.stock(&wanted)?;
            if !stocked || outcome.timed_out {
                return Ok(outcome);
            }
        }
        bail!("the document keeps asking for more files");
    }

    /// Put whole packages on the shelf. True if anything was added.
    pub fn stock(&self, packages: &BTreeSet<String>) -> Result<bool> {
        let list = self.home.join("stocked");
        let mut added = false;
        let outlines = packages.iter().flat_map(|p| TexLive::outlines(p).collect::<Vec<_>>());
        for package in packages.iter().map(String::as_str).chain(outlines) {
            let marker = list.join(package);
            if marker.exists() {
                continue;
            }
            for (name, path) in self.texlive.files(package)?.into_iter().filter(|(name, _)| name != "language.dat") {
                added |= shelve(&path, &self.shelf.join(name))?;
            }
            write_whole(&marker, b"")?;
        }
        Ok(added)
    }

    /// How to draw every font on the shelf.
    fn font_map(&self) -> Result<Vec<u8>> {
        let mut map = Vec::new();
        let standard = self.texlive.resolve("ps2pk35.map")?.map(|answer| answer.path);
        let stocked =
            fs::read_dir(self.home.join("stocked"))?.flatten().map(|e| e.file_name().to_string_lossy().into_owned());
        let maps = stocked.collect::<BTreeSet<_>>().into_iter().flat_map(|p| self.texlive.maps(&p));
        for path in standard.into_iter().chain(maps.map(|name| self.shelf.join(name))) {
            if let Ok(bytes) = fs::read(path) {
                map.extend(bytes);
                map.push(b'\n');
            }
        }
        Ok(map)
    }
}

/// Link a file into place. False if it was already there.
fn shelve(from: &Path, to: &Path) -> Result<bool> {
    if to.exists() {
        return Ok(false);
    }
    fs::create_dir_all(to.parent().context("no parent directory")?)?;
    if fs::hard_link(from, to).is_err() && !to.exists() {
        write_whole(to, &fs::read(from)?)?;
    }
    Ok(true)
}

fn run(mut command: Command, limit: Duration) -> Result<Outcome> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("cannot start typesetting")?;
    let listen = |mut from: Box<dyn Read + Send>| {
        thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = from.read_to_end(&mut bytes);
            String::from_utf8_lossy(&bytes).into_owned()
        })
    };
    let said = listen(Box::new(child.stdout.take().expect("stdout is piped")));
    let looked = listen(Box::new(child.stderr.take().expect("stderr is piped")));
    let deadline = Instant::now() + limit;
    let timed_out = loop {
        if child.try_wait()?.is_some() {
            break false;
        }
        if Instant::now() > deadline {
            child.kill()?;
            child.wait()?;
            break true;
        }
        thread::sleep(Duration::from_millis(2));
    };
    let (found, missed) = searches(&looked.join().unwrap_or_default());
    let said = said.join().unwrap_or_default().lines().map(String::from).collect();
    Ok(Outcome { said, found, missed, timed_out })
}

/// What TeX said about its first error, up to the line that caused it.
fn first_error(said: &[String]) -> Vec<String> {
    let Some(start) = said.iter().position(|line| line.starts_with("! ")) else { return vec![] };
    let end = said[start..].iter().position(|line| line.starts_with("l.")).map_or(start + 1, |i| start + i + 1);
    said[start..end].to_vec()
}

/// The languages babel found no hyphenation for.
fn unhyphenated(said: &[String]) -> impl Iterator<Item = String> + '_ {
    said.iter().enumerate().filter(|(_, line)| line.contains("No hyphenation patterns were preloaded")).filter_map(
        |(i, _)| {
            let message = said[i..].iter().take(3).map(String::as_str).collect::<Vec<_>>().join(" ");
            let name = message.split(['`', '\'']).nth(1)?;
            Some(name.to_lowercase())
        },
    )
}

/// The names in lines like these, found and missed:
///
/// ```text
/// kdebug:returning from generic search([size10.clo]) =>/shelf/size10.clo
/// kdebug:returning from search(texfonts.map) =>
/// ```
fn searches(log: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut found, mut missed) = (BTreeSet::new(), BTreeSet::new());
    for line in log.lines() {
        let Some((_, rest)) = line.split_once("returning from ").and_then(|(_, rest)| rest.split_once("search("))
        else {
            continue;
        };
        let Some((names, path)) = rest.rsplit_once(") =>") else { continue };
        let path = path.trim();
        if let Some(name) = path.rsplit('/').next().filter(|_| !path.is_empty()) {
            found.insert(name.to_string());
        } else {
            missed.extend(names.trim_matches(['[', ']']).split(' ').map(String::from));
        }
    }
    (found, missed)
}

/// Pages where two runs put their lines in different places, given what SyncTeX
/// recorded of each. `skip` says which heights to ignore on a page.
pub fn differing_pages(a: &str, b: &str, width: f64, skip: impl Fn(usize, usize, f64) -> bool) -> Vec<usize> {
    let read = |synctex| {
        let mut pages = baselines(synctex, width);
        for (i, page) in pages.iter_mut().enumerate() {
            page.retain(|&(column, y)| !skip(i + 1, column, y));
        }
        pages
    };
    let (a, b) = (read(a), read(b));
    (0..a.len().max(b.len()))
        .filter(|&i| match (a.get(i), b.get(i)) {
            (Some(a), Some(b)) => a.len() != b.len() || a.iter().zip(b).any(|(a, b)| (a.1 - b.1).abs() > 1.0),
            _ => true,
        })
        .map(|i| i + 1)
        .collect()
}

/// Where the full-width lines of each page sit: (column, height), in order.
fn baselines(synctex: &str, width: f64) -> Vec<Vec<(usize, f64)>> {
    const SP: f64 = 65781.76; // per PDF point
    let mut pages: Vec<Vec<(usize, f64)>> = Vec::new();
    for record in synctex.lines() {
        if record.starts_with('{') {
            pages.push(Vec::new());
        }
        // An hbox: (tag,line:x,y:width,height,depth
        let Some(page) = pages.last_mut() else { continue };
        let Some(record) = record.strip_prefix('(') else { continue };
        let numbers: Vec<f64> =
            record.split([',', ':']).skip(2).filter_map(|n| n.parse::<f64>().ok()).map(|n| n / SP).collect();
        if let [x, y, w, ..] = numbers[..] {
            if (w - width).abs() < 0.5 {
                page.push(((x / width.max(1.0)) as usize, (y * 10.0).round() / 10.0));
            }
        }
    }
    for page in &mut pages {
        page.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        page.dedup_by(|a, b| a.0 == b.0 && (a.1 - b.1).abs() < 1.0);
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hears_what_was_looked_for() {
        let log = "\
kdebug:returning from generic search([zork.tex zork]) =>
kdebug:returning from generic search([a.sty]) =>/shelf/a.sty
kdebug:returning from search(texfonts.map) =>
kdebug:start search(xname=b.sty, must_exist=1)
";
        let (found, missed) = searches(log);
        assert_eq!(Vec::from_iter(found), ["a.sty"]);
        assert_eq!(Vec::from_iter(missed), ["texfonts.map", "zork", "zork.tex"]);
    }

    #[test]
    fn hears_which_languages_are_missing() {
        let said = [
            "Package babel Warning: No hyphenation patterns were preloaded for",
            "(babel)                the language `French' into the format.",
        ];
        assert_eq!(unhyphenated(&said.map(String::from)).collect::<Vec<_>>(), ["french"]);
    }

    #[test]
    fn notices_a_line_that_moved() {
        let page = |ys: &[f64]| {
            let lines = ys.iter().map(|y| format!("(1,7:0,{}:6578176,0,0\n", (y * 65781.76) as i64));
            format!("{{1\n{}}}1\n", lines.collect::<String>())
        };
        let differ = |a: &str, b: &str| differing_pages(a, b, 100.0, |_, _, _| false);
        assert!(differ(&page(&[10.0, 20.0]), &page(&[20.0, 10.3])).is_empty());
        assert_eq!(differ(&page(&[10.0, 20.0]), &page(&[10.0, 32.0])), [1]);
        assert_eq!(differ(&page(&[10.0]), &(page(&[10.0]) + &page(&[10.0]))), [2]);
    }
}
