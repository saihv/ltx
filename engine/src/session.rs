//! Typesetting the same document again and again, doing only what has changed.
//!
//! A running TeX is a value, so it can be put aside at any moment between commands and
//! taken up again. A session does that at the start of the document, at
//! `\begin{document}`, and now and then after. When the files have changed it goes back
//! to the last moment by which none of the changes had been read.

use crate::fonts::{Embedded, Fonts};
use crate::host::{Kind, Stream, World};
use crate::tex::{Tex, NORMAL};
use crate::write::Body;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A file that was asked for, and what there was.
#[derive(Clone, PartialEq)]
pub struct Seen {
    pub name: String,
    pub kind: Kind,
    pub stamp: Option<u64>,
}

/// TeX at a moment between two commands, about to read a line of a file.
struct Point {
    tex: Tex,
    /// The upper part of memory, where the one-word nodes are.
    high: Vec<crate::host::Word>,
    begins: bool,
}

/// What lasts from one run to the next.
#[derive(Default)]
pub struct Keeper {
    points: Vec<Point>,
    /// When the last point was made, and how long that took.
    last: Option<(Instant, Duration)>,
    pub cache: Cache,
}

/// Parts of the PDF that come out the same as last time.
#[derive(Default)]
pub struct Cache {
    squeezed: HashMap<u64, (bool, Arc<Vec<u8>>)>,
    pub fonts: Option<(u64, Fonts)>,
    pub embedded: HashMap<(usize, [bool; 256]), Arc<(Embedded, Arc<Vec<u8>>)>>,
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
    let mut words = bytes.chunks_exact(8);
    let mut state = 0x9E37_79B9_7F4A_7C15 ^ bytes.len() as u64;
    for word in &mut words {
        state = mix(state ^ u64::from_le_bytes(word.try_into().unwrap()), 0xA076_1D64_78BD_642F);
    }
    let mut last = [0; 8];
    last[..words.remainder().len()].copy_from_slice(words.remainder());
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
const WORTH: u32 = 12;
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
        let due = keeper.last.is_some_and(|(at, cost)| at.elapsed() > cost.max(Duration::from_millis(4)) * WORTH);
        // Before the document begins only its beginning matters: that is where most time goes.
        let begun = keeper.points.iter().any(|p| p.begins);
        if !(first || begins && !begun || begun && due) {
            return None;
        }
        let start = Instant::now();
        let mut tex = self.kept();
        // Reading the line will count it again.
        tex.line -= 1;
        let high = self.mem[self.hi_mem_min as usize..=self.mem_end as usize].to_vec();
        let keeper = self.keeper.as_mut().unwrap();
        keeper.points.push(Point { tex, high, begins });
        if keeper.points.len() > MOST_POINTS {
            // Every other one goes, but never the first two.
            let mut i = 0;
            keeper.points.retain(|p| {
                i += 1;
                i <= 1 || p.begins || i % 2 == 0
            });
        }
        keeper.last = Some((Instant::now(), start.elapsed()));
        None
    }

    fn go_back(&mut self, point: &Point) {
        self.restore(&point.tex);
        let start = point.tex.hi_mem_min as usize;
        self.mem[start..start + point.high.len()].copy_from_slice(&point.high);
        self.host.refresh();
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
}

pub struct Session {
    world: Arc<dyn World>,
    /// What to say to TeX first, such as `&latex paper`.
    line: String,
    tex: Option<Tex>,
}

impl Session {
    pub fn new(world: Arc<dyn World>, line: impl Into<String>) -> Self {
        Session { world, line: line.into(), tex: None }
    }

    /// One run of TeX, from wherever the last one is still good.
    pub fn run(&mut self) -> Outcome {
        let mut tex = self.tex.take().unwrap_or_else(|| Tex::latex(self.world.clone()));
        let mut keeper = tex.keeper.take().unwrap_or_default();
        while keeper.points.last().is_some_and(|p| !p.tex.host.still_good()) {
            keeper.points.pop();
        }
        keeper.last = Some((Instant::now(), Duration::ZERO));
        let mut reused = 0;
        let history = if let Some(point) = keeper.points.last() {
            tex.go_back(point);
            reused = tex.pdf.pages.len();
            tex.keeper = Some(keeper);
            tex.resume()
        } else {
            let mut fresh = Tex::latex(self.world.clone());
            fresh.host.typed.push_back(self.line.clone().into_bytes());
            fresh.keeper = Some(keeper);
            tex = fresh;
            tex.go()
        };
        let outcome = Outcome { history, pages: tex.pdf.pages.len(), reused, unsettled: !tex.host.settled() };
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
