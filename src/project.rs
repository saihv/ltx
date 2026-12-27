//! What we are typesetting: a main file, the files around it, and edits that
//! have not been written to disk.

use crate::figures::{convert, converted_name};
use crate::texlive::{canonical, Lock};
use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Files as they would be if some edits were applied. Paths are relative to
/// the project root.
pub type Overlay = BTreeMap<PathBuf, Vec<u8>>;

/// Enough to notice that a file changed, without reading it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Stamp(SystemTime, u64);

impl Stamp {
    pub fn of(path: &Path) -> Option<Self> {
        let meta = fs::metadata(path).ok()?;
        Some(Self(meta.modified().ok()?, meta.len()))
    }
}

pub type Stamps = BTreeMap<PathBuf, Stamp>;

/// Products of a run. They are never copied out of the project, so a stale
/// `.aux` left by another tool cannot leak into a build.
const PRODUCTS: &[&str] =
    &["aux", "log", "out", "toc", "lof", "lot", "fls", "fdb_latexmk", "synctex", "blg", "bcf", "nav", "snm", "vrb"];

const IGNORED: &[&str] = &["node_modules", "target", "__pycache__", "venv"];

/// Which LaTeX the document was written for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    PdfLatex,
    LuaLatex,
}

impl Dialect {
    /// Only documents that use Unicode fonts or Lua need LuaLaTeX.
    fn of(source: &str) -> Self {
        const PACKAGES: &[&str] = &["fontspec", "unicode-math", "luacode", "polyglossia"];
        const COMMANDS: &[&str] = &["\\directlua", "\\setmainfont"];
        let magic = |l: &str| {
            let l = l.to_lowercase();
            l.starts_with('%') && l.contains("!tex") && (l.contains("lualatex") || l.contains("xelatex"))
        };
        let uses = |l: &str| {
            l.split(['{', ',', '}']).any(|word| PACKAGES.contains(&word.trim()))
                || COMMANDS.iter().any(|c| l.contains(c))
        };
        let lua = source.split(['\n', '\r']).any(|l| magic(l.trim_start()) || uses(uncommented(l)));
        if lua {
            Self::LuaLatex
        } else {
            Self::PdfLatex
        }
    }
}

#[derive(Clone, Debug)]
pub struct Project {
    pub root: PathBuf,
    /// The main file, relative to `root`.
    pub main: PathBuf,
}

impl Project {
    /// Accepts a `.tex` file, or a directory containing exactly one document.
    pub fn open(path: &Path) -> Result<Self> {
        let path = canonical(path).with_context(|| format!("cannot find {}", path.display()))?;
        let main = if path.is_dir() { sole_document(&path)? } else { path };
        Ok(Self {
            root: main.parent().context("the document has no parent directory")?.to_path_buf(),
            main: PathBuf::from(main.file_name().context("not a file")?),
        })
    }

    pub fn jobname(&self) -> String {
        self.main.file_stem().unwrap_or_default().to_string_lossy().into_owned()
    }

    /// What TeX calls a file it writes. The name of the document may have dots in it.
    pub fn product(&self, extension: &str) -> String {
        format!("{}.{extension}", self.jobname())
    }

    /// Where the finished PDF goes.
    pub fn pdf(&self) -> PathBuf {
        self.root.join(self.product("pdf"))
    }

    /// Judged from the preamble, including `.tex` files beside it that it names.
    pub fn dialect(&self, source: &Source) -> Dialect {
        let mut text = String::from_utf8_lossy(&source.preamble).into_owned();
        // The preamble may end in the middle of a line.
        let gate = String::from_utf8_lossy(&source.body);
        text += gate.split(r"\begin{document}").next().unwrap_or_default();
        let code: String = text.split(['\n', '\r']).flat_map(|l| [uncommented(l), "\n"]).collect();
        for entry in fs::read_dir(&self.root).into_iter().flatten().flatten() {
            let path = entry.path();
            // Not styles: those often support LuaLaTeX without requiring it.
            let named = path.file_stem().is_some_and(|s| code.contains(&*s.to_string_lossy()));
            if named && path.extension().is_some_and(|e| e == "tex") {
                text += &String::from_utf8_lossy(&fs::read(path).unwrap_or_default());
            }
        }
        Dialect::of(&text)
    }

    /// The main file, split where the preamble ends.
    pub fn source(&self, overlay: &Overlay) -> Result<Source> {
        let bytes = match overlay.get(&self.main) {
            Some(bytes) => bytes.clone(),
            None => fs::read(self.root.join(&self.main))?,
        };
        Ok(Source::split(bytes))
    }

    pub fn stamps(&self) -> Result<Stamps> {
        let mut stamps = Stamps::new();
        let mut pending = vec![PathBuf::new()];
        while let Some(dir) = pending.pop() {
            for entry in fs::read_dir(self.root.join(&dir))? {
                let entry = entry?;
                let name = entry.file_name();
                let text = name.to_string_lossy();
                if text.starts_with('.') || IGNORED.contains(&text.as_ref()) {
                    continue;
                }
                let path = dir.join(&name);
                let Ok(meta) = fs::metadata(entry.path()) else { continue };
                if meta.is_dir() {
                    pending.push(path);
                } else if !self.is_product(&path) {
                    stamps.insert(path, Stamp(meta.modified()?, meta.len()));
                }
            }
        }
        Ok(stamps)
    }

    fn is_product(&self, path: &Path) -> bool {
        is_product(path) || self.root.join(path) == self.pdf() || path == Path::new(Lock::NAME)
    }

