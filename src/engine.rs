//! One LuaTeX process.
//!
//! An engine starts, runs the preamble, and parks at `\begin{document}`. It can
//! wait there indefinitely. Handing it a body finishes the job. There is no
//! separate path for a cold build: that is an engine whose body came early.

use crate::project::{Overlay, Project, Stamps};
use crate::texlive::{write_whole, TexLive};
use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tempfile::TempDir;

const RESOLVE: &str = include_str!("resolve.lua");
const LOOK: &str = include_str!("look.lua");

/// What little of TeX's own configuration still matters.
const TEXMF_CNF: &str = "\
openout_any = p
openin_any = a
shell_escape = f
max_print_line = 10000
error_line = 254
half_error_line = 127
hash_extra = 600000
max_strings = 500000
pool_size = 6250000
buf_size = 200000
save_size = 200000
stack_size = 10000
param_size = 20000
nest_size = 1000
expand_depth = 10000
ent_str_size = 250
glob_str_size = 200000
max_cites = 5000
";

/// Everything needed to start engines: LuaTeX and LaTeX, made from an edition.
pub struct Kit {
    pub texlive: Arc<TexLive>,
    luatex: PathBuf,
    config: PathBuf,
    /// The packages LaTeX itself is made of.
    base: BTreeSet<String>,
}

impl Kit {
    pub fn new(texlive: Arc<TexLive>) -> Result<Self> {
        let config = texlive.home().join("tex");
        let marker = config.join("packages");
        let ready = marker.exists();
        if !ready {
            texlive.prefetch(["latex-bin".to_string()].into_iter());
        }
        let luatex = texlive.program("luahbtex")?;
        write_whole(&config.join("texmf.cnf"), TEXMF_CNF.as_bytes())?;
        write_whole(&config.join("resolve.lua"), RESOLVE.as_bytes())?;
        let mut kit = Self { texlive, luatex, config, base: BTreeSet::new() };
        if !ready {
            kit.compile_latex()?;
            // Written last: its presence says that the rest is complete.
            write_whole(&marker, Vec::from_iter(kit.base.iter().cloned()).join("\n").as_bytes())?;
        }
        kit.base = fs::read_to_string(&marker)?.lines().map(String::from).collect();
        Ok(kit)
    }

    /// Any of the edition's programs, set up like the engine is.
    pub fn command(&self, program: &Path, dir: &Path) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(dir)
            .env("TEXMFCNF", &self.config)
            .env("TEXMFVAR", self.config.join("var"))
            .env("TEXMFCACHE", self.config.join("var"))
            .env("TEXINPUTS", ".")
            // Never fall back to drawing bitmap fonts.
            .env("MKTEXPK", "0")
            .env("MKTEXTFM", "0")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        command
    }

    fn luatex(&self, dir: &Path) -> Command {
        let mut command = self.command(&self.luatex, dir);
        command
            .arg(format!("--lua={}", self.config.join("resolve.lua").display()))
            .args(["--interaction=nonstopmode", "--no-shell-escape"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        command
    }

    /// LaTeX, ready to load.
    fn compile_latex(&mut self) -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut child = self
            .luatex(dir.path())
            .args(["--ini", "--jobname=lualatex", "lualatex.ini"])
            .spawn()
            .context("cannot run LuaTeX")?;
        let used = Arc::default();
        let stdin = Arc::new(Mutex::new(child.stdin.take()));
        let mut said = String::new();
        converse(child.stdout.take().expect("stdout is piped"), &stdin, &self.texlive, &used, |line| {
            said.push_str(&line);
            said.push('\n');
            true
        });
        child.wait()?;
        let format = dir.path().join("lualatex.fmt");
        if !format.exists() {
            let start = said.find("\n! ").unwrap_or(said.len().saturating_sub(800));
            bail!("cannot prepare LaTeX: {}", said[start..].chars().take(600).collect::<String>().trim());
        }
        write_whole(&self.config.join("lualatex.fmt"), &fs::read(format)?)?;
        self.base = std::mem::take(&mut used.lock().unwrap());
        Ok(())
    }
}

/// Listen to TeX, answering its questions about files and passing on the rest,
/// until it stops or `heard` returns false.
fn converse(
    stdout: impl Read,
    stdin: &Mutex<Option<ChildStdin>>,
    texlive: &Arc<TexLive>,
    used: &Mutex<BTreeSet<String>>,
    mut heard: impl FnMut(String) -> bool,
) {
    for line in BufReader::new(stdout).split(b'\n').map_while(|l| l.ok()) {
        let line = String::from_utf8_lossy(&line).into_owned();
        let Some(name) = line.strip_prefix("@@need ") else {
            if !heard(line) {
                break;
            }
            continue;
        };
        let reply = match texlive.resolve(name) {
            Ok(Some(answer)) => {
                if !answer.package.is_empty() {
                    used.lock().unwrap().insert(answer.package);
                }
                format!("{}\t{}\n", answer.path.display(), answer.maps.join(","))
            }
            Ok(None) => "\n".into(),
            Err(e) => {
                heard(format!("@@trouble {e:#}"));
                "\n".into()
            }
        };
        if let Some(stdin) = stdin.lock().unwrap().as_mut() {
            let _ = stdin.write_all(reply.as_bytes());
        }
    }
}

