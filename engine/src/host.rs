//! What Knuth's source leaves to the machine: words of memory, files, the terminal.

use crate::session::{digest, Seen};
use crate::tex::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::Arc;

// --- Memory

// Macros of tex.web that the translator spells out where they are used.
pub(crate) const NULL_FLAG: i32 = -0o10000000000;
pub(crate) const CS_TOKEN_FLAG: i32 = 0o7777;
pub(crate) const INFINITY: i32 = 0o17777777777;
pub(crate) const BOX_VAL: i32 = 4;

/// One word of TeX's memory: a number, a ratio, two halves or four quarters.
#[derive(Clone, Copy, Default, PartialEq, Eq, bytemuck::Zeroable, bytemuck::Pod, Serialize, Deserialize)]
#[repr(transparent)]
pub struct Word(u64);

macro_rules! quarter {
    ($get:ident, $set:ident, $shift:literal) => {
        #[inline(always)]
        pub fn $get(self) -> i32 {
            (self.0 >> $shift) as u16 as i32
        }
        #[inline(always)]
        pub fn $set(&mut self, value: i32) {
            self.0 = self.0 & !(0xFFFF << $shift) | u64::from(value as u16) << $shift;
        }
    };
}

impl Word {
    quarter!(b0, set_b0, 0);
    quarter!(b1, set_b1, 16);
    quarter!(b2, set_b2, 32);
    quarter!(b3, set_b3, 48);

    /// The left half shares its bits with the first two quarters.
    #[inline(always)]
    pub fn lh(self) -> i32 {
        self.0 as i32
    }
    #[inline(always)]
    pub fn set_lh(&mut self, value: i32) {
        self.0 = self.0 & !0xFFFF_FFFF | u64::from(value as u32);
    }
    #[inline(always)]
    pub fn rh(self) -> i32 {
        (self.0 >> 32) as i32
    }
    #[inline(always)]
    pub fn set_rh(&mut self, value: i32) {
        self.0 = self.0 & 0xFFFF_FFFF | u64::from(value as u32) << 32;
    }
    /// A number shares its bits with the significant half of a ratio, because TeX
    /// checks that ratios are sound (§186) by looking at them as numbers.
    #[inline(always)]
    pub fn int(self) -> i32 {
        self.rh()
    }
    #[inline(always)]
    pub fn set_int(&mut self, value: i32) {
        self.set_rh(value);
    }
    #[inline(always)]
    pub fn gr(self) -> f64 {
        f64::from_bits(self.0)
    }
    #[inline(always)]
    pub fn set_gr(&mut self, value: f64) {
        // Knuth's logs were made with short ratios; `single` gives the same digits.
        let value = if cfg!(feature = "single") { f64::from(value as f32) } else { value };
        self.0 = value.to_bits();
    }
}

/// Room for so many, all zero. It costs nothing until it is used.
pub fn zeros<T: bytemuck::Zeroable>(count: i32) -> Vec<T> {
    bytemuck::zeroed_vec(count as usize)
}

/// Pascal rounds halves away from zero, as `f64::round` does.
#[inline]
pub fn round(x: f64) -> i32 {
    x.round() as i32
}

/// `x * n / d`, rounded to the nearest, halves away from zero.
#[inline]
pub(crate) fn scale(x: i32, n: i32, d: i32) -> i32 {
    let product = i64::from(x) * i64::from(n);
    let half = i64::from(d) / 2;
    ((product + if product < 0 { -half } else { half }) / i64::from(d)) as i32
}

/// How big everything is. Fixed when TeX was compiled, once; chosen at the start now.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sizes {
    pub mem_min: i32,
    pub mem_bot: i32,
    pub mem_top: i32,
    pub mem_max: i32,
    pub buf_size: i32,
    pub error_line: i32,
    pub half_error_line: i32,
    pub max_print_line: i32,
    pub stack_size: i32,
    pub max_in_open: i32,
    pub font_max: i32,
    pub font_mem_size: i32,
    pub param_size: i32,
    pub nest_size: i32,
    pub max_strings: i32,
    pub string_vacancies: i32,
    pub pool_size: i32,
    pub save_size: i32,
    pub trie_size: i32,
    pub trie_op_size: i32,
    pub dvi_buf_size: i32,
    pub expand_depth: i32,
    pub hyph_size: i32,
}

