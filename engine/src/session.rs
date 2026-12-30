//! Typesetting the same document again and again, doing only what has changed.
//!
//! A running TeX is a value, so it can be put aside at any moment between commands and
//! taken up again. A session does that at the start of the document, at
//! `\begin{document}`, and now and then after. When the files have changed it goes back
//! to the last moment by which none of the changes had been read.

use crate::fonts::{Embedded, Fonts};
use crate::host::{Host, Kind, Stream, World};
use crate::look::{Event, Look};
use crate::pdf::Pdf;
use crate::primitives::Extra;
use crate::tex::{Tex, NORMAL};
use crate::write::Body;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A file that was asked for, and what there was.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Seen {
    pub name: String,
    pub kind: Kind,
    pub stamp: Option<u64>,
}

/// TeX at a moment between two commands, about to read a line of a file.
struct Point {
    host: Host,
    extra: Extra,
    pdf: Pdf,
    look: Look,
    tables: Tables,
    begins: bool,
}

/// All of Knuth's tables and variables: made here, or lying in a file from before.
enum Tables {
    Made(Vec<u8>),
    Found(memmap2::Mmap, usize),
}

impl Tables {
    fn bytes(&self) -> &[u8] {
        match self {
            Tables::Made(bytes) => bytes,
            Tables::Found(file, start) => &file[*start..],
        }
    }
}

/// What lasts from one run to the next.
#[derive(Default)]
pub struct Keeper {
    points: Vec<Arc<Point>>,
    pub(crate) lasting: bool,
    pub(crate) preview: bool,
    // The point used for the last restart. Keep it near the active editing site.
    restart: Option<usize>,
    /// When the last point was made, and how long that took.
    last: Option<(Instant, Duration)>,
    pub cache: Cache,
}

/// A font program, and which characters of it are used.
type Glyphs = (usize, [bool; 256]);
type Squeezed = (Embedded, Arc<Vec<u8>>);

/// Parts of the PDF that come out the same as last time.
#[derive(Clone, Default)]
pub struct Cache {
    pub(crate) pages: crate::write::Pages,
    squeezed: HashMap<u64, (bool, Arc<Vec<u8>>)>,
    pub fonts: Option<(u64, Fonts)>,
    pub embedded: HashMap<Glyphs, Arc<Squeezed>>,
    pub images: HashMap<u64, Arc<Vec<Body>>>,
}

