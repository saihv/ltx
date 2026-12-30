mod budget;
mod digest;
mod explain;
mod figures;
mod lualatex;
mod mcp;
mod pdflatex;
mod project;
mod report;
mod run;
mod studio;
mod term;
mod texlive;
mod watch;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;
use studio::{Proof, Studio, Variant};
use term::Ink;
use texlive::Lock;

/// TeX's tables are large and mostly empty. This knows better than most systems that fresh
/// memory is already zero, which is a quarter of the time a small build takes.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// LaTeX in one small program.
#[derive(Parser)]
#[command(version, about, max_term_width = 88, args_conflicts_with_subcommands = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    #[command(flatten)]
    build: Build,
}

#[derive(Args)]
struct Build {
    #[command(flatten)]
    target: Target,
    /// Show notes as well as errors and warnings
    #[arg(long)]
    all: bool,
    /// Build again whenever a file changes
    #[arg(long, short)]
    watch: bool,
}

#[derive(Args)]
struct Target {
    /// The main .tex file, or a directory holding one document
    #[arg(default_value = ".")]
    path: PathBuf,
    /// Print JSON
    #[arg(long)]
    json: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Show where everything landed, or how the body measures against a page limit
    Look {
        #[command(flatten)]
        target: Target,
        /// Pages allowed, not counting the bibliography
        #[arg(long, short)]
        limit: Option<usize>,
    },
    /// Build alternative edits without making them
    Try {
        #[command(flatten)]
        target: Target,
        /// A JSON file: [{"name", "edits": [{"file"?, "old", "new"}]}]
        #[arg(long, short)]
        variants: PathBuf,
    },
    /// Download everything in ltx.lock, to work offline
    Sync {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Serve all of this to an agent over MCP
    Mcp {
        /// How many builds to keep ready per document
        #[arg(long, default_value_t = 2)]
        warm: usize,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            texlive::tell("");
            eprintln!("ltx: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> Result<bool> {
    let ink = Ink::detect();
    match cli.command {
        None if cli.build.watch => watch(&cli.build, ink),
        None => once(&cli.build.target, |studio| build(studio, &cli.build, ink, studio.project.stamps()?)),
        Some(Command::Look { target, limit: None }) => once(&target, |studio| {
            let report = &studio.build()?.report;
            show(target.json, &report.elements, || term::outline(report, ink))?;
            Ok(true)
        }),
        Some(Command::Look { target, limit: Some(limit) }) => once(&target, |studio| {
            let budget = budget::budget(&studio.build()?.report, limit);
            show(target.json, &budget, || term::budget(&budget, ink))?;
            Ok(budget.over <= 0)
        }),
        Some(Command::Try { target, variants }) => {
            let text = fs::read(&variants).with_context(|| format!("cannot read {}", variants.display()))?;
            let variants: Vec<Variant> = serde_json::from_slice(&text).context("the variants file is malformed")?;
            once(&target, |studio| {
                let trials = studio.attempt(&variants)?;
                show(target.json, &trials, || term::trials(&trials, ink))?;
                Ok(true)
            })
        }
        Some(Command::Sync { path }) => {
            let studio = Studio::open(&path, 0)?;
            let lock = Lock::read(&studio.project.root)?.context("no ltx.lock here; run ltx once to make one")?;
            studio.texlive.sync(&lock.packages)?;
            studio.texlive.program("bibtex")?;
            println!("{} ready", term::plural(lock.packages.len(), "package"));
            Ok(true)
        }
        Some(Command::Mcp { warm }) => {
            mcp::Server::new(warm).serve(std::io::stdin().lock(), std::io::stdout().lock())?;
            Ok(true)
        }
    }
}

fn build(studio: &mut Studio, args: &Build, ink: Ink, stamps: project::Stamps) -> Result<bool> {
    let project = studio.project.clone();
    let proof = studio.build_at(stamps)?;
    let pdf = publish(proof, &project)?;
    let ok = proof.report.ok;
    show(args.target.json, &proof.report, || term::build(&proof.report, &name(&pdf), args.all, ink))?;
    studio.lock()?;
    Ok(ok)
}

/// Run one command on one document, reusing what the last one learned.
fn once(target: &Target, act: impl FnOnce(&mut Studio) -> Result<bool>) -> Result<bool> {
    let mut studio = Studio::open(&target.path, 0)?;
    let cache = studio.cache();
    studio.remember(&cache);
    let outcome = act(&mut studio)?;
    let _ = studio.save(&cache); // only costs a pass next time
    Ok(outcome)
}

fn watch(args: &Build, ink: Ink) -> Result<bool> {
    let mut studio = Studio::open(&args.target.path, 2)?;
    studio.preview = true;
    let changes = watch::Changes::open(&studio.project.root).ok();
    let mut before = None;
    loop {
        let mut stamps = studio.project.stamps()?;
        if let Some(previous) = &before {
            if watch::only_scratch_changed(previous, &stamps) {
                // Let an editor finish its atomic rename. A persistent .tmp
                // may itself be an input, so never ignore it indefinitely.
                if let Some(changes) = &changes {
                    changes.wait(Duration::from_millis(200));
                } else {
                    sleep(Duration::from_millis(80));
                }
                stamps = studio.project.stamps()?;
            }
        }
        if before.as_ref().is_some_and(|old| old != &stamps && studio.unaffected(old, &stamps)) {
            before = Some(stamps.clone());
        }
        if before.as_ref() != Some(&stamps) {
            if !args.target.json {
                print!("\x1b[2J\x1b[H");
            }
            build(&mut studio, args, ink, stamps.clone())?;
            before = Some(stamps);
        }
        if let Some(changes) = &changes {
            changes.wait(Duration::from_secs(1));
        } else {
            sleep(Duration::from_millis(80));
        }
    }
}

/// Put the PDF beside its source.
pub fn publish(proof: &Proof, project: &project::Project) -> Result<PathBuf> {
    let target = project.pdf();
    if let Some(pdf) = &proof.pdf {
        fs::write(&target, pdf).context("cannot write the PDF")?;
    }
    Ok(target)
}

fn show<T: serde::Serialize>(json: bool, value: &T, text: impl FnOnce() -> String) -> Result<()> {
    texlive::tell("");
    if json {
        println!("{}", serde_json::to_string_pretty(value)?);
    } else {
        print!("{}", text());
    }
    Ok(())
}

fn name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}