impl Sizes {
    /// Room for anything on arXiv.
    pub fn latex() -> Self {
        Sizes {
            mem_top: 12_000_000,
            mem_max: 12_000_000,
            stack_size: 10_000,
            max_in_open: 127,
            font_max: 9000,
            font_mem_size: 8_000_000,
            param_size: 20_000,
            nest_size: 1000,
            max_strings: 500_000,
            pool_size: 12_000_000,
            save_size: 200_000,
            trie_size: 1_100_000,
            trie_op_size: 35111,
            dvi_buf_size: 65536,
            hyph_size: 8191,
            // Messages are for a program to read, so they are not cut into lines.
            max_print_line: 10_000,
            error_line: 254,
            half_error_line: 127,
            ..Self::standard()
        }
    }

    /// Knuth's defaults, with room for a long document.
    pub fn standard() -> Self {
        Sizes {
            mem_min: 0,
            mem_bot: 0,
            mem_top: 500_000,
            mem_max: 500_000,
            buf_size: 200_000,
            error_line: 79,
            half_error_line: 50,
            max_print_line: 79,
            pool_size: 200_000,
            dvi_buf_size: 16384,
            ..Self::torture()
        }
    }

    /// What `tripman.tex` asks for, and Knuth's own defaults for the rest.
    pub fn torture() -> Self {
        Sizes {
            mem_min: 1,
            mem_bot: 1,
            mem_top: 3000,
            mem_max: 3000,
            buf_size: 500,
            error_line: 64,
            half_error_line: 32,
            max_print_line: 72,
            stack_size: 200,
            max_in_open: 6,
            font_max: 75,
            font_mem_size: 20000,
            param_size: 60,
            nest_size: 40,
            max_strings: 3000,
            string_vacancies: 8000,
            pool_size: 32000,
            save_size: 600,
            trie_size: 8000,
            trie_op_size: 500,
            dvi_buf_size: 800,
            expand_depth: 10000,
            hyph_size: 307,
        }
    }
}

// --- Files

/// What a file is wanted for, as places to look differ.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Kind {
    /// Anything that LaTeX reads or includes.
    Tex,
    /// Font metrics, `.tfm`.
    Metrics,
    /// A format, `.fmt`.
    Format,
    /// What the PDF needs: maps, encodings, outlines, virtual fonts.
    Font,
}

/// A file found, under the name it turned out to have.
#[derive(Clone)]
pub struct File {
    pub name: String,
    pub bytes: Arc<[u8]>,
}

/// A moment, as a clock on the wall shows it.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub hour: i32,
    pub minute: i32,
    pub second: i32,
    /// Minutes ahead of UTC.
    pub zone: i32,
}

impl Now {
    /// A time where this machine is, as TeX has always told it.
    pub fn local(time: std::time::SystemTime) -> Now {
        Now::from(&chrono::DateTime::<chrono::Local>::from(time).fixed_offset())
    }

    pub fn utc(time: std::time::SystemTime) -> Now {
        Now::from(&chrono::DateTime::<chrono::Utc>::from(time).fixed_offset())
    }

    fn from(time: &chrono::DateTime<chrono::FixedOffset>) -> Now {
        use chrono::{Datelike, Timelike};
        Now {
            year: time.year(),
            month: time.month() as i32,
            day: time.day() as i32,
            hour: time.hour() as i32,
            minute: time.minute() as i32,
            second: time.second() as i32,
            zone: time.offset().local_minus_utc() / 60,
        }
    }

