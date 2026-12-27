//! Documents for LuaLaTeX, typeset by LuaTeX: they need Lua, or its OpenType fonts.
//!
//! An engine starts, runs the preamble, and parks at `\begin{document}`. It can
//! wait there indefinitely. Handing it a body finishes the job. There is no
//! separate path for a cold build: that is an engine whose body came early.

use crate::project::{Overlay, Project, Stamps};
use crate::run::{is_database, is_memory, place, recall, Memory, Run};
use crate::texlive::{canonical, slashed, tell, write_whole, TexLive};
use anyhow::{bail, Context, Result};
use engine::look::Event;
use std::collections::{BTreeSet, HashMap};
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

/// What little of TeX's own configuration still matters. Documents may run the
/// programs on a list, and the list is empty. That is stricter than it looks, and
/// kinder than "none": LaTeX then still uses figures that were converted for it.
const TEXMF_CNF: &str = "\
openout_any = p
openin_any = a
shell_escape = p
shell_escape_commands = ,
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
    pub base: BTreeSet<String>,
}

impl Kit {
    pub fn new(texlive: Arc<TexLive>) -> Result<Self> {
        let config = texlive.home().join("lualatex");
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
            tell("getting ready, once");
            kit.compile_latex()?;
            // Written last: its presence says that the rest is complete.
            write_whole(&marker, Vec::from_iter(kit.base.iter().cloned()).join("\n").as_bytes())?;
        }
        kit.base = fs::read_to_string(&marker)?.lines().map(String::from).collect();
        Ok(kit)
    }

    fn luatex(&self, dir: &Path) -> Command {
        let mut command = self.texlive.command(&self.luatex, dir);
        command
            .env("TEXMFCNF", slashed(&self.config))
            .env("TEXMFVAR", slashed(&self.config.join("var")))
            .env("TEXMFCACHE", slashed(&self.config.join("var")))
            .env("TEXINPUTS", ".");
        command
            .arg(format!("--lua={}", slashed(&self.config.join("resolve.lua"))))
            .args(["--interaction=nonstopmode", "--shell-restricted"])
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
            .context("cannot start typesetting")?;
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
            if let Some(trouble) = said.lines().find_map(|l| l.strip_prefix("@@trouble ")) {
                bail!("cannot prepare LaTeX: {trouble}");
            }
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
        let line = String::from_utf8_lossy(&line).trim_end_matches('\r').to_string();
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
                format!("{}\t{}\n", slashed(&answer.path), answer.maps.join(","))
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

/// A line the engine sent us.
enum Signal {
    Input(PathBuf),
    Parked,
    Trouble(String),
    Event(Arc<Event>),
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

impl Engine {
    pub fn start(kit: &Kit, project: &Project, stamps: Stamps, overlay: &Overlay) -> Result<Self> {
        let dir = tempfile::Builder::new().prefix("ltx-").tempdir()?;
        project.mirror(&stamps, dir.path())?;
        for (path, bytes) in overlay {
            place(dir.path(), path, bytes)?;
        }
        let source = project.source(overlay)?;
        fs::write(dir.path().join("ltx-look.lua"), LOOK)?;
        // No quotes or spaces of ours: Windows programs disagree about both.
        let driver = format!(r"\directlua{{dofile('ltx-look.lua')}}\input{{{}}}", slashed(&project.main));
        let mut child = kit
            .luatex(dir.path())
            .arg(format!("--fmt={}", slashed(&kit.config.join("lualatex.fmt"))))
            .arg(format!("--jobname={}", project.jobname()))
            .arg("--synctex=-1")
            .env("LTX_GATE", source.gate.to_string())
            .arg(driver)
            .spawn()
            .context("cannot start typesetting")?;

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
                        let before = std::mem::take(&mut said).join("\n");
                        let Ok(mut event) = serde_json::from_str(json) else { return true };
                        if let Event::Error { message, .. } = &mut event {
                            *message = before;
                        }
                        Signal::Event(Arc::new(event))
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
    fn park(&mut self, events: &mut Vec<Arc<Event>>, deadline: Instant) -> Result<bool> {
        while !self.parked {
            match self.signals.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(Signal::Input(path)) => {
                    self.inputs.insert(path);
                }
                Ok(Signal::Parked) => self.parked = true,
                Ok(Signal::Event(event)) => events.push(event),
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
            let dir = self.dir.path();
            for (path, stamp) in now {
                if self.stamps.get(path) != Some(stamp) && !overlay.contains_key(path) {
                    place(dir, path, &fs::read(project.root.join(path))?)?;
                    project.draw(path, dir)?;
                }
            }
            for (path, bytes) in overlay.iter().chain(memory) {
                place(dir, path, bytes)?;
            }
            // A parked engine asks nothing, so nobody else is writing.
            let mut stdin = self.stdin.lock().unwrap();
            let stdin = stdin.as_mut().expect("the engine is listening");
            stdin.write_all(b"go\n").context("typesetting stopped before it began")?;
        }
        let timed_out = loop {
            match self.signals.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(Signal::Event(event)) => events.push(event),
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
            self.farewell = vec![format!("typesetting crashed ({status}); this is a bug, please report it")];
        }

        let dir = self.dir.path();
        Ok(Run {
            events,
            files: synctex_inputs(dir, &project.jobname()),
            memory: recall(dir, is_memory)?,
            databases: recall(dir, |p| is_database(p) && !now.contains_key(p) && !overlay.contains_key(p))?,
            packages: std::mem::take(&mut *self.used.lock().unwrap()),
            languages: BTreeSet::new(), // LuaTeX can hyphenate them all
            timed_out,
            farewell: std::mem::take(&mut self.farewell),
            pdf: fs::read(dir.join(project.jobname()).with_extension("pdf")).ok().map(Arc::from),
        })
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// SyncTeX numbers its inputs. Keep the ones that belong to the project.
fn synctex_inputs(dir: &Path, jobname: &str) -> HashMap<usize, String> {
    let bytes = fs::read(dir.join(jobname).with_extension("synctex")).unwrap_or_default();
    let root = canonical(dir).unwrap_or_else(|_| dir.to_path_buf());
    String::from_utf8_lossy(&bytes)
        .lines()
        .filter_map(|line| line.strip_prefix("Input:")?.split_once(':'))
        .filter_map(|(tag, path)| {
            let inside = [root.as_path(), dir].iter().find_map(|r| Path::new(path).strip_prefix(r).ok())?;
            Some((tag.parse().ok()?, slashed(inside).trim_start_matches("./").to_string()))
        })
        .collect()
}