/// Files one pass writes for the next to read.
pub type Memory = BTreeMap<PathBuf, Vec<u8>>;

const MEMORY: &[&str] = &["aux", "toc", "lof", "lot", "loa", "out", "nav", "snm", "bbl"];

/// A line the engine sent us.
enum Signal {
    Input(PathBuf),
    Parked,
    Trouble(String),
    Event {
        json: String,
        message: String,
    },
    /// Whatever it said after the last event, on its way out.
    Farewell(Vec<String>),
}

pub struct Engine {
    dir: TempDir,
    child: Child,
    stdin: Arc<Mutex<Option<ChildStdin>>>,
    signals: Receiver<Signal>,
    used: Arc<Mutex<BTreeSet<String>>>,
    /// The project as this engine sees it.
    stamps: Stamps,
    preamble: Vec<u8>,
    /// Project files the preamble has read. Known once parked.
    inputs: BTreeSet<PathBuf>,
    parked: bool,
    farewell: Vec<String>,
}

/// A finished run.
pub struct Run {
    pub dir: TempDir,
    pub events: Vec<(String, String)>,
    pub memory: Memory,
    /// The packages it read from.
    pub packages: BTreeSet<String>,
    pub timed_out: bool,
    /// Its last words.
    pub farewell: Vec<String>,
}

impl Engine {
    pub fn start(kit: &Kit, project: &Project, stamps: Stamps, overlay: &Overlay) -> Result<Self> {
        let dir = tempfile::Builder::new().prefix("ltx-").tempdir()?;
        project.mirror(&stamps, dir.path())?;
        for (path, bytes) in overlay {
            place(dir.path(), path, bytes)?;
        }
        let source = project.source(overlay)?;
        fs::write(dir.path().join("ltx-look.lua"), LOOK)?;
        let driver = format!(
            r#"\directlua{{LTX_GATE={} dofile("ltx-look.lua")}}\input{{{}}}"#,
            source.gate,
            project.main.display()
        );
        let mut child = kit
            .luatex(dir.path())
            .arg(format!("--fmt={}", kit.config.join("lualatex.fmt").display()))
            .arg(format!("--jobname={}", project.jobname()))
            .arg("--synctex=-1")
            .env("LTX_DIALECT", project.dialect(&source).name())
            .arg(driver)
            .spawn()
            .context("cannot run LuaTeX")?;

        let stdout = child.stdout.take().expect("stdout is piped");
        let stdin = Arc::new(Mutex::new(child.stdin.take()));
        let used = Arc::new(Mutex::new(kit.base.clone()));
        let (sender, signals) = channel();
        thread::spawn({
            let (stdin, texlive, used) = (stdin.clone(), kit.texlive.clone(), used.clone());
            move || {
                let mut said = Vec::new();
                converse(stdout, &stdin, &texlive, &used, |line| {
                    let signal = if let Some(path) = line.strip_prefix("@@input ") {
                        Signal::Input(path.trim_start_matches("./").into())
                    } else if line == "@@parked" {
                        Signal::Parked
                    } else if let Some(trouble) = line.strip_prefix("@@trouble ") {
                        Signal::Trouble(trouble.into())
                    } else if let Some(json) = line.strip_prefix("@@event ") {
                        Signal::Event { json: json.into(), message: complaint(&std::mem::take(&mut said)) }
                    } else {
                        said.push(line);
                        return true;
                    };
                    sender.send(signal).is_ok()
                });
                let _ = sender.send(Signal::Farewell(said));
            }
        });
        let preamble = source.preamble;
        Ok(Self {
            dir,
            child,
            stdin,
            signals,
            used,
            stamps,
            preamble,
            inputs: BTreeSet::new(),
            parked: false,
            farewell: vec![],
        })
    }

    /// Whether this engine can still typeset the project: true unless something
    /// its preamble already consumed has changed.
    pub fn suits(&self, project: &Project, now: &Stamps, overlay: &Overlay) -> bool {
        let stale = |path: &PathBuf| self.inputs.contains(path) && *path != project.main;
        self.stamps.keys().all(|path| now.contains_key(path))
            && !overlay.keys().any(stale)
            && !now.iter().any(|(path, stamp)| self.stamps.get(path) != Some(stamp) && stale(path))
            && project.source(overlay).is_ok_and(|s| s.preamble == self.preamble)
    }

