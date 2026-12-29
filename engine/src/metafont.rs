//! Fonts that exist only as programs.
//!
//! Before outlines there was Metafont: a font is a program that draws its letters for one
//! printer. Some are still loved, such as `bbm`. `mf.rs` is Knuth's Metafont, translated
//! as `tex.rs` is, and this runs it, fine enough for any printer, and reads its answer.

pub use crate::host::{round, zeros, Word};
use crate::host::{Kind, World};
use crate::mf::*;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// Dots to the inch.
pub const FINE: i32 = 1200;

/// The names Metafont has for its files.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stream {
    TermIn,
    TermOut,
    LogFile,
    GfFile,
    TfmFile,
    BaseFile,
    InputFile(i32),
}

/// What Metafont sees of the world: files to read, and one to write.
pub struct Desk {
    world: Arc<dyn World>,
    /// What is read before the font, under its name, as that is what the font will go by.
    first: Option<Vec<u8>>,
    typed: Option<Vec<u8>>,
    readers: HashMap<Stream, (Arc<[u8]>, usize)>,
    drawn: Vec<u8>,
    metrics: Vec<u8>,
    log: Vec<u8>,
}

/// A font as Metafont makes it.
pub struct Made {
    /// Its letters, in Metafont's own compact form.
    pub letters: Vec<u8>,
    /// Its `.tfm`.
    pub metrics: Vec<u8>,
}

/// Thrown by `leave`.
struct Left;

/// Run the program that draws a font, if there is one. Gives the font, or what went wrong.
pub fn make(world: Arc<dyn World>, font: &str) -> Option<Result<Made, String>> {
    world.read(&format!("{font}.mf"), Kind::Font)?;
    let first = format!(
        "input plain;\nmode_def ltx = proofing:=0; tracingtitles:=0; pixels_per_inch:={FINE}; blacker:=0; fillin:=0; o_correction:=1;\n\
         fontmaking:=1; enddef;\n\
         mode:=ltx; batchmode; input {font}\nend\n"
    );
    let desk = Desk {
        world,
        first: Some(first.into_bytes()),
        typed: Some(font.into()),
        readers: HashMap::new(),
        drawn: Vec::new(),
        metrics: Vec::new(),
        log: Vec::new(),
    };
    let mut mf = Mf::new(desk);
    if let Err(thrown) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| mf.run())) {
        if !thrown.is::<Left>() {
            return Some(Err("Metafont crashed; this is a bug, please report it".into()));
        }
    }
    if mf.host.drawn.is_empty() || mf.host.metrics.is_empty() {
        let log = String::from_utf8_lossy(&mf.host.log);
        let why = log.lines().find_map(|l| l.strip_prefix("! ")).unwrap_or("it drew nothing");
        return Some(Err(why.trim_end_matches('.').into()));
    }
    Some(Ok(Made { letters: mf.host.drawn, metrics: mf.host.metrics }))
}

impl Mf {
    pub(crate) fn leave(&mut self) -> ! {
        std::panic::resume_unwind(Box::new(Left))
    }

    pub(crate) fn a_open_in(&mut self, stream: Stream) -> bool {
        let name = String::from_utf8_lossy(&self.name_of_file).trim_end_matches([' ', '\0']).to_string();
        let name = name.strip_prefix("MFinputs:").unwrap_or(&name);
        let bytes = match self.host.first.take() {
            Some(first) => Some(Arc::from(first)),
            None => self.host.world.read(name, Kind::Font).map(|f| f.bytes),
        };
        bytes.map(|b| self.host.readers.insert(stream, (b, 0))).is_some()
    }
    pub(crate) fn a_open_out(&mut self, _: Stream) -> bool {
        true
    }
    pub(crate) fn b_open_out(&mut self, _: Stream) -> bool {
        true
    }
    pub(crate) fn a_close(&mut self, stream: Stream) {
        self.host.readers.remove(&stream);
    }
    pub(crate) fn b_close(&mut self, _: Stream) {}
    pub(crate) fn w_close(&mut self, _: Stream) {}
    pub(crate) fn open_base_file(&mut self) -> bool {
        false
    }
    pub(crate) fn load_base_file(&mut self) -> bool {
        false
    }
    pub(crate) fn store_base_file(&mut self) {}

    pub(crate) fn input_ln(&mut self, stream: Stream, _bypass_eoln: bool) -> bool {
        self.last = self.first;
        let line = if stream == Stream::TermIn {
            let Some(line) = self.host.typed.take() else { return false };
            line
        } else {
            let Some((bytes, at)) = self.host.readers.get_mut(&stream).filter(|r| r.1 < r.0.len()) else {
                return false;
            };
            let rest = &bytes[*at..];
            let end = rest.iter().position(|&b| b == b'\n').unwrap_or(rest.len());
            *at += end + 1;
            rest[..end].trim_ascii_end().to_vec()
        };
        let (first, end) = (self.first as usize, (self.first as usize + line.len()).min(BUF_SIZE as usize - 1));
        for (to, &from) in self.buffer[first..end].iter_mut().zip(&line) {
            // Tabs and new pages are spaces, as they have been everywhere for decades.
            *to = self.xord[usize::from(if matches!(from, b'\t' | 0x0C) { b' ' } else { from })];
        }
        self.last = end as i32;
        self.max_buf_stack = self.max_buf_stack.max(self.last);
        true
    }