    /// As a PDF writes it.
    pub fn pdf(&self) -> String {
        let zone = match self.zone {
            0 => "Z".to_string(),
            z => format!("{}{:02}'{:02}'", if z < 0 { '-' } else { '+' }, z.abs() / 60, z.abs() % 60),
        };
        format!(
            "D:{:04}{:02}{:02}{:02}{:02}{:02}{zone}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

/// Where files come from and go to.
pub trait World: Send + Sync {
    fn read(&self, name: &str, kind: Kind) -> Option<File>;
    /// Something that changes when `read` would give something else; none if it would
    /// give nothing. Reading and hashing always works, but asking may be quicker.
    fn stamp(&self, name: &str, kind: Kind) -> Option<u64> {
        self.read(name, kind).map(|f| crate::session::hash((&f.name, crate::session::digest(&f.bytes))))
    }
    fn modified(&self, _name: &str) -> Option<Now> {
        None
    }
    /// The time, or what SOURCE_DATE_EPOCH says it is.
    fn now(&self) -> Now {
        let fixed = std::env::var("SOURCE_DATE_EPOCH").ok().and_then(|s| s.parse().ok());
        match fixed {
            Some(seconds) => Now::utc(std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds)),
            None => Now::local(std::time::SystemTime::now()),
        }
    }
    /// How to draw a font: its line of a map file, if this world knows without reading one.
    fn map_line(&self, _font: &str) -> Option<String> {
        None
    }
    /// A font as Metafont draws it, if it can. `draw` runs Metafont, which takes a while,
    /// so a world may keep what it made.
    fn drawing(
        &self,
        _font: &str,
        draw: &dyn Fn() -> Option<Result<Vec<u8>, String>>,
    ) -> Option<Result<Vec<u8>, String>> {
        draw()
    }
    fn write(&self, name: &str, bytes: &[u8]) -> bool;
    /// A line from the person at the terminal, without its end.
    fn ask(&self) -> Option<Vec<u8>>;
    fn say(&self, bytes: &[u8]);
}

/// The plain world: one folder, standard input and standard output.
pub struct Folder(pub PathBuf);

impl World for Folder {
    fn read(&self, name: &str, _: Kind) -> Option<File> {
        std::fs::read(self.0.join(name)).ok().map(|bytes| File { name: name.into(), bytes: bytes.into() })
    }

    fn write(&self, name: &str, bytes: &[u8]) -> bool {
        let path = self.0.join(name);
        std::fs::read(&path).is_ok_and(|old| old == bytes) || std::fs::write(path, bytes).is_ok()
    }

    fn ask(&self) -> Option<Vec<u8>> {
        let mut line = Vec::new();
        let read = std::io::stdin().lock().read_until(b'\n', &mut line).ok()?;
        while matches!(line.last(), Some(b'\n' | b'\r')) {
            line.pop();
        }
        (read > 0).then_some(line)
    }

    fn say(&self, bytes: &[u8]) {
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(bytes).and_then(|()| out.flush());
    }
}

/// The names TeX has for its files.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Stream {
    TermIn,
    TermOut,
    LogFile,
    DviFile,
    TfmFile,
    FmtFile,
    InputFile(i32),
    ReadFile(i32),
    WriteFile(i32),
}

/// A file being read. Its bytes are shared, so copying a TeX copies only a position.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Reader {
    #[serde(skip, default = "nothing")]
    bytes: Arc<[u8]>,
    at: usize,
    /// Which of the files seen this is.
    seen: usize,
    /// In a checkpoint, a digest of what had been read of it.
    read: u64,
}

fn nothing() -> Arc<[u8]> {
    Arc::from([])
}

impl Reader {
    #[inline]
    pub fn byte(&self) -> i32 {
        i32::from(self.bytes.get(self.at).copied().unwrap_or(0))
    }
    #[inline]
    pub fn get(&mut self) {
        self.at += 1;
    }
    pub fn eof(&self) -> bool {
        self.at >= self.bytes.len()
    }

    /// The next line, without its end; a last line needs no newline.
    fn line(&mut self) -> Option<&[u8]> {
        if self.eof() {
            return None;
        }
        let line = lines(&self.bytes[self.at..]).next()?;
        self.at += line.len();
        Some(without_end(line))
    }
}

