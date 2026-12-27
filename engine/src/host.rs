//! What Knuth's source leaves to the machine: words of memory, files, the terminal.

use crate::tex::*;
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::Arc;

// --- Memory

/// One word of TeX's memory: a number, a ratio, two halves or four quarters.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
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

pub fn zeros<T: Clone + Default>(count: i32) -> Vec<T> {
    vec![T::default(); count as usize]
}

/// Pascal rounds halves away from zero, as `f64::round` does.
#[inline]
pub fn round(x: f64) -> i32 {
    x.round() as i32
}

/// How big everything is. Fixed when TeX was compiled, once; chosen at the start now.
#[derive(Clone, Debug)]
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
}

impl Sizes {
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
        }
    }
}

// --- Files

/// Where files come from and go to.
pub trait World: Send + Sync {
    fn read(&self, name: &str) -> Option<Arc<[u8]>>;
    fn write(&self, name: &str, bytes: &[u8]) -> bool;
    /// A line from the person at the terminal, without its end.
    fn ask(&self) -> Option<Vec<u8>>;
    fn say(&self, bytes: &[u8]);
}

/// The plain world: one folder, standard input and standard output.
pub struct Folder(pub PathBuf);

impl World for Folder {
    fn read(&self, name: &str) -> Option<Arc<[u8]>> {
        std::fs::read(self.0.join(name)).ok().map(Arc::from)
    }

    fn write(&self, name: &str, bytes: &[u8]) -> bool {
        std::fs::write(self.0.join(name), bytes).is_ok()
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
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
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
#[derive(Clone, Default)]
pub struct Reader {
    bytes: Arc<[u8]>,
    at: usize,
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
        let rest = &self.bytes[self.at..];
        let end = rest.iter().position(|&b| b == b'\n').unwrap_or(rest.len());
        self.at += end + 1;
        let line = &rest[..end];
        Some(line.strip_suffix(b"\r").unwrap_or(line))
    }
}

/// A format file, a word at a time, as Pascal had it: a window on the current word.
#[derive(Clone, Default)]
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
        let Reader { bytes, at } = &mut self.file;
        self.window = Word(bytes.get(*at..*at + 8).map_or(0, |b| u64::from_le_bytes(b.try_into().unwrap())));
        *at += 8;
    }
    pub fn eof(&self) -> bool {
        self.file.at > self.file.bytes.len()
    }
}

/// Everything TeX knows of the outside.
#[derive(Clone)]
pub struct Host {
    world: Arc<dyn World>,
    readers: HashMap<Stream, Reader>,
    writers: HashMap<Stream, (String, Vec<u8>)>,
    said: Vec<u8>,
    pub tfm_file: Reader,
    pub fmt_file: Words,
}

impl Host {
    pub fn new(world: Arc<dyn World>) -> Self {
        Host {
            world,
            readers: HashMap::new(),
            writers: HashMap::new(),
            said: Vec::new(),
            tfm_file: Reader::default(),
            fmt_file: Words::default(),
        }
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
    /// Run to the end, however it ends, and say how it went: 0 is spotless, 3 is fatal.
    pub fn go(&mut self) -> i32 {
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run()));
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

    fn open_in(&mut self) -> Option<Reader> {
        // TeX names its system areas like this. Where they are is the world's business.
        let name = self.name();
        let name =
            ["TeXinputs:", "TeXfonts:", "TeXformats:"].iter().find_map(|area| name.strip_prefix(area)).unwrap_or(&name);
        self.host.world.read(name).map(|bytes| Reader { bytes, at: 0 })
    }

    pub(crate) fn a_open_in(&mut self, stream: Stream) -> bool {
        let file = self.open_in();
        file.map(|f| self.host.readers.insert(stream, f)).is_some()
    }

    pub(crate) fn b_open_in(&mut self, _: Stream) -> bool {
        let file = self.open_in();
        file.map(|f| self.host.tfm_file = f).is_some()
    }

    pub(crate) fn w_open_in(&mut self, _: Stream) -> bool {
        let Some(file) = self.open_in() else { return false };
        self.host.fmt_file = Words { file, ..Words::default() };
        self.host.fmt_file.get(); // Pascal's reset fills the window
        true
    }

    pub(crate) fn a_open_out(&mut self, stream: Stream) -> bool {
        let name = self.name();
        // Made at once, so that a name we cannot write is refused here and not at the end.
        self.host.world.write(&name, b"") && {
            self.host.writers.insert(stream, (name, Vec::new()));
            true
        }
    }

    pub(crate) fn b_open_out(&mut self, stream: Stream) -> bool {
        self.a_open_out(stream)
    }

    pub(crate) fn w_open_out(&mut self, stream: Stream) -> bool {
        self.host.fmt_file = Words::default();
        self.a_open_out(stream)
    }

    fn finish(&mut self, stream: Stream) {
        if let Some((name, bytes)) = self.host.writers.remove(&stream) {
            self.host.world.write(&name, &bytes);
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
        let asked;
        let line = if stream == Stream::TermIn {
            self.host.flush();
            asked = self.host.world.ask();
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
        if let Some((_, bytes)) = self.host.writers.get_mut(&Stream::DviFile) {
            bytes.extend(self.dvi_buf[a as usize..=b as usize].iter().map(|&b| b as u8));
        }
    }

    pub(crate) fn flush_terminal(&mut self) {
        self.host.flush();
    }

    pub(crate) fn load_strings(&mut self) {
        for text in POOL {
            for byte in text.bytes() {
                self.str_pool[self.pool_ptr as usize] = byte.into();
                self.pool_ptr += 1;
            }
            self.make_string();
        }
    }
}
