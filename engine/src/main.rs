//! The engine at a terminal, for development. `ltx` will use the library.
//!
//!     engine --torture                         Knuth's program, in the sizes of his test
//!     engine --trees DIR:DIR --ini latex.ini   make latex.fmt
//!     engine --trees DIR:DIR paper.tex         typeset

use engine::{File, Folder, Host, Kind, Now, Sizes, Tex, World};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The current folder first, then trees laid out as TeX distributions are.
struct Trees {
    here: Folder,
    index: HashMap<String, Vec<PathBuf>>,
}

impl Trees {
    fn new(trees: &str) -> Self {
        let mut index: HashMap<String, Vec<PathBuf>> = HashMap::new();
        for tree in trees.split(':').filter(|t| !t.is_empty()) {
            walk(Path::new(tree), &mut index);
        }
        Trees { here: Folder(".".into()), index }
    }
}

fn walk(dir: &Path, index: &mut HashMap<String, Vec<PathBuf>>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            if !["doc", "source"].iter().any(|d| path.ends_with(d)) {
                walk(&path, index);
            }
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            index.entry(name.to_string()).or_default().push(path);
        }
    }
}

impl World for Trees {
    fn read(&self, name: &str, kind: Kind) -> Option<File> {
        if let Some(file) = self.here.read(name, kind) {
            return Some(file);
        }
        let paths = self.index.get(name.rsplit('/').next()?)?;
        let rank = |p: &PathBuf| {
            let p = p.to_string_lossy();
            let order = ["/pdftex/", "/pdflatex/", "/tex/latex/", "/tex/generic/", "/tex/"];
            order.iter().position(|part| p.contains(part)).unwrap_or(order.len())
        };
        let path = paths.iter().filter(|p| p.ends_with(name)).min_by_key(|p| rank(p))?;
        Some(File { name: path.to_string_lossy().into(), bytes: std::fs::read(path).ok()?.into() })
    }
    fn modified(&self, name: &str) -> Option<Now> {
        let time = std::fs::metadata(name).ok()?.modified().ok()?;
        Some(Now::from_unix(time.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64))
    }
    fn write(&self, name: &str, bytes: &[u8]) -> bool {
        self.here.write(name, bytes)
    }
    fn ask(&self) -> Option<Vec<u8>> {
        self.here.ask()
    }
    fn say(&self, bytes: &[u8]) {
        self.here.say(bytes);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--torture" {
        let sizes = if args.is_empty() { Sizes::standard() } else { Sizes::torture() };
        std::process::exit(Tex::new(Host::new(Arc::new(Folder(".".into()))), sizes).go());
    }
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let world = Arc::new(Trees::new(&value("--trees").unwrap_or_default()));
    let line = match value("--ini") {
        Some(file) => format!("*\\input {file}"),
        None => format!("&{} \\nonstopmode\\input {}", value("--format").unwrap_or("latex".into()), args.last().unwrap()),
    };
    let mut tex = Tex::latex(world);
    tex.host.typed.push_back(line.into_bytes());
    std::process::exit(tex.go());
}