/// Lines and their ends, which may be LF, CR LF, or CR as on old Macs.
pub fn lines(mut rest: &[u8]) -> impl Iterator<Item = &[u8]> {
    std::iter::from_fn(move || {
        let end = rest.iter().position(|b| matches!(b, b'\n' | b'\r'));
        let length = end.map_or(rest.len(), |i| i + 1 + usize::from(rest[i..].starts_with(b"\r\n")));
        let (line, more) = rest.split_at(length);
        rest = more;
        Some(line).filter(|l| !l.is_empty())
    })
}

pub fn without_end(line: &[u8]) -> &[u8] {
    let end = line.iter().rposition(|b| !matches!(b, b'\n' | b'\r')).map_or(0, |i| i + 1);
    &line[..end]
}

/// A format file, a word at a time, as Pascal had it: a window on the current word.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Words {
    window: Word,
    file: Reader,
    out: Vec<u8>,
}

impl Words {
    #[inline]
    pub fn now(&self) -> Word {
        self.window
    }
    #[inline]
    pub fn word(&mut self) -> &mut Word {
        &mut self.window
    }
    pub fn set(&mut self, word: Word) {
        self.window = word;
    }
    pub fn put(&mut self) {
        self.out.extend(self.window.0.to_le_bytes());
    }
    pub fn get(&mut self) {
        let Reader { bytes, at, .. } = &mut self.file;
        self.window = Word(bytes.get(*at..*at + 8).map_or(0, |b| u64::from_le_bytes(b.try_into().unwrap())));
        *at += 8;
    }
    pub fn eof(&self) -> bool {
        self.file.at > self.file.bytes.len()
    }
}

/// Everything TeX knows of the outside.
#[derive(Clone, Serialize, Deserialize)]
pub struct Host {
    #[serde(skip, default = "nowhere")]
    world: Arc<dyn World>,
    readers: HashMap<Stream, Reader>,
    writers: HashMap<Stream, (String, Vec<u8>)>,
    said: Vec<u8>,
    /// Lines to be read as if typed, before anyone is asked.
    pub typed: VecDeque<Vec<u8>>,
    /// With a PDF to make, pages stay here instead of going to a file.
    pub paged: bool,
    page: Vec<u8>,
    /// The name of the last file found.
    pub(crate) found: String,
    /// What to call the job, if not after its first file.
    pub job: Option<String>,
    #[serde(skip)]
    pub deadline: Option<std::time::Instant>,
    #[serde(skip)]
    pub timed_out: bool,
    /// The transcript, once it is closed.
    #[serde(skip)]
    pub(crate) last_log: Vec<u8>,
    /// Every file asked for so far, in order, whether it was there or not.
    seen: Vec<Seen>,
    pub tfm_file: Reader,
    #[serde(skip)]
    pub fmt_file: Words,
}

/// The world of a host that was brought back, until it is told where it is.
fn nowhere() -> Arc<dyn World> {
    Arc::new(Folder(PathBuf::new()))
}

/// Includes negative lookups. Scoped to one checkpoint search.
#[derive(Default)]
pub(crate) struct Inputs {
    stamps: HashMap<Kind, HashMap<String, Option<u64>>>,
}

impl Inputs {
    fn stamp(&mut self, world: &dyn World, seen: &Seen) -> Option<u64> {
        let names = self.stamps.entry(seen.kind).or_default();
        if let Some(stamp) = names.get(&seen.name) {
            return *stamp;
        }
        let stamp = world.stamp(&seen.name, seen.kind);
        names.insert(seen.name.clone(), stamp);
        stamp
    }
}

impl Host {
    pub fn new(world: Arc<dyn World>) -> Self {
        Host {
            world,
            readers: HashMap::new(),
            writers: HashMap::new(),
            said: Vec::new(),
            typed: VecDeque::new(),
            paged: false,
            page: Vec::new(),
            found: String::new(),
            job: None,
            deadline: None,
            timed_out: false,
            last_log: Vec::new(),
            seen: Vec::new(),
            tfm_file: Reader::default(),
            fmt_file: Words::default(),
        }
    }