    /// Wait for the preamble to finish. False if it never reached the document.
    /// Events seen on the way belong to the run and are handed back in `events`.
    fn park(&mut self, events: &mut Vec<(String, String)>, deadline: Instant) -> Result<bool> {
        while !self.parked {
            match self.signals.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(Signal::Input(path)) => {
                    self.inputs.insert(path);
                }
                Ok(Signal::Parked) => self.parked = true,
                Ok(Signal::Event { json, message }) => events.push((json, message)),
                Ok(Signal::Trouble(trouble)) => bail!(trouble),
                Ok(Signal::Farewell(said)) => {
                    self.farewell = said;
                    return Ok(false);
                }
                Err(_) => return Ok(false),
            }
        }
        Ok(true)
    }

    /// Give the engine its body and let it run to the end.
    pub fn typeset(
        mut self,
        project: &Project,
        now: &Stamps,
        overlay: &Overlay,
        memory: &Memory,
        limit: Duration,
    ) -> Result<Run> {
        let deadline = Instant::now() + limit;
        let mut events = Vec::new();

        if self.park(&mut events, deadline)? {
            // A parked engine asks nothing, so nobody else is writing.
            let mut guard = self.stdin.lock().unwrap();
            let stdin = guard.as_mut().expect("a parked engine has not been fed");
            for (path, stamp) in now {
                if self.stamps.get(path) != Some(stamp) && !overlay.contains_key(path) && *path != project.main {
                    self.send(stdin, "file", Some(path), &fs::read(project.root.join(path))?)?;
                }
            }
            for (path, bytes) in overlay.iter().filter(|(path, _)| **path != project.main).chain(memory) {
                self.send(stdin, "file", Some(path), bytes)?;
            }
            self.send(stdin, "body", None, &project.source(overlay)?.body)?;
        }
        let timed_out = loop {
            match self.signals.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(Signal::Event { json, message }) => events.push((json, message)),
                Ok(Signal::Trouble(trouble)) => bail!(trouble),
                Ok(Signal::Farewell(said)) => self.farewell = said,
                Ok(_) => {}
                Err(RecvTimeoutError::Disconnected) => break false,
                Err(RecvTimeoutError::Timeout) => break true,
            }
        };
        if timed_out {
            let _ = self.child.kill();
        }
        let status = self.child.wait()?;
        if !timed_out && status.code().is_none() {
            self.farewell = vec![format!("LuaTeX crashed ({status}), which is an error in ltx or LuaTeX")];
        }

        // Leave a tempdir behind for the caller; `self` still drops cleanly.
        let dir = std::mem::replace(&mut self.dir, tempfile::tempdir()?);
        let memory = recall(dir.path())?;
        let packages = std::mem::take(&mut *self.used.lock().unwrap());
        Ok(Run { dir, events, memory, packages, timed_out, farewell: std::mem::take(&mut self.farewell) })
    }

    /// Frames are `verb length path`, a newline, then that many bytes. The file
    /// also lands on disk here so that BibTeX sees what TeX saw.
    fn send(&self, stdin: &mut ChildStdin, verb: &str, path: Option<&Path>, bytes: &[u8]) -> Result<()> {
        if let Some(path) = path {
            place(self.dir.path(), path, bytes)?;
        }
        let name = path.map(|p| p.display().to_string()).unwrap_or_default();
        let sent = writeln!(stdin, "{verb} {} {name}", bytes.len()).and_then(|_| stdin.write_all(bytes));
        if sent.is_err() {
            bail!("the TeX engine stopped before it received the document");
        }
        Ok(())
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn place(dir: &Path, path: &Path, bytes: &[u8]) -> Result<()> {
    let target = dir.join(path);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&target, bytes).with_context(|| format!("cannot write {}", target.display()))
}

/// Collect what the next pass needs to know.
pub fn recall(dir: &Path) -> Result<Memory> {
    let mut memory = Memory::new();
    let mut pending = vec![PathBuf::new()];
    while let Some(sub) = pending.pop() {
        for entry in fs::read_dir(dir.join(&sub))? {
            let entry = entry?;
            let path = sub.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|e| MEMORY.iter().any(|m| e == *m)) {
                memory.insert(path, fs::read(entry.path())?);
            }
        }
    }
    Ok(memory)
}

/// TeX's own words for the error it just raised: the last `! ...` paragraph.
fn complaint(said: &[String]) -> String {
    // "Emergency stop" only says that TeX gave up. The reason comes before it.
    let last = |test: &dyn Fn(&str) -> bool| said.iter().rposition(|line| line.starts_with("! ") && test(line));
    let Some(start) = last(&|l| !l.starts_with("! Emergency stop")).or_else(|| last(&|_| true)) else {
        return String::new();
    };
    let paragraph: Vec<&str> = said[start..]
        .iter()
        .map(|line| line.trim())
        .take_while(|line| !line.is_empty() && !line.starts_with("See the ") && !line.starts_with("Type "))
        .collect();
    paragraph.join(" ").trim_start_matches("! ").trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_last_complaint() {
        let said = ["! Old.", "", "! LaTeX Error: File `x.sty' not found.", "", "Type X to quit"].map(String::from);
        assert_eq!(complaint(&said), "LaTeX Error: File `x.sty' not found");
    }
}
