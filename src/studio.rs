//! A document being worked on: warm engines, what the last run remembered,
//! and the means to try edits without making them.

use crate::digest::digest;
use crate::engine::{recall, Engine, Kit, Memory, Run};
use crate::project::{Overlay, Project, Stamps};
use crate::report::Report;
use crate::texlive::{cache_dir, Lock, TexLive, EDITION};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::collections::BTreeSet;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};
use tempfile::TempDir;

const MOST_PASSES: usize = 5;

pub struct Studio {
    pub kit: Kit,
    pub project: Project,
    pub limit: Duration,
    /// Engines to keep parked between builds.
    warm: usize,
    idle: Mutex<Vec<Engine>>,
    memory: Memory,
    latest: Option<Proof>,
}

/// A report and the files it describes.
pub struct Proof {
    pub report: Report,
    pub dir: TempDir,
    /// What the document needs from TeX Live.
    pub packages: BTreeSet<String>,
    stamps: Stamps,
}

impl Proof {
    pub fn pdf(&self, project: &Project) -> PathBuf {
        self.dir.path().join(project.jobname()).with_extension("pdf")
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
                bail!("TeX Live {} here is not the one in ltx.lock; is LTX_MIRROR set?", lock.edition);
            }
            texlive.prefetch(lock.packages.iter().cloned());
        }
        Ok(Self {
            kit: Kit::new(texlive)?,
            project,
            limit: Duration::from_secs(120),
            warm,
            idle: Mutex::default(),
            memory: Memory::new(),
            latest: None,
        })
    }

    /// Typeset the project as it is on disk.
    pub fn build(&mut self) -> Result<&Proof> {
        let stamps = self.project.stamps()?;
        if self.latest.as_ref().is_none_or(|p| p.stamps != stamps) {
            let (proof, memory) = self.typeset(&stamps, &Overlay::new(), self.memory.clone())?;
            self.memory = memory;
            self.latest = Some(proof);
            self.refill(&stamps)?;
        }
        Ok(self.latest.as_ref().expect("just built"))
    }

    /// Typeset every variant at once, touching nothing on disk.
    pub fn attempt(&mut self, variants: &[Variant]) -> Result<Vec<Trial>> {
        self.build()?;
        let this = &*self;
        let base = this.latest.as_ref().expect("just built");
        let queue = Mutex::new(variants.iter().enumerate());
        let trials = Mutex::new(Vec::new());
        let workers = thread::available_parallelism().map_or(2, |n| n.get()).min(variants.len());

        thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| loop {
                    let Some((i, variant)) = queue.lock().unwrap().next() else { break };
                    let typeset = this
                        .overlay(&variant.edits)
                        .and_then(|overlay| this.typeset(&base.stamps, &overlay, this.memory.clone()));
                    let outcome = match typeset {
                        Ok((proof, _)) => Outcome::Typeset(compare(&base.report, &proof.report)),
                        Err(e) => Outcome::Failed { error: format!("{e:#}") },
                    };
                    trials.lock().unwrap().push((i, Trial { name: variant.name.clone(), outcome }));
                });
            }
        });

        self.refill(&self.latest.as_ref().expect("just built").stamps)?;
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

    /// Run TeX until its cross-references settle.
    fn typeset(&self, stamps: &Stamps, overlay: &Overlay, mut memory: Memory) -> Result<(Proof, Memory)> {
        let start = Instant::now();
        let mut pass = 0;
        let run = loop {
            pass += 1;
            let engine = self.engine(stamps, overlay)?;
            if memory.is_empty() && overlay.is_empty() {
                // A first build always needs a second pass. Let its preamble
                // run alongside this one.
                self.idle.lock().unwrap().push(Engine::start(&self.kit, &self.project, stamps.clone(), overlay)?);
            }
            let mut run = engine.typeset(&self.project, stamps, overlay, &memory, self.limit)?;
            self.cite(&mut run, &memory)?;
            let settled = run.memory == memory;
            memory = run.memory.clone();
            if settled || run.timed_out || pass == MOST_PASSES {
                break run;
            }
        };
        let mut report = digest(&run, &self.project.jobname());
        report.passes = pass;
        report.dialect = Some(self.project.dialect(&self.project.source(overlay)?));
        report.millis = start.elapsed().as_millis();
        Ok((Proof { report, dir: run.dir, packages: run.packages, stamps: stamps.clone() }, memory))
    }

    /// Run BibTeX or Biber when the citations changed.
    fn cite(&self, run: &mut Run, before: &Memory) -> Result<()> {
        let dir = run.dir.path();
        let job = self.project.jobname();
        let wants = |memory: &Memory| -> BTreeSet<String> {
            memory
                .iter()
                .filter(|(path, _)| path.extension().is_some_and(|e| e == "aux"))
                .flat_map(|(_, bytes)| String::from_utf8_lossy(bytes).lines().map(String::from).collect::<Vec<_>>())
                .filter(|l| {
                    ["\\citation", "\\bibdata", "\\bibstyle", "\\abx@aux@cite"].iter().any(|p| l.starts_with(p))
                })
                .collect()
        };
        let wanted = wants(&run.memory);
        let bibliography = Path::new(&job).with_extension("bbl");
        let has = |extension: &str| {
            fs::read_dir(dir)
                .is_ok_and(|mut d| d.any(|e| e.is_ok_and(|e| e.path().extension().is_some_and(|x| x == extension))))
        };
        let tool = if dir.join(&job).with_extension("bcf").exists() {
            "biber"
        } else if wanted.iter().any(|l| l.starts_with("\\bibdata")) && has("bib") {
            "bibtex"
        } else {
            return Ok(());
        };
        if wanted == wants(before) && run.memory.contains_key(&bibliography) {
            return Ok(());
        }
        // Styles come from TeX Live like everything else.
        let mut search = std::ffi::OsString::from(".");
        for style in wanted.iter().filter_map(|l| l.strip_prefix("\\bibstyle{")?.strip_suffix('}')) {
            let name = format!("{style}.bst");
            if let Some(answer) = self.kit.texlive.resolve(&name)?.filter(|_| !dir.join(&name).exists()) {
                search.push(if cfg!(windows) { ";" } else { ":" });
                search.push(answer.path.parent().expect("files have parents"));
                run.packages.insert(answer.package);
            }
        }
        let program = self.kit.texlive.program(tool)?;
        self.kit
            .command(&program, dir)
            .arg(&job)
            .env("BSTINPUTS", search)
            .env("BIBINPUTS", ".")
            .status()
            .with_context(|| format!("cannot run {tool}"))?;
        if !dir.join(&job).with_extension("blg").exists() {
            bail!("{tool} did not start");
        }
        run.memory = recall(dir)?;
        Ok(())
    }

    /// A parked engine if one fits, or a new one.
    fn engine(&self, stamps: &Stamps, overlay: &Overlay) -> Result<Engine> {
        let mut idle = self.idle.lock().unwrap();
        if let Some(i) = idle.iter().position(|e| e.suits(&self.project, stamps, overlay)) {
            return Ok(idle.remove(i));
        }
        drop(idle);
        Engine::start(&self.kit, &self.project, stamps.clone(), overlay)
    }

    /// Replace the engines that were used or went stale. Returns at once; they
    /// run their preambles while nobody is waiting.
    fn refill(&self, stamps: &Stamps) -> Result<()> {
        let mut idle = self.idle.lock().unwrap();
        idle.retain(|e| e.suits(&self.project, stamps, &Overlay::new()));
        while idle.len() < self.warm {
            idle.push(Engine::start(&self.kit, &self.project, stamps.clone(), &Overlay::new())?);
        }
        Ok(())
    }

    /// Record what the latest build used, if that has changed.
    pub fn lock(&self) -> Result<()> {
        let Some(proof) = self.latest.as_ref().filter(|p| p.report.ok) else { return Ok(()) };
        let texlive = &self.kit.texlive;
        let lock =
            Lock { edition: texlive.edition.clone(), index: texlive.digest.clone(), packages: proof.packages.clone() };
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

    /// Bring back what an earlier process remembered, to save a pass.
    pub fn remember(&mut self, cache: &Path) {
        if cache.is_dir() {
            self.memory = recall(cache).unwrap_or_default();
        }
    }

    pub fn save(&self, cache: &Path) -> Result<()> {
        if cache.exists() {
            fs::remove_dir_all(cache)?;
        }
        for (path, bytes) in &self.memory {
            let target = cache.join(path);
            fs::create_dir_all(target.parent().expect("cache paths have parents"))?;
            fs::write(target, bytes)?;
        }
        Ok(())
    }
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