    /// Read a file, remembering that it was asked for.
    fn read(&mut self, name: &str, kind: Kind) -> Option<(File, usize)> {
        let file = self.world.read(name, kind);
        let stamp = self.world.stamp(name, kind);
        let seen = Seen { name: name.into(), kind, stamp };
        let index = self.seen.iter().rposition(|s| *s == seen).unwrap_or_else(|| {
            self.seen.push(seen);
            self.seen.len() - 1
        });
        file.map(|f| (f, index))
    }

    /// The bytes of a file that a document names, tried as it is and then as TeX.
    pub(crate) fn bytes_of(&mut self, name: &str) -> Option<Arc<[u8]>> {
        self.read(name, Kind::Tex).or_else(|| self.read(&format!("{name}.tex"), Kind::Tex)).map(|f| f.0.bytes)
    }

    /// Whether all that was read, as far as it was read, is still the same.
    pub(crate) fn still_good(&self, world: &dyn World, inputs: &mut Inputs) -> bool {
        self.seen.iter().enumerate().all(|(i, seen)| {
            let open = || self.readers.values().find(|r| r.seen == i);
            inputs.stamp(world, seen) == seen.stamp
                || open().is_some_and(|old| {
                    world
                        .read(&seen.name, seen.kind)
                        .is_some_and(|new| new.bytes.get(..old.at).map(digest) == Some(old.read))
                })
        })
    }

    /// Get ready to be kept: remember what was read of open files, not the files.
    pub(crate) fn rest(&mut self) {
        for reader in self.readers.values_mut() {
            reader.read = digest(&reader.bytes[..reader.at]);
            reader.bytes = nothing();
        }
        self.tfm_file = Reader::default();
        self.fmt_file = Words::default();
    }

    pub(crate) fn wake(&mut self, world: Arc<dyn World>) {
        self.world = world;
    }

    /// Whether nothing that was read has changed since, by this run's own writing.
    pub(crate) fn settled(&self) -> bool {
        self.seen.iter().all(|s| self.world.stamp(&s.name, s.kind) == s.stamp)
    }

    /// Take open files as they are now; what was read of them is the same.
    pub(crate) fn refresh(&mut self) {
        for reader in self.readers.values_mut() {
            let seen = &mut self.seen[reader.seen];
            if let Some(new) = self.world.read(&seen.name, seen.kind) {
                reader.bytes = new.bytes;
                seen.stamp = self.world.stamp(&seen.name, seen.kind);
            }
        }
    }

    pub(crate) fn next_line(&self, stream: Stream) -> Option<&[u8]> {
        let reader = self.readers.get(&stream)?;
        lines(reader.bytes.get(reader.at..)?).next().map(without_end)
    }

    pub(crate) fn font_file(&self, name: &str) -> Option<Arc<[u8]>> {
        self.world.read(name, Kind::Font).map(|f| f.bytes)
    }

    pub(crate) fn drawing(&self, font: &str) -> Option<Result<Vec<u8>, String>> {
        self.world.drawing(font, &|| Some(crate::metafont::make(self.world.clone(), font)?.map(|made| made.letters)))
    }

    pub(crate) fn map_line(&self, font: &str) -> Option<String> {
        self.world.map_line(font)
    }

    pub(crate) fn metrics(&self, name: &str) -> Option<Arc<[u8]>> {
        self.world.read(&format!("{name}.tfm"), Kind::Metrics).map(|f| f.bytes)
    }

    pub(crate) fn save(&self, name: &str, bytes: &[u8]) -> bool {
        self.world.write(name, bytes)
    }

    pub(crate) fn now(&self) -> Now {
        self.world.now()
    }

    pub(crate) fn date(&self, name: Option<&str>) -> String {
        name.map_or_else(|| Some(self.now()), |n| self.world.modified(n)).map_or(String::new(), |t| t.pdf())
    }

    pub(crate) fn modified(&self, name: &str) -> String {
        self.date(Some(name))
    }

    pub(crate) fn is_writing(&self, stream: Stream) -> bool {
        self.writers.contains_key(&stream)
    }