    pub(crate) fn write_byte(&mut self, stream: Stream, byte: u8) {
        match stream {
            Stream::LogFile => self.host.log.push(byte),
            Stream::TfmFile => self.host.metrics.push(byte),
            _ => {}
        }
    }
    pub(crate) fn write_text(&mut self, stream: Stream, text: &str) {
        text.bytes().for_each(|b| self.write_byte(stream, b));
    }
    pub(crate) fn write_int(&mut self, stream: Stream, value: i32) {
        self.write_text(stream, &value.to_string());
    }
    pub(crate) fn flush_terminal(&mut self) {}
    pub(crate) fn write_gf(&mut self, a: i32, b: i32) {
        self.host.drawn.extend(&self.gf_buf[a as usize..=b as usize]);
    }

    pub(crate) fn load_strings(&mut self) {
        for text in POOL {
            for byte in text.bytes() {
                self.str_pool[self.pool_ptr as usize] = byte;
                self.pool_ptr += 1;
            }
            let made = self.make_string();
            self.str_ref[made as usize] = 127; // never to be forgotten
        }
    }
}

/// A letter as dots: rows from the top, eight dots to a byte.
#[derive(Clone, Debug, PartialEq)]
pub struct Dots {
    /// Where its lower left dot is, from the letter's origin.
    pub left: i32,
    pub bottom: i32,
    pub wide: i32,
    pub high: i32,
    pub bits: Vec<u8>,
}

/// Read what Metafont drew: each letter, and how many dots there are to the font's size.
pub fn read(drawn: &[u8]) -> Option<(BTreeMap<u8, Dots>, f64)> {
    let mut at = 0;
    let mut letters = BTreeMap::new();
    let number = |at: &mut usize, n: usize| -> Option<i32> {
        let bytes = drawn.get(*at..*at + n)?;
        *at += n;
        Some(bytes.iter().fold(0i64, |a, &b| a << 8 | i64::from(b)) as i32)
    };
    let mut letter: Option<(u8, Dots)> = None;
    let (mut row, mut column, mut black, mut stride) = (0i32, 0i32, false, 0usize);
    loop {
        let op = number(&mut at, 1)?;
        let mut paint = None;
        match op {
            0..=63 => paint = Some(op),
            64..=66 => paint = Some(number(&mut at, op as usize - 63)?),
            67 | 68 => {
                let start = if op == 67 {
                    let code = number(&mut at, 4)?;
                    at += 4;
                    let mut edge = [0; 4];
                    for e in &mut edge {
                        *e = number(&mut at, 4)?;
                    }
                    (code, edge)
                } else {
                    let code = number(&mut at, 1)?;
                    let (dm, right) = (number(&mut at, 1)?, number(&mut at, 1)?);
                    let (dn, top) = (number(&mut at, 1)?, number(&mut at, 1)?);
                    (code, [right - dm, right, top - dn, top])
                };
                let (code, [left, right, bottom, top]) = start;
                let (wide, high) = ((right - left + 1).max(0), (top - bottom + 1).max(0));
                stride = (wide as usize).div_ceil(8);
                let bits = vec![0; stride * high as usize];
                letter = Some((code as u8, Dots { left, bottom, wide, high, bits }));
                (row, column, black) = (0, 0, false);
            }
            69 => letters.extend(letter.take()),
            70 => (row, column, black) = (row + 1, 0, false),
            71..=73 => (row, column, black) = (row + 1 + number(&mut at, op as usize - 70)?, 0, false),
            74..=238 => (row, column, black) = (row + 1, op - 74, true),
            239..=242 => {
                let n = number(&mut at, op as usize - 238)?;
                at += n as usize;
            }
            243 => at += 4,
            244 => {}
            247 => {
                at += 1;
                at += 1 + usize::from(*drawn.get(at)?);
            }
            248 => {
                at += 4;
                let size = f64::from(number(&mut at, 4)?) / f64::from(1 << 20);
                at += 4;
                return Some((letters, size * f64::from(number(&mut at, 4)?) / 65536.0));
            }
            _ => return None,
        }
        if let Some(n) = paint {
            if let Some((_, dots)) = letter.as_mut().filter(|_| black) {
                for x in column..(column + n).min(dots.wide) {
                    if let Some(byte) = dots.bits.get_mut(row as usize * stride + x as usize / 8) {
                        *byte |= 0x80 >> (x % 8);
                    }
                }
            }
            column += n;
            black = !black;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Nowhere;
    impl World for Nowhere {
        fn read(&self, _: &str, _: Kind) -> Option<crate::File> {
            None
        }
        fn write(&self, _: &str, _: &[u8]) -> bool {
            true
        }
        fn ask(&self) -> Option<Vec<u8>> {
            None
        }
        fn say(&self, _: &[u8]) {}
    }

    /// Fractions are rounded to the nearest, as Knuth's comments promise.
    #[test]
    fn fractions_are_exact() {
        let desk = Desk {
            world: Arc::new(Nowhere),
            first: None,
            typed: None,
            readers: HashMap::new(),
            drawn: vec![],
            metrics: vec![],
            log: vec![],
        };
        let mut mf = Mf::new(desk);
        let round = |p: i128, q: i128| {
            let half = (2 * p.abs() + q.abs()) / (2 * q.abs());
            if (p < 0) != (q < 0) {
                -half
            } else {
                half
            }
        };
        let (mut x, one) = (1u64, 1i128 << 28);
        let mut next = |bits: u32| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) as i32 >> (31 - bits)) * if x >> 32 & 1 == 0 { 1 } else { -1 }
        };
        for _ in 0..200_000 {
            let (p, q) = (next(27), next(28));
            if p != 0 && q != 0 && i128::from(p).abs() < 7 * i128::from(q).abs() {
                assert_eq!(i128::from(mf.make_fraction(p, q)), round(i128::from(p) * one, q.into()), "{p} / {q}");
            }
            assert_eq!(i128::from(mf.take_fraction(p, q)), round(i128::from(p) * i128::from(q), one), "{p} * {q}");
        }
    }
}