    /// Copy the project somewhere TeX may write. On APFS, Btrfs and XFS the
    /// copies are clones and cost next to nothing.
    pub fn mirror(&self, stamps: &Stamps, dir: &Path) -> Result<()> {
        for path in stamps.keys() {
            let target = dir.join(path);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(self.root.join(path), &target)?;
            self.draw(path, dir)?;
        }
        Ok(())
    }

    /// Put the converted form of a figure beside it, unless the author has.
    pub fn draw(&self, path: &Path, dir: &Path) -> Result<()> {
        let Some(name) = converted_name(path).filter(|name| !self.root.join(name).exists()) else { return Ok(()) };
        // If this fails LaTeX will miss the file, and the error will say where.
        if let Ok(pdf) = convert(&fs::read(dir.join(path))?) {
            fs::write(dir.join(name), pdf)?;
        }
        Ok(())
    }
}

/// Whether TeX makes files like this one.
pub fn is_product(path: &Path) -> bool {
    path.extension().is_some_and(|e| PRODUCTS.iter().any(|p| e == *p))
}

fn sole_document(dir: &Path) -> Result<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "tex") {
            let source = Source::split(fs::read(&path)?);
            if source.gate < source.lines {
                found.push(path);
            }
        }
    }
    found.sort();
    if let Some(main) = found.iter().find(|p| p.file_stem().is_some_and(|s| s == "main")) {
        return Ok(main.clone());
    }
    match found.len() {
        0 => bail!("no LaTeX document in {}", dir.display()),
        1 => Ok(found.remove(0)),
        _ => {
            let names: Vec<_> = found.iter().filter_map(|p| p.file_name()).map(|n| n.to_string_lossy()).collect();
            bail!("several documents here, name one: {}", names.join(", "))
        }
    }
}

/// A main file in two parts: everything before the line that holds
/// `\begin{document}`, and everything from that line on.
#[derive(Clone, PartialEq, Eq)]
pub struct Source {
    pub preamble: Vec<u8>,
    pub body: Vec<u8>,
    /// Lines in the preamble.
    pub gate: usize,
    lines: usize,
}

impl Source {
    pub fn split(bytes: Vec<u8>) -> Self {
        let mut offset = 0;
        let mut gate = 0;
        for line in engine::lines(&bytes) {
            if begins_document(line) {
                break;
            }
            offset += line.len();
            gate += 1;
        }
        let lines = engine::lines(&bytes).count();
        let body = bytes[offset..].to_vec();
        let mut preamble = bytes;
        preamble.truncate(offset);
        Self { preamble, body, gate, lines }
    }
}

fn begins_document(line: &[u8]) -> bool {
    let line = String::from_utf8_lossy(line);
    let code = uncommented(&line);
    code.contains(r"\begin{document}")
}

/// The part of a line before an unescaped `%`.
pub fn uncommented(line: &str) -> &str {
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        match c {
            '%' if !escaped => return &line[..i],
            '\\' => escaped = !escaped,
            _ => escaped = false,
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_at_the_real_begin_document() {
        let text = "\\documentclass{article}\n% \\begin{document}\n\\begin{document}\nHi\n";
        let source = Source::split(text.into());
        assert_eq!(source.gate, 2);
        assert!(source.body.starts_with(b"\\begin{document}\nHi"));
        assert_eq!([source.preamble, source.body].concat(), text.as_bytes());
    }

    #[test]
    fn hears_which_latex_is_meant() {
        assert_eq!(Dialect::of("\\usepackage{times}\n% \\usepackage{fontspec}"), Dialect::PdfLatex);
        assert_eq!(Dialect::of("\\usepackage{fontspec}"), Dialect::LuaLatex);
        assert_eq!(Dialect::of("\\usepackage{amsmath, fontspec}"), Dialect::LuaLatex);
        assert_eq!(Dialect::of("\\usepackage{myfontspec}"), Dialect::PdfLatex);
        assert_eq!(Dialect::of("% !TeX program = lualatex\n"), Dialect::LuaLatex);
    }

    #[test]
    fn asks_only_the_files_that_are_read() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("fonts.tex"), r"\usepackage{fontspec}").unwrap();
        for (input, dialect) in [(r"\input{fonts}", Dialect::LuaLatex), (r"% \input{fonts}", Dialect::PdfLatex)] {
            let text = format!("\\documentclass{{article}}\r{input}\r\\begin{{document}}Hi\\end{{document}}");
            fs::write(dir.path().join("main.tex"), text).unwrap();
            let project = Project::open(dir.path()).unwrap();
            assert_eq!(project.dialect(&project.source(&Overlay::new()).unwrap()), dialect, "{input}");
        }
    }

    #[test]
    fn reads_a_preamble_that_shares_a_line_with_the_document() {
        let dir = tempfile::tempdir().unwrap();
        let text = r"\documentclass{article}\usepackage{fontspec}\begin{document}\verb|{luacode}|\end{document}";
        for (text, dialect) in [(text, Dialect::LuaLatex), (&text.replace("fontspec", "times"), Dialect::PdfLatex)] {
            fs::write(dir.path().join("main.tex"), text).unwrap();
            let project = Project::open(dir.path()).unwrap();
            assert_eq!(project.dialect(&project.source(&Overlay::new()).unwrap()), dialect);
        }
    }

    #[test]
    fn comments_end_code_but_escaped_percents_do_not() {
        assert_eq!(uncommented(r"50\% of % this"), r"50\% of ");
        assert_eq!(uncommented(r"line\\% note"), r"line\\");
    }
}
