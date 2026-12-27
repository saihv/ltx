//! The engine at a terminal, for development. `ltx` will use the library.
//!
//!     engine --torture                         Knuth's program, in the sizes of his test
//!     engine --trees DIR:DIR --ini latex.ini   make latex.fmt
//!     engine --trees DIR:DIR paper.tex         typeset
//!     engine --trees DIR:DIR --index FILE --keep FILE paper.tex    quicker the second time
//!     engine --trees DIR:DIR --watch paper.tex and print what it saw, as JSON
//!     engine --trees DIR:DIR --draw FONT      run Metafont, and write FONT.gf
//!     engine --trees DIR:DIR --serve paper.tex typeset, and again for each line of input

use engine::{File, Folder, Host, Kind, Now, Session, Sizes, Tex, World};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const LOOK: &str = "ltx-look.tex";

/// The current folder first, then trees laid out as TeX distributions are.
struct Trees {
    here: Folder,
    index: HashMap<String, Vec<PathBuf>>,
}

impl Trees {
    /// Walking a distribution takes longer than typesetting a paper, so the walk can be
    /// kept in a file.
    fn new(trees: &str, kept: Option<String>) -> Self {
        let mut index: HashMap<String, Vec<PathBuf>> = HashMap::new();
        if let Some(list) = kept.as_ref().and_then(|k| std::fs::read_to_string(k).ok()) {
            for path in list.lines().map(PathBuf::from) {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                index.entry(name).or_default().push(path);
            }
            return Trees { here: Folder(".".into()), index };
        }
        for tree in trees.split(':').filter(|t| !t.is_empty()) {
            walk(Path::new(tree), &mut index);
        }
        if let Some(kept) = kept {
            let list: Vec<_> = index.values().flatten().map(|p| p.to_string_lossy()).collect();
            let _ = std::fs::write(kept, list.join("\n"));
        }
        Trees { here: Folder(".".into()), index }
    }
}

fn walk(dir: &Path, index: &mut HashMap<String, Vec<PathBuf>>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            if !["doc", "texmf-dist/source"].iter().any(|d| path.ends_with(d)) {
                walk(&path, index);
            }
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            index.entry(name.to_string()).or_default().push(path);
        }
    }
}

impl World for Trees {
    fn read(&self, name: &str, kind: Kind) -> Option<File> {
        if name == LOOK {
            return Some(File { name: name.into(), bytes: engine::LOOK.as_bytes().into() });
        }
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
    fn stamp(&self, name: &str, kind: Kind) -> Option<u64> {
        if kind == Kind::Format || name == LOOK {
            return Some(1);
        }
        if let Some(file) = self.here.read(name, kind) {
            return Some(engine::session::digest(&file.bytes));
        }
        // Trees do not change while we run.
        self.index.contains_key(name.rsplit('/').next()?).then_some(1)
    }
    fn modified(&self, name: &str) -> Option<Now> {
        Some(Now::local(std::fs::metadata(name).ok()?.modified().ok()?))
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
    let world = Arc::new(Trees::new(&value("--trees").unwrap_or_default(), value("--index")));
    let watch = args.iter().any(|a| a == "--watch");
    let line = match value("--ini") {
        Some(file) => format!("*\\input {file}"),
        None => {
            let look = if watch { format!("\\input {LOOK} ") } else { String::new() };
            format!(
                "&{} \\nonstopmode{look}\\input {}",
                value("--format").unwrap_or("latex".into()),
                args.last().unwrap()
            )
        }
    };
    if let Some(font) = value("--draw") {
        let made = engine::metafont::make(world, &font).expect("no such font").unwrap();
        std::fs::write(format!("{font}.gf"), made.letters).unwrap();
        std::fs::write(format!("{font}.tfm"), made.metrics).unwrap();
        return;
    }
    if args.iter().any(|a| a == "--ini") {
        let mut tex = Tex::latex(world);
        tex.host.typed.push_back(line.into_bytes());
        std::process::exit(tex.go());
    }
    let mut session = Session::new(world, line);
    session.watch = watch;
    session.job = watch.then(|| Path::new(args.last().unwrap()).file_stem().unwrap().to_string_lossy().into());
    if !args.iter().any(|a| a == "--serve") {
        // With --keep FILE, go on from what the last process left there.
        let kept = value("--keep");
        if let Some(kept) = &kept {
            session.bring(kept.as_ref());
        }
        let outcome = session.typeset();
        if let Some(kept) = &kept {
            let _ = session.leave(kept.as_ref());
        }
        for event in session.events() {
            eprintln!("{}", serde_json::to_string(event).unwrap());
        }
        std::process::exit(outcome.history);
    }
    // Typeset now, and again for every line that comes in.
    loop {
        let start = std::time::Instant::now();
        let outcome = session.typeset();
        eprintln!("{:.1} ms {outcome:?}", start.elapsed().as_secs_f64() * 1000.0);
        if std::io::stdin().read_line(&mut String::new()).is_ok_and(|n| n == 0) {
            return;
        }
    }
}