pub fn hash(value: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// A hash of many bytes, eight at a time. Only for telling whether they have changed.
pub fn digest(bytes: &[u8]) -> u64 {
    let mix = |a: u64, b: u64| {
        let wide = u128::from(a) * u128::from(b);
        wide as u64 ^ (wide >> 64) as u64
    };
    let (words, rest) = bytes.as_chunks::<8>();
    let mut state = 0x9E37_79B9_7F4A_7C15 ^ bytes.len() as u64;
    for word in words {
        state = mix(state ^ u64::from_le_bytes(*word), 0xA076_1D64_78BD_642F);
    }
    let mut last = [0; 8];
    last[..rest.len()].copy_from_slice(rest);
    mix(state ^ u64::from_le_bytes(last), 0xE703_7ED1_A0B4_28DB)
}

impl Cache {
    pub fn squeezed(&self, key: u64) -> Option<Arc<Vec<u8>>> {
        self.squeezed.get(&key).map(|s| s.1.clone())
    }

    /// Keep this run's pages, and forget those that were in neither this one nor the last.
    pub fn keep(&mut self, pages: impl Iterator<Item = (u64, Arc<Vec<u8>>)>) {
        self.squeezed.retain(|_, s| std::mem::replace(&mut s.0, false));
        for (key, data) in pages {
            self.squeezed.insert(key, (true, data));
        }
    }
}

/// How often to keep a point: when what it saves is this many times what it costs.
const WORTH: u32 = 8;
const MOST_POINTS: usize = 16;

impl Tex {
    /// A line of a file is about to be read. Keep this moment if it is a good one.
    ///
    /// The last command of a preamble is often still looking for an optional argument
    /// when `\begin{document}` comes. Then this gives a line to read before it, which
    /// lets that command finish and changes nothing else.
    pub(crate) fn consider(&mut self, stream: Stream) -> Option<&'static [u8]> {
        if self.keeper.is_none() || self.scanner_status != NORMAL || !matches!(stream, Stream::InputFile(_)) {
            return None;
        }
        let begins =
            self.host.next_line(stream).is_some_and(|l| l.trim_ascii_start().starts_with(b"\\begin{document}"));
        if !self.at_rest {
            if begins && !self.keeper.as_ref().unwrap().points.iter().any(|p| p.begins) {
                self.line -= 1;
                return Some(b"\\relax");
            }
            return None;
        }
        let keeper = self.keeper.as_ref().unwrap();
        let first = keeper.points.is_empty();
        // Spend a little more on checkpoints near the last restart. Keep
        // the cost proportional to the measured price of copying the state.
        let nearby = keeper.restart.is_some_and(|i| keeper.points.len() <= i + 3);
        let interval = if nearby { WORTH / 2 } else { WORTH };
        let due = keeper.last.is_some_and(|(at, cost)| at.elapsed() > cost.max(Duration::from_millis(4)) * interval);
        // Before the document begins only its beginning matters: that is where most time goes.
        let begun = keeper.points.iter().any(|p| p.begins);
        // Only the first marker is a protected preamble checkpoint. Later
        // occurrences can be ordinary input (for example in a code listing).
        let begins = begins && !begun;
        if !(first || begins || begun && due && keeper.lasting) {
            return None;
        }
        let start = Instant::now();
        // About as much as the last one, if there was one.
        let size = keeper.points.last().map_or(1 << 23, |p| p.tables.bytes().len());
        let mut tables = Vec::with_capacity(size + size / 8);
        // Reading the line will count it again.
        self.line -= 1;
        self.freeze(&mut tables);
        self.line += 1;
        let mut host = self.host.clone();
        host.rest();
        let used = self.used();
        let look = self.look.rested(used);
        let (extra, pdf) = (self.extra.clone(), self.pdf.clone());
        let point = Arc::new(Point { host, extra, pdf, look, tables: Tables::Made(tables), begins });
        let keeper = self.keeper.as_mut().unwrap();
        keeper.points.push(point);
        if keeper.points.len() > MOST_POINTS {
            // Remove just one redundant checkpoint. Prefer dense clusters of
            // shipouts and preserve the preamble, restart and most recent points.
            let points = &keeper.points;
            let victim = (1..points.len() - 2)
                .filter(|&i| !points[i].begins && Some(i) != keeper.restart)
                .min_by_key(|&i| points[i + 1].pdf.pages.len().saturating_sub(points[i - 1].pdf.pages.len()))
                .expect("more points than protected checkpoints");
            keeper.points.remove(victim);
            if let Some(i) = &mut keeper.restart {
                if *i > victim {
                    *i -= 1;
                }
            }
        }
        keeper.last = Some((Instant::now(), start.elapsed()));
        None
    }

    /// The parts of memory that are in use.
    fn used(&self) -> [std::ops::Range<usize>; 2] {
        [0..self.lo_mem_max as usize + 1, self.hi_mem_min as usize..self.mem_end as usize + 1]
    }

    fn go_back(&mut self, point: &Point, world: &Arc<dyn World>) -> Option<()> {
        self.look.forget(self.used());
        self.thaw(point.tables.bytes())?;
        (self.host, self.extra, self.pdf) = (point.host.clone(), point.extra.clone(), point.pdf.clone());
        self.host.wake(world.clone());
        let mut look = point.look.clone();
        if self.looking {
            look.wake(&mut self.look, self.size.mem_max as usize + 1);
        }
        self.look = look;
        self.host.refresh();
        Some(())
    }
}

/// What a run came to.
#[derive(Clone, Debug)]
pub struct Outcome {
    /// 0 for spotless, 1 if there were warnings, 2 errors, 3 if it had to stop.
    pub history: i32,
    pub pages: usize,
    /// Pages that did not have to be typeset, as nothing before them had changed.
    pub reused: usize,
    /// Whether something that was read has changed since: the run should be repeated.
    pub unsettled: bool,
    pub timed_out: bool,
}

pub struct Session {
    world: Arc<dyn World>,
    /// What to say to TeX first, such as `&latex paper`.
    line: String,
    /// What to call the PDF and its kin.
    pub job: Option<String>,
    /// Whether to note where everything lands.
    pub watch: bool,
    /// Whether to keep points through the whole document, for runs to come.
    pub lasting: bool,
    /// Use faster lossless compression for decoded PNGs in interactive previews.
    pub preview: bool,
    /// How long one run may take.
    pub limit: Option<Duration>,
    tex: Option<Tex>,
    /// What another process left.
    brought: Option<Box<Keeper>>,
}

impl Session {
    pub fn new(world: Arc<dyn World>, line: impl Into<String>) -> Self {
        Session {
            world,
            line: line.into(),
            job: None,
            watch: false,
            lasting: true,
            preview: false,
            limit: None,
            tex: None,
            brought: None,
        }
    }

    /// Another session, on the same document in another world, that goes on from what this
    /// one has done as far as the two agree.
    pub fn fork(&self, world: Arc<dyn World>) -> Session {
        let kept = self.tex.as_ref().and_then(|t| t.keeper.as_deref()).or(self.brought.as_deref());
        let brought =
            kept.map(|k| Box::new(Keeper { points: k.points.clone(), cache: k.cache.clone(), ..Keeper::default() }));
        Session { world, line: self.line.clone(), job: self.job.clone(), tex: None, brought, ..*self }
    }

