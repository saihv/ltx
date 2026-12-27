//! What a run of LaTeX leaves behind, whichever engine made it.

use crate::project::{Overlay, Project};
use anyhow::{Context, Result};
use engine::look::Event;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Files one pass writes for the next to read.
pub type Memory = BTreeMap<PathBuf, Vec<u8>>;

const MEMORY: &[&str] = &["aux", "toc", "lof", "lot", "loa", "lol", "tdo", "brf", "out", "nav", "snm", "bcf", "bbl"];

pub fn is_memory(path: &Path) -> bool {
    path.extension().is_some_and(|e| MEMORY.iter().any(|m| e == *m))
}

/// Some packages write one for BibTeX. It is made anew each time, so as not to hide an edited one.
pub fn is_database(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "bib")
}

/// A finished run.
#[derive(Default)]
pub struct Run {
    pub events: Vec<Arc<Event>>,
    /// The project's files, by the numbers that events give them.
    pub files: HashMap<usize, String>,
    pub memory: Memory,
    /// Those it wrote for BibTeX.
    pub databases: Memory,
    /// The packages it read from.
    pub packages: BTreeSet<String>,
    /// The languages it hyphenates, other than English.
    pub languages: BTreeSet<String>,
    pub timed_out: bool,
    /// Its last words.
    pub farewell: Vec<String>,
    pub pdf: Option<Arc<[u8]>>,
}

/// The sources of a run, as TeX read them.
pub struct Sources<'a> {
    project: &'a Project,
    overlay: &'a Overlay,
    memory: &'a Memory,
    files: HashMap<String, Vec<String>>,
}

impl<'a> Sources<'a> {
    pub fn new(project: &'a Project, overlay: &'a Overlay, memory: &'a Memory) -> Self {
        Self { project, overlay, memory, files: HashMap::new() }
    }

    pub fn lines(&mut self, file: &str) -> &[String] {
        self.files.entry(file.to_string()).or_insert_with(|| {
            let path = Path::new(file);
            let known = self.overlay.get(path).or_else(|| self.memory.get(path)).cloned();
            let bytes = known.or_else(|| fs::read(self.project.root.join(path)).ok()).unwrap_or_default();
            engine::lines(&bytes).map(|l| String::from_utf8_lossy(engine::without_end(l)).into_owned()).collect()
        })
    }

    pub fn line(&mut self, file: &str, line: usize) -> String {
        line.checked_sub(1).and_then(|i| self.lines(file).get(i).cloned()).unwrap_or_default()
    }
}

pub fn place(dir: &Path, path: &Path, bytes: &[u8]) -> Result<()> {
    let target = dir.join(path);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&target, bytes).with_context(|| format!("cannot write {}", target.display()))
}

/// Collect what the next pass needs to know, or other files.
pub fn recall(dir: &Path, wanted: impl Fn(&Path) -> bool) -> Result<Memory> {
    let mut memory = Memory::new();
    let mut pending = vec![PathBuf::new()];
    while let Some(sub) = pending.pop() {
        for entry in fs::read_dir(dir.join(&sub))? {
            let entry = entry?;
            let path = sub.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                pending.push(path);
            } else if wanted(&path) {
                memory.insert(path, fs::read(entry.path())?);
            }
        }
    }
    Ok(memory)
}

/// TeX's own words for the error it just raised: the last `! ...` paragraph.
pub fn complaint(said: &str) -> String {
    let said: Vec<&str> = said.lines().collect();
    // "Emergency stop" only says that TeX gave up. The reason comes before it.
    let last = |test: &dyn Fn(&str) -> bool| said.iter().rposition(|line| line.starts_with("! ") && test(line));
    let Some(start) = last(&|l| !l.starts_with("! Emergency stop")).or_else(|| last(&|_| true)) else {
        // Lua's errors have their own form: "file.lua:12: what happened".
        let lua = said.iter().find(|line| line.contains(".lua:") || line.contains("[\\directlua]:"));
        return lua.map(|line| line.trim().to_string()).unwrap_or_default();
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
        let said = "! Old.\n\n! LaTeX Error: File `x.sty' not found.\n\nType X to quit";
        assert_eq!(complaint(said), "LaTeX Error: File `x.sty' not found");
    }
}