    pub(crate) fn written(&self, stream: Stream) -> &[u8] {
        self.writers.get(&stream).map_or(&[], |w| &w.1)
    }

    /// The transcript, once it is closed.
    pub fn transcript(&self) -> &[u8] {
        &self.last_log
    }

    /// The names of all files that were asked for and found.
    pub fn read_files(&self) -> impl Iterator<Item = (&str, Kind)> {
        self.seen.iter().filter(|s| s.stamp.is_some()).map(|s| (s.name.as_str(), s.kind))
    }

    pub(crate) fn take_page(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.page)
    }

    fn flush(&mut self) {
        if !self.said.is_empty() {
            self.world.say(&std::mem::take(&mut self.said));
        }
    }
}

/// Thrown by `leave`: TeX's one jump out of everything.
struct Left;

impl Tex {
    /// A TeX with the primitives that LaTeX needs, and pages that become a PDF.
    pub fn latex(world: Arc<dyn World>) -> Self {
        let mut tex = Tex::new(Host::new(world), Sizes::latex());
        tex.ltx_on = true;
        tex.host.paged = true;
        tex
    }

    /// Run to the end, however it ends, and say how it went: 0 is spotless, 3 is fatal.
    pub fn go(&mut self) -> i32 {
        self.until_the_end(Tex::run)
    }

    /// Go on from a moment between two commands.
    pub(crate) fn resume(&mut self) -> i32 {
        self.until_the_end(|tex| {
            tex.resuming = true;
            tex.main_control();
            tex.final_cleanup();
            tex.close_files_and_terminate();
        })
    }