    /// What there was to see in the last run, in order.
    pub fn events(&self) -> &[Arc<Event>] {
        self.tex.as_ref().map_or(&[], |t| &t.look.events)
    }

    /// The files that events refer to by number.
    pub fn files(&self) -> &[String] {
        self.tex.as_ref().map_or(&[], |t| t.look.files())
    }

    /// Everything the last run read, by the name it asked for.
    pub fn read(&self) -> Vec<(String, Kind)> {
        self.tex.as_ref().map_or(Vec::new(), |t| t.host.read_files().map(|(n, k)| (n.to_string(), k)).collect())
    }

    /// What TeX said before it gave up, if it did.
    pub fn last_words(&self) -> Vec<String> {
        self.tex.as_ref().map_or(Vec::new(), Tex::last_words)
    }

    /// The transcript of the last run.
    pub fn log(&self) -> &[u8] {
        self.tex.as_ref().map_or(&[], |t| t.host.transcript())
    }

    /// Leave the moment before the document began in a file, for another process to go on
    /// from. Does nothing if that is where it came from.
    pub fn leave(&self, path: &Path) -> std::io::Result<()> {
        let points = self.tex.as_ref().and_then(|t| t.keeper.as_ref()).map_or(&[][..], |k| &k.points);
        let Some(point) = points.iter().find(|p| p.begins) else { return Ok(()) };
        let Point { host, extra, pdf, look, tables: Tables::Made(tables), .. } = &**point else { return Ok(()) };
        let state = postcard::to_allocvec(&(host, extra, pdf, look)).map_err(std::io::Error::other)?;
        // Another process may be reading the old one: it keeps what it has open.
        let aside = path.with_extension(std::process::id().to_string());
        let mut file = std::fs::File::create(&aside)?;
        file.write_all(&(state.len() as u64).to_le_bytes())?;
        file.write_all(&state)?;
        file.write_all(tables)?;
        std::fs::rename(aside, path)
    }

    /// Go on from what `leave` left. Only for the same program on the same machine;
    /// whether the files are still the same is found out when it runs.
    pub fn bring(&mut self, path: &Path) -> Option<()> {
        let file = std::fs::File::open(path).ok()?;
        // SAFETY: the file is only ever replaced as a whole, never written to.
        let file = unsafe { memmap2::Mmap::map(&file) }.ok()?;
        let mut rest = &file[..];
        let state = crate::frozen::get_block(&mut rest)?;
        let start = file.len() - rest.len();
        let (host, extra, pdf, look): (Host, Extra, Pdf, Look) = postcard::from_bytes(state).ok()?;
        let point = Point { host, extra, pdf, look, tables: Tables::Found(file, start), begins: true };
        self.brought = Some(Box::new(Keeper { points: vec![Arc::new(point)], ..Keeper::default() }));
        Some(())
    }

    /// One run of TeX, from wherever the last one is still good.
    pub fn run(&mut self) -> Outcome {
        let mut old = self.tex.take();
        let mut keeper = old.as_mut().and_then(|t| t.keeper.take()).or(self.brought.take()).unwrap_or_default();
        // All candidates are checked against the same inputs. Drop this index
        // before TeX starts writing auxiliary files or another pass begins.
        let mut inputs = crate::host::Inputs::default();
        while keeper.points.last().is_some_and(|p| !p.host.still_good(&*self.world, &mut inputs)) {
            keeper.points.pop();
        }
        keeper.preview = self.preview;
        keeper.restart = keeper.points.len().checked_sub(1);
        (keeper.last, keeper.lasting) = (Some((Instant::now(), Duration::ZERO)), self.lasting);
        let mut reused = 0;
        let mut tex = match old {
            Some(tex) if !keeper.points.is_empty() => tex,
            _ => Tex::latex(self.world.clone()),
        };
        let deadline = self.limit.map(|l| Instant::now() + l);
        let history = if keeper.points.last().is_some_and(|point| tex.go_back(point, &self.world).is_some()) {
            reused = tex.pdf.pages.len();
            tex.keeper = Some(keeper);
            tex.host.deadline = deadline;
            tex.resume()
        } else {
            keeper.points.clear();
            tex.host.typed.push_back(self.line.clone().into_bytes());
            tex.host.job = self.job.clone();
            tex.host.deadline = deadline;
            if self.watch {
                tex.watch();
            }
            tex.keeper = Some(keeper);
            tex.go()
        };
        let outcome = Outcome {
            history,
            pages: tex.pdf.pages.len(),
            reused,
            unsettled: !tex.host.settled(),
            timed_out: tex.host.timed_out,
        };
        self.tex = Some(tex);
        outcome
    }

    /// Run until references and contents have come to rest, or have had five chances to.
    pub fn typeset(&mut self) -> Outcome {
        let mut outcome = self.run();
        for _ in 1..5 {
            if !outcome.unsettled || outcome.history > 2 {
                break;
            }
            outcome = self.run();
        }
        outcome
    }
}