    fn until_the_end(&mut self, work: impl FnOnce(&mut Tex)) -> i32 {
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(self)));
        if let Err(thrown) = run {
            if !thrown.is::<Left>() {
                self.host.flush();
                std::panic::resume_unwind(thrown);
            }
            self.close_files_and_terminate();
        }
        for stream in self.host.writers.keys().copied().collect::<Vec<_>>() {
            self.finish(stream);
        }
        self.host.flush();
        self.history
    }

    pub(crate) fn leave(&mut self) -> ! {
        std::panic::resume_unwind(Box::new(Left))
    }

    fn name(&self) -> String {
        let bytes: Vec<u8> = self.name_of_file.to_vec();
        String::from_utf8_lossy(&bytes).trim_end_matches([' ', '\0']).to_string()
    }

    fn open_in(&mut self, kind: Kind) -> Option<Reader> {
        // TeX names its system areas like this. Where they are is the world's business.
        let name = self.name();
        let name =
            ["TeXinputs:", "TeXfonts:", "TeXformats:"].iter().find_map(|area| name.strip_prefix(area)).unwrap_or(&name);
        let mut read = |name: &str| self.host.read(name, kind);
        let (file, seen) = if self.ltx_on && kind == Kind::Tex {
            // `\input name` means name.tex if there is one, and else the name itself.
            let plain = name.strip_suffix(".tex");
            let full = if plain.is_some() { name.to_string() } else { format!("{name}.tex") };
            match read(&full) {
                None => read(plain.unwrap_or(name)),
                found => found,
            }
        } else {
            read(name)
        }?;
        self.host.found = file.name;
        Some(Reader { bytes: file.bytes, at: 0, seen, read: 0 })
    }

    pub(crate) fn a_open_in(&mut self, stream: Stream) -> bool {
        let file = self.open_in(Kind::Tex);
        file.map(|f| self.host.readers.insert(stream, f)).is_some()
    }

    pub(crate) fn b_open_in(&mut self, _: Stream) -> bool {
        let file = self.open_in(Kind::Metrics);
        file.map(|f| self.host.tfm_file = f).is_some()
    }

    pub(crate) fn w_open_in(&mut self, _: Stream) -> bool {
        let Some(file) = self.open_in(Kind::Format) else { return false };
        self.host.fmt_file = Words { file, ..Words::default() };
        self.host.fmt_file.get(); // Pascal's reset fills the window
        true
    }

    pub(crate) fn a_open_out(&mut self, stream: Stream) -> bool {
        let name = self.name();
        // Knuth's TeX makes it at once. LaTeX rewrites the files it has just read, and those
        // had better stay as they are until there is something new to put in them.
        (self.ltx_on || self.host.world.write(&name, b"")) && {
            self.host.writers.insert(stream, (name, Vec::new()));
            true
        }
    }

    pub(crate) fn b_open_out(&mut self, stream: Stream) -> bool {
        if self.host.paged {
            return true;
        }
        self.a_open_out(stream)
    }

    pub(crate) fn w_open_out(&mut self, stream: Stream) -> bool {
        self.host.fmt_file = Words::default();
        self.a_open_out(stream)
    }

    fn finish(&mut self, stream: Stream) {
        if let Some((name, bytes)) = self.host.writers.remove(&stream) {
            self.host.world.write(&name, &bytes);
            if stream == Stream::LogFile {
                self.host.last_log = bytes;
            }
        }
    }

    pub(crate) fn a_close(&mut self, stream: Stream) {
        self.host.readers.remove(&stream);
        self.finish(stream);
    }

    pub(crate) fn b_close(&mut self, stream: Stream) {
        self.finish(stream);
    }

    pub(crate) fn w_close(&mut self, stream: Stream) {
        if let Some((_, bytes)) = self.host.writers.get_mut(&stream) {
            *bytes = std::mem::take(&mut self.host.fmt_file.out);
        }
        self.finish(stream);
    }

    /// The next line into `buffer[first..last]`, without trailing spaces.
    pub(crate) fn input_ln(&mut self, stream: Stream, _bypass_eoln: bool) -> bool {
        let instead = self.consider(stream);
        let asked;
        let line = if instead.is_some() {
            instead
        } else if stream == Stream::TermIn {
            self.host.flush();
            asked = self.host.typed.pop_front().or_else(|| self.host.world.ask());
            asked.as_deref()
        } else {
            self.host.readers.get_mut(&stream).and_then(Reader::line)
        };
        let first = self.first as usize;
        self.last = self.first; // as Matthew 19:30 has it, Knuth notes
        let Some(line) = line else { return false };
        let end = line.iter().rposition(|&b| b != b' ').map_or(0, |i| i + 1);
        let last = first + end;
        // Trailing spaces count: they were in the buffer before they were dropped.
        self.max_buf_stack = self.max_buf_stack.max((first + line.len()) as i32);
        if self.max_buf_stack >= self.size.buf_size {
            self.write_text(Stream::TermOut, "Buffer size exceeded!\n");
            self.leave();
        }
        for (to, &from) in self.buffer[first..last].iter_mut().zip(line) {
            *to = self.xord[usize::from(from)];
        }
        self.last = last as i32;
        true
    }

    #[inline]
    pub(crate) fn write_byte(&mut self, stream: Stream, byte: u8) {
        if stream == Stream::TermOut {
            self.host.said.push(byte);
        } else if let Some((_, bytes)) = self.host.writers.get_mut(&stream) {
            bytes.push(byte);
        }
    }

    pub(crate) fn write_text(&mut self, stream: Stream, text: &str) {
        text.bytes().for_each(|b| self.write_byte(stream, b));
    }

    pub(crate) fn write_int(&mut self, stream: Stream, value: i32) {
        self.write_text(stream, &value.to_string());
    }

    pub(crate) fn write_dvi(&mut self, a: i32, b: i32) {
        if self.host.paged {
            self.host.page.extend(&self.dvi_buf[a as usize..=b as usize]);
        } else if let Some((_, bytes)) = self.host.writers.get_mut(&Stream::DviFile) {
            bytes.extend(&self.dvi_buf[a as usize..=b as usize]);
        }
    }

    pub(crate) fn flush_terminal(&mut self) {
        self.host.flush();
    }

    pub(crate) fn load_strings(&mut self) {
        for text in POOL {
            for byte in text.bytes() {
                self.str_pool[self.pool_ptr as usize] = byte;
                self.pool_ptr += 1;
            }
            self.make_string();
        }
    }
}
