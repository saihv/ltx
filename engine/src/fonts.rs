//! Fonts on their way into a PDF: which file has the shapes, under what names, and
//! only the shapes that are used.

use crate::host::Host;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// A font as pages use it: a TeX font at its size, or one inside a virtual font.
#[derive(Clone)]
pub struct Face {
    pub name: String,
    /// In scaled points.
    pub size: i32,
    /// Widths in scaled points, by character.
    pub widths: Vec<i32>,
    /// Thousandths by which its letters are wider than drawn.
    pub by: i32,
    /// How far right of where it belongs each letter is, if they are spaced out.
    pub shift: i32,
    pub shapes: Shapes,
}

#[derive(Clone)]
pub enum Shapes {
    /// Drawn by the program of this number.
    Real(usize),
    /// Each character is a piece of DVI, with fonts of its own: (number, face).
    Virtual {
        packets: HashMap<u8, Vec<u8>>,
        faces: Vec<(i32, usize)>,
    },
    Missing,
}

/// A font file, shared by all sizes.
#[derive(Clone)]
pub struct Program {
    pub tfm: String,
    entry: Entry,
    file: Arc<[u8]>,
    /// The glyph for each character, if not the font's own choice.
    encoding: Option<Arc<Vec<String>>>,
    stature: Stature,
    /// Thousandths of the size, as they are written in the PDF.
    pub widths: Vec<f64>,
}

/// A line of a map file.
#[derive(Clone, Default)]
struct Entry {
    name: String,
    file: String,
    encoding: String,
    slant: f64,
    extend: f64,
}

#[derive(Clone, Default)]
pub struct Fonts {
    pub faces: Vec<Face>,
    pub programs: Vec<Program>,
    by_name: HashMap<(String, i32, i32, i32), usize>,
    real: HashMap<String, Option<usize>>,
    maps: Vec<Arc<[u8]>>,
    lines: HashMap<String, Entry>,
    encodings: HashMap<String, Option<Arc<Vec<String>>>>,
    /// Fonts that cannot be drawn, and why.
    pub missing: BTreeMap<String, String>,
}

impl Fonts {
    /// `maps` is what the document said with `\pdfmapfile` (true) and `\pdfmapline`.
    pub fn new(host: &Host, maps: &[(bool, Vec<u8>)]) -> Self {
        let mut fonts = Fonts::default();
        let mut files: Vec<String> = Vec::new();
        let mut standard = true;
        for (is_file, text) in maps {
            let text = String::from_utf8_lossy(text);
            let text = text.trim();
            let (mark, rest) = match text.as_bytes().first() {
                Some(b'+' | b'=' | b'-') => (text.as_bytes()[0], text[1..].trim()),
                _ => (b' ', text),
            };
            if *is_file {
                if mark == b' ' {
                    files.clear();
                    standard = false;
                }
                if mark != b'-' && !rest.is_empty() {
                    files.push(if rest.contains('.') { rest.into() } else { format!("{rest}.map") });
                }
            } else if let Some((tfm, entry)) = Entry::parse(rest) {
                if mark == b'-' {
                    fonts.lines.remove(&tfm);
                } else {
                    fonts.lines.insert(tfm, entry);
                }
            }
        }
        if standard {
            files.push("pdftex.map".into());
        }
        fonts.maps = files.iter().filter_map(|f| host.font_file(f)).collect();
        fonts
    }

    fn entry(&self, host: &Host, tfm: &str) -> Option<Entry> {
        if let Some(entry) = self.lines.get(tfm) {
            return Some(entry.clone());
        }
        let in_maps = self.maps.iter().find_map(|map| {
            // The map has tens of thousands of lines and we want a few: look, don't parse.
            let mut from = 0;
            while let Some(i) = find(&map[from..], tfm.as_bytes()) {
                let start = from + i;
                let end = start + tfm.len();
                let whole =
                    (start == 0 || map[start - 1] == b'\n') && map.get(end).is_some_and(|b| b.is_ascii_whitespace());
                if whole {
                    let line = map[start..].split(|&b| b == b'\n').next()?;
                    return Entry::parse(&String::from_utf8_lossy(line)).map(|x| x.1);
                }
                from = end;
            }
            None
        });
        in_maps.or_else(|| Entry::parse(&host.map_line(tfm)?).map(|x| x.1))
    }

    fn encoding(&mut self, host: &Host, name: &str) -> Option<Arc<Vec<String>>> {
        if !self.encodings.contains_key(name) {
            let names = host.font_file(name).map(|file| {
                let text: String = String::from_utf8_lossy(&file)
                    .lines()
                    .map(|l| l.split('%').next().unwrap().to_string() + " ")
                    .collect();
                let list = text.split_once('[').map_or("", |x| x.1).split(']').next().unwrap_or("");
                Arc::new(list.split('/').skip(1).map(|n| n.trim().to_string()).collect::<Vec<_>>())
            });
            self.encodings.insert(name.into(), names);
        }
        self.encodings[name].clone()
    }

    /// The face for a font of TeX's.
    pub fn face(&mut self, host: &Host, name: &str, size: i32, widths: Vec<i32>, by: i32, shift: i32) -> usize {
        let key = (name.to_string(), size, by, shift);
        if let Some(&i) = self.by_name.get(&key) {
            return i;
        }
        let i = self.faces.len();
        self.by_name.insert(key, i);
        self.faces.push(Face { name: name.into(), size, widths, by, shift, shapes: Shapes::Missing });
        self.faces[i].shapes = if let Some(program) = self.program(host, name) {
            Shapes::Real(program)
        } else if let Some(vf) = host.font_file(&format!("{name}.vf")) {
            self.read_virtual(host, &vf, size, by).unwrap_or(Shapes::Missing)
        } else if let Some(program) = self.drawn(host, name) {
            Shapes::Real(program)
        } else {
            Shapes::Missing
        };
        i
    }

    /// A font with no outlines, only a program for Metafont.
    fn drawn(&mut self, host: &Host, tfm: &str) -> Option<usize> {
        if let Some(Some(known)) = self.real.get(tfm) {
            return Some(*known);
        }
        let metrics = host.metrics(tfm)?;
        let file = match host.drawing(tfm) {
            Some(Ok(file)) => file.into(),
            Some(Err(why)) => {
                self.missing.insert(tfm.into(), why);
                return None;
            }
            None => {
                self.missing.insert(tfm.into(), "it has no outlines, and no program for Metafont".into());
                return None;
            }
        };
        let widths = widths(&metrics, 10_000_000, 0)?.iter().map(|&w| (f64::from(w) / 100.0).round() / 100.0).collect();
        let entry = Entry { name: tfm.into(), file: format!("{tfm}.gf"), ..Entry::default() };
        let program = Program { tfm: tfm.into(), entry, file, encoding: None, stature: Stature::default(), widths };
        self.programs.push(program);
        self.real.insert(tfm.into(), Some(self.programs.len() - 1));
        Some(self.programs.len() - 1)
    }

    fn program(&mut self, host: &Host, tfm: &str) -> Option<usize> {
        if let Some(&known) = self.real.get(tfm) {
            return known;
        }
        let made = self.entry(host, tfm).filter(|e| !e.file.is_empty()).and_then(|entry| {
            let file = host.font_file(&entry.file)?;
            let encoding = if entry.encoding.is_empty() { None } else { self.encoding(host, &entry.encoding) };
            let metrics = host.metrics(tfm)?;
            // At this size a thousandth of the size is ten thousand.
            let wide = widths(&metrics, 10_000_000, 0)?;
            let widths = wide.iter().map(|&w| (f64::from(w) / 100.0).round() / 100.0).collect();
            let stature = Stature::read(&metrics).unwrap_or_default();
            Some(Program { tfm: tfm.into(), entry, file, encoding, stature, widths })
        });
        let number = made.map(|program| {
            self.programs.push(program);
            self.programs.len() - 1
        });
        self.real.insert(tfm.into(), number);
        number
    }

    fn read_virtual(&mut self, host: &Host, vf: &[u8], size: i32, by: i32) -> Option<Shapes> {
        let number =
            |at: usize, n: usize| vf.get(at..at + n).map(|b| b.iter().fold(0i64, |a, &b| a << 8 | i64::from(b)) as i32);
        if vf.first() != Some(&247) {
            return None;
        }
        let mut at = 3 + usize::from(*vf.get(2)?) + 8;
        let (mut packets, mut faces) = (HashMap::new(), Vec::new());
        loop {
            let op = *vf.get(at)?;
            at += 1;
            match op {
                0..=242 => {
                    let (length, char) = if op == 242 {
                        let r = (number(at, 4)? as usize, number(at + 4, 4)?);
                        at += 12;
                        r
                    } else {
                        let r = (usize::from(op), number(at, 1)?);
                        at += 4;
                        r
                    };
                    packets.insert(char as u8, vf.get(at..at + length)?.to_vec());
                    at += length;
                }
                243..=246 => {
                    let n = usize::from(op - 242);
                    let id = number(at, n)?;
                    let part = number(at + n + 4, 4)?;
                    let name_at = at + n + 14;
                    let length = usize::from(*vf.get(at + n + 12)?) + usize::from(*vf.get(at + n + 13)?);
                    let name = String::from_utf8_lossy(vf.get(name_at..name_at + length)?).into_owned();
                    at = name_at + length;
                    let scaled = fix(part, size);
                    let widths = host.metrics(&name).and_then(|tfm| widths(&tfm, scaled, by)).unwrap_or(vec![0; 256]);
                    faces.push((id, self.face(host, &name, scaled, widths, by, 0)));
                }
                _ => break,
            }
        }
        Some(Shapes::Virtual { packets, faces })
    }
}

/// The product of a TFM number and a size, just as TeX makes it (§572).
pub fn fix(x: i32, size: i32) -> i32 {
    let (mut z, mut alpha) = (size, 16);
    while z >= 0o40000000 {
        z /= 2;
        alpha += alpha;
    }
    let beta = 256 / alpha;
    let alpha = alpha * z;
    let [a, b, c, d] = x.to_be_bytes().map(i32::from);
    let sw = (((d * z) / 256 + c * z) / 256 + b * z) / beta;
    if a == 255 {
        sw - alpha
    } else {
        sw
    }
}

/// How tall some letters are, and the x-height, in thousandths of the size.
#[derive(Clone, Default)]
struct Stature {
    ascent: i32,
    capital: i32,
    descent: i32,
    x: i32,
}

impl Stature {
    fn read(tfm: &[u8]) -> Option<Self> {
        let half = |i: usize| tfm.get(2 * i..2 * i + 2).map(|b| usize::from(b[0]) << 8 | usize::from(b[1]));
        let word = |at: usize| Some(i32::from_be_bytes(tfm.get(4 * at..4 * at + 4)?.try_into().ok()?));
        let thousandths = |x: i32| (f64::from(x) / 1048.576).round() as i32;
        let (lh, bc, ec, wide, high) = (half(1)?, half(2)?, half(3)?, half(4)?, half(5)?);
        let (deep, italic, ligatures, kerns, pieces) = (half(6)?, half(7)?, half(8)?, half(9)?, half(10)?);
        let info = 6 + lh;
        let heights = info + ec + 1 - bc + wide;
        let size = |c: u8| -> Option<(i32, i32)> {
            let place = usize::from(c).checked_sub(bc).filter(|_| usize::from(c) <= ec)?;
            let both = usize::from(*tfm.get(4 * (info + place) + 1)?);
            Some((thousandths(word(heights + both / 16)?), -thousandths(word(heights + high + both % 16)?)))
        };
        let x = word(heights + high + deep + italic + ligatures + kerns + pieces + 4).map_or(0, thousandths);
        let of = |c| size(c).unwrap_or_default();
        Some(Stature { ascent: of(b'h').0, capital: of(b'H').0, descent: of(b'y').1, x })
    }
}

fn widths(tfm: &[u8], size: i32, by: i32) -> Option<Vec<i32>> {
    let half = |i: usize| tfm.get(2 * i..2 * i + 2).map(|b| usize::from(b[0]) << 8 | usize::from(b[1]));
    let (lh, bc, ec) = (half(1)?, half(2)?, half(3)?);
    let info = 24 + 4 * lh;
    let table = info + 4 * (ec + 1 - bc);
    let mut widths = vec![0; 256];
    for c in bc..=ec {
        let at = table + 4 * usize::from(*tfm.get(info + 4 * (c - bc))?);
        let wide = fix(i32::from_be_bytes(tfm.get(at..at + 4)?.try_into().ok()?), size);
        *widths.get_mut(c)? = crate::host::scale(wide, 1000 + by, 1000);
    }
    Some(widths)
}

impl Entry {
    fn parse(line: &str) -> Option<(String, Entry)> {
        let mut entry = Entry { extend: 1.0, ..Entry::default() };
        // What is in quotes is a little PostScript: numbers, then what to do with them.
        let mut plain = String::new();
        for (i, part) in line.split('"').enumerate() {
            if i % 2 == 0 {
                plain += part;
                plain.push(' ');
                continue;
            }
            let words: Vec<&str> = part.split_whitespace().collect();
            for pair in words.windows(2) {
                match (pair[0].parse(), pair[1]) {
                    (Ok(n), "SlantFont") => entry.slant = n,
                    (Ok(n), "ExtendFont") => entry.extend = n,
                    _ => {}
                }
            }
        }
        let spaced = plain.replace("<<", "<").replace("<[", "<").replace('<', " <");
        let mut words = spaced.split_whitespace().peekable();
        let tfm = words.next().filter(|w| !w.starts_with(['%', '*', '#', ';']))?.to_string();
        while let Some(word) = words.next() {
            if let Some(file) = word.strip_prefix('<') {
                let file = if file.is_empty() { words.next()? } else { file };
                if file.ends_with(".enc") {
                    entry.encoding = file.into();
                } else {
                    entry.file = file.into();
                }
            } else if entry.name.is_empty() && !word.bytes().all(|b| b.is_ascii_digit()) {
                entry.name = word.into();
            }
        }
        Some((tfm, entry))
    }
}

/// What a PDF needs to know of an embedded font.
pub struct Embedded {
    pub name: String,
    pub descriptor: String,
    /// `/FontFile`, or `/FontFile2` for TrueType.
    pub key: &'static str,
    pub subtype: &'static str,
    /// The file, and the lengths of its parts as `/Length1` and so on.
    pub file: Vec<u8>,
    pub lengths: Vec<usize>,
    /// The glyph names of the characters used, by character.
    pub glyphs: Vec<(u8, String)>,
    pub differences: bool,
    /// For a font of dots, how to paint each character, and there is no file.
    pub letters: Vec<Vec<u8>>,
}

impl Program {
    /// What pages call it. It does not depend on which fonts came first, so that a document
    /// comes out the same however it was made.
    pub fn label(&self) -> String {
        self.tfm.chars().map(|c| if c.is_ascii_alphanumeric() || "-_.+".contains(c) { c } else { '_' }).collect()
    }

    pub fn embed(&self, used: &[bool; 256]) -> Result<Embedded, String> {
        let chars = (0..=255u8).filter(|&c| used[usize::from(c)]);
        if self.entry.file.ends_with(".gf") {
            return self.embed_dots(chars).ok_or_else(|| format!("{} is damaged", self.entry.file));
        }
        if !self.entry.file.ends_with(".pfb") && !self.entry.file.ends_with(".pfa") {
            return self.embed_whole(chars.collect());
        }
        let font = Type1::read(&self.file).ok_or_else(|| format!("{} is damaged", self.entry.file))?;
        let own = font.encoding();
        let names = self.encoding.as_deref().unwrap_or(&own);
        let glyphs: Vec<(u8, String)> = chars
            .filter_map(|c| names.get(usize::from(c)).map(|n| (c, n.clone())))
            .filter(|g| g.1 != ".notdef")
            .collect();
        let wanted: BTreeSet<&str> = glyphs.iter().map(|g| g.1.as_str()).collect();
        let tag = tag(&self.tfm, &wanted);
        let name = format!("{tag}+{}", font.word("/FontName").unwrap_or(&self.entry.name).trim_start_matches('/'));
        let (file, lengths) = font.subset(&name, &wanted, &glyphs, self.entry.slant, self.entry.extend);

        let number = |key: &str| font.word(key).and_then(|w| w.trim_matches(['[', ']', '{', '}']).parse::<f64>().ok());
        let bounds = font.list("/FontBBox");
        let bounds = if bounds.len() == 4 { bounds } else { vec![0.0, -250.0, 1000.0, 750.0] };
        let stem = font.private_list("/StdVW").first().copied().unwrap_or(80.0);
        let descriptor = format!(
            "/Flags 4 /FontBBox [{} {} {} {}] /ItalicAngle {} /Ascent {} /Descent {} /CapHeight {} /XHeight {} /StemV {}",
            bounds[0],
            bounds[1],
            bounds[2],
            bounds[3],
            number("/ItalicAngle").unwrap_or(0.0),
            self.stature.ascent,
            self.stature.descent,
            self.stature.capital,
            self.stature.x,
            stem
        );
        Ok(Embedded {
            name,
            descriptor,
            key: "/FontFile",
            subtype: "/Type1",
            file,
            lengths,
            glyphs,
            differences: self.encoding.is_some(),
            letters: vec![],
        })
    }

    /// Letters as Metafont drew them. Each is a small picture.
    fn embed_dots(&self, chars: impl Iterator<Item = u8>) -> Option<Embedded> {
        let (drawn, dots) = crate::metafont::read(&self.file)?;
        let unit = 1000.0 / dots;
        let short = |x: f64| (x * 100.0).round() / 100.0;
        let mut bounds = [0.0f64; 4];
        let (mut glyphs, mut letters) = (vec![], vec![]);
        for c in chars {
            let Some(letter) = drawn.get(&c) else { continue };
            let [x, y, w, h] =
                [letter.left, letter.bottom, letter.wide, letter.high].map(|n| short(f64::from(n) * unit));
            let wide = self.widths[usize::from(c)];
            bounds = [bounds[0].min(x), bounds[1].min(y), bounds[2].max(x + w), bounds[3].max(y + h)];
            let mut out = format!("{wide} 0 {x} {y} {} {} d1\n", short(x + w), short(y + h)).into_bytes();
            if !letter.bits.is_empty() {
                out.extend(format!("{w} 0 0 {h} {x} {y} cm\n").bytes());
                out.extend(format!("BI /IM true /D [1 0] /BPC 1 /W {} /H {}\nID ", letter.wide, letter.high).bytes());
                out.extend(&letter.bits);
                out.extend(b"\nEI\n");
            }
            let name = standard(c);
            glyphs.push((c, if c.is_ascii_alphanumeric() { name.to_string() } else { format!("a{c}") }));
            letters.push(out);
        }
        Some(Embedded {
            name: self.tfm.clone(),
            descriptor: bounds.map(|b| format!("{} ", short(b))).concat(),
            key: "",
            subtype: "/Type3",
            file: vec![],
            lengths: vec![],
            glyphs,
            differences: true,
            letters,
        })
    }

    /// TrueType: rare in TeX, so it goes in as it is.
    fn embed_whole(&self, chars: Vec<u8>) -> Result<Embedded, String> {
        if !self.entry.file.ends_with(".ttf") {
            return Err(format!("{} is a kind of font that cannot be embedded yet", self.entry.file));
        }
        let names = self.encoding.clone().unwrap_or_default();
        let glyphs =
            chars.iter().map(|&c| (c, names.get(usize::from(c)).cloned().unwrap_or(".notdef".into()))).collect();
        Ok(Embedded {
            name: self.entry.name.clone(),
            descriptor: "/Flags 32 /FontBBox [-200 -250 1200 950] /ItalicAngle 0 /Ascent 950 /Descent -250 /CapHeight 700 /StemV 80".into(),
            key: "/FontFile2",
            subtype: "/TrueType",
            file: self.file.to_vec(),
            lengths: vec![self.file.len()],
            glyphs,
            differences: self.encoding.is_some(),
            letters: vec![],
        })
    }
}

/// Six letters that mark a subset.
fn tag(tfm: &str, glyphs: &BTreeSet<&str>) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for b in tfm.bytes().chain(glyphs.iter().flat_map(|g| g.bytes().chain([0]))) {
        hash = (hash ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
    }
    (0..6).map(|i| char::from(b'A' + (hash >> (8 * i) & 0xFF) as u8 % 26)).collect()
}

pub fn find(text: &[u8], what: &[u8]) -> Option<usize> {
    let first = *what.first()?;
    let mut from = 0;
    while let Some(i) = text[from..].iter().position(|&b| b == first) {
        if text[from + i..].starts_with(what) {
            return Some(from + i);
        }
        from += i + 1;
    }
    None
}

// --- Type 1

/// A Type 1 font taken apart. Charstrings stay encrypted, as they are only moved.
struct Type1 {
    clear: Vec<u8>,
    private: Vec<u8>,
    hidden: usize,
    subrs: Vec<Option<(usize, usize)>>,
    subrs_at: (usize, usize),
    glyphs: HashMap<String, (usize, usize)>,
    glyphs_at: (usize, usize),
    /// What this font calls reading a string, and ending a subroutine and a glyph.
    calls: [String; 3],
}

fn decrypt(bytes: &[u8], mut r: u16, skip: usize) -> Vec<u8> {
    let plain = bytes.iter().map(|&c| {
        let p = c ^ (r >> 8) as u8;
        r = (u16::from(c).wrapping_add(r)).wrapping_mul(52845).wrapping_add(22719);
        p
    });
    plain.skip(skip).collect()
}

fn encrypt(bytes: &[u8], mut r: u16) -> Vec<u8> {
    let secret = [0u8; 4].iter().chain(bytes).map(|&p| {
        let c = p ^ (r >> 8) as u8;
        r = (u16::from(c).wrapping_add(r)).wrapping_mul(52845).wrapping_add(22719);
        c
    });
    secret.collect()
}

/// PostScript words, one at a time.
struct Words<'a> {
    text: &'a [u8],
    at: usize,
    /// The word that read the last binary string.
    read: &'a str,
}

impl<'a> Words<'a> {
    fn new(text: &'a [u8], at: usize) -> Self {
        Words { text, at, read: "" }
    }

    /// A word, or two if the first is `noaccess`.
    fn ending(&mut self) -> Option<String> {
        let word = self.next()?;
        Some(if word == "noaccess" { format!("noaccess {}", self.next()?) } else { word.into() })
    }

    fn next(&mut self) -> Option<&'a str> {
        while self.text.get(self.at)?.is_ascii_whitespace() {
            self.at += 1;
        }
        let start = self.at;
        self.at += 1;
        while self.text.get(self.at).is_some_and(|b| !b.is_ascii_whitespace() && !b"/[]{}()".contains(b)) {
            self.at += 1;
        }
        std::str::from_utf8(&self.text[start..self.at]).ok()
    }

    /// `length RD bytes`, giving where the bytes are.
    fn binary(&mut self) -> Option<(usize, usize)> {
        let length: usize = self.next()?.parse().ok()?;
        self.read = self.next()?;
        let start = self.at + 1;
        self.at = start + length;
        (self.at <= self.text.len()).then_some((start, self.at))
    }
}

impl Type1 {
    fn read(file: &[u8]) -> Option<Type1> {
        let (mut clear, mut secret) = (Vec::new(), Vec::new());
        if file.first() == Some(&0x80) {
            let mut at = 0;
            while file.get(at) == Some(&0x80) && matches!(file.get(at + 1), Some(1 | 2)) {
                let length = u32::from_le_bytes(file.get(at + 2..at + 6)?.try_into().ok()?) as usize;
                let part = file.get(at + 6..at + 6 + length)?;
                if file[at + 1] == 2 {
                    secret.extend(part);
                } else if secret.is_empty() {
                    clear.extend(part);
                }
                at += 6 + length;
            }
        } else {
            let at = find(file, b"eexec")? + 6;
            clear.extend(&file[..at]);
            let hex = file[at..].iter().take(8).all(|b| b.is_ascii_hexdigit() || b.is_ascii_whitespace());
            if hex {
                let digits: Vec<u8> =
                    file[at..].iter().filter_map(|&b| (b as char).to_digit(16)).map(|d| d as u8).collect();
                secret = digits.as_chunks::<2>().0.iter().map(|d| d[0] << 4 | d[1]).collect();
            } else {
                secret = file[at..].to_vec();
            }
        }
        let private = decrypt(&secret, 55665, 4);
        let hidden =
            find(&private, b"/lenIV").and_then(|i| Words::new(&private, i + 6).next()?.parse().ok()).unwrap_or(4);

        let glyphs_start = find(&private, b"/CharStrings")?;
        let mut calls = ["RD", "noaccess put", "ND"].map(String::from);
        let mut subrs = Vec::new();
        let mut subrs_at = (glyphs_start, glyphs_start);
        if let Some(start) = find(&private[..glyphs_start], b"/Subrs") {
            let mut words = Words::new(&private, start + 6);
            let count: usize = words.next()?.parse().ok()?;
            subrs = vec![None; count];
            let mut end = words.at;
            while let Some(word) = words.next() {
                match word {
                    "array" => {}
                    "dup" => {
                        let i: usize = words.next()?.parse().ok()?;
                        *subrs.get_mut(i)? = Some(words.binary()?);
                        calls[1] = words.ending()?;
                    }
                    _ => break, // ND, |- or def
                }
                end = words.at;
            }
            if words.at > end {
                end = words.at;
            }
            subrs_at = (start, end);
        }
        let mut words = Words::new(&private, glyphs_start + 12);
        let mut glyphs = HashMap::new();
        while let Some(word) = words.next() {
            if word == "end" {
                break;
            }
            if let Some(name) = word.strip_prefix('/') {
                glyphs.insert(name.to_string(), words.binary()?);
                calls[0] = words.read.into();
                calls[2] = words.ending()?;
            }
        }
        let glyphs_at = (glyphs_start, words.at);
        Some(Type1 { clear, private, hidden, subrs, subrs_at, glyphs, glyphs_at, calls })
    }

    fn word(&self, key: &str) -> Option<&str> {
        let at = find(&self.clear, key.as_bytes())? + key.len();
        Words::new(&self.clear, at).next()
    }

    fn numbers(text: &[u8], key: &str) -> Vec<f64> {
        let Some(at) = find(text, key.as_bytes()) else { return Vec::new() };
        let rest = &text[at + key.len()..];
        let Some(open) = rest.iter().take(20).position(|b| b"[{".contains(b)) else { return Vec::new() };
        let inside = rest[open + 1..].split(|b| b"]}".contains(b)).next().unwrap_or(b"");
        String::from_utf8_lossy(inside).split_whitespace().filter_map(|w| w.parse().ok()).collect()
    }
    fn list(&self, key: &str) -> Vec<f64> {
        Type1::numbers(&self.clear, key)
    }
    fn private_list(&self, key: &str) -> Vec<f64> {
        Type1::numbers(&self.private, key)
    }

    fn encoding(&self) -> Vec<String> {
        let mut names = vec![".notdef".to_string(); 256];
        let Some(at) = find(&self.clear, b"/Encoding") else { return names };
        let mut words = Words::new(&self.clear, at + 9);
        if words.next() == Some("StandardEncoding") {
            return (0..=255).map(|c| standard(c).to_string()).collect();
        }
        while let Some(word) = words.next() {
            match word {
                "dup" => {
                    let code = words.next().and_then(|w| {
                        w.strip_prefix("8#").map_or(w.parse().ok(), |o| usize::from_str_radix(o, 8).ok())
                    });
                    if let (Some(code), Some(name)) = (code, words.next()) {
                        if let (Some(slot), Some(name)) = (names.get_mut(code), name.strip_prefix('/')) {
                            *slot = name.into();
                        }
                    }
                }
                "readonly" | "def" => break,
                _ => {}
            }
        }
        names
    }

    /// Which subroutines a charstring calls, and which glyphs it is made of.
    fn follow(
        &self,
        (from, to): (usize, usize),
        subrs: &mut BTreeSet<usize>,
        parts: &mut Vec<String>,
        stack: &mut Vec<f64>,
    ) {
        let code = decrypt(&self.private[from..to], 4330, self.hidden);
        let (mut at, mut passed) = (0, Vec::new());
        while let Some(&op) = code.get(at) {
            at += 1;
            let next = |i: usize| f64::from(code.get(at + i).copied().unwrap_or(0));
            match op {
                32..=246 => stack.push(f64::from(op) - 139.0),
                247..=250 => {
                    stack.push((f64::from(op) - 247.0) * 256.0 + next(0) + 108.0);
                    at += 1;
                }
                251..=254 => {
                    stack.push(-(f64::from(op) - 251.0) * 256.0 - next(0) - 108.0);
                    at += 1;
                }
                255 => {
                    stack
                        .push(f64::from(code.get(at..at + 4).map_or(0, |b| i32::from_be_bytes(b.try_into().unwrap()))));
                    at += 4;
                }
                10 => {
                    let i = stack.pop().unwrap_or(-1.0) as usize;
                    if let Some(&Some(place)) = self.subrs.get(i) {
                        // Seen or not, it may leave numbers behind, but none that matter.
                        if subrs.insert(i) {
                            self.follow(place, subrs, parts, stack);
                        }
                    }
                }
                11 => return,
                12 => {
                    let op = code.get(at).copied().unwrap_or(0);
                    at += 1;
                    match op {
                        6 => {
                            for c in stack.iter().rev().take(2) {
                                parts.push(standard(*c as u8).into());
                            }
                            stack.clear();
                        }
                        12 => {
                            let (b, a) = (stack.pop().unwrap_or(1.0), stack.pop().unwrap_or(0.0));
                            stack.push(a / b);
                        }
                        16 => {
                            stack.pop();
                            let n = stack.pop().unwrap_or(0.0) as usize;
                            passed = stack.split_off(stack.len().saturating_sub(n));
                        }
                        17 => stack.push(passed.pop().unwrap_or(3.0)),
                        _ => stack.clear(),
                    }
                }
                _ => stack.clear(),
            }
        }
    }

    fn subset(
        &self,
        name: &str,
        wanted: &BTreeSet<&str>,
        encoding: &[(u8, String)],
        slant: f64,
        extend: f64,
    ) -> (Vec<u8>, Vec<usize>) {
        let mut subrs: BTreeSet<usize> = (0..4.min(self.subrs.len())).collect();
        let mut keep: BTreeSet<String> = wanted.iter().map(|w| w.to_string()).chain([".notdef".into()]).collect();
        let mut queue: Vec<String> = keep.iter().cloned().collect();
        while let Some(glyph) = queue.pop() {
            let Some(&place) = self.glyphs.get(&glyph) else { continue };
            let mut parts = Vec::new();
            self.follow(place, &mut subrs, &mut parts, &mut Vec::new());
            queue.extend(parts.into_iter().filter(|p| keep.insert(p.clone())));
        }

        // The part in the clear, with another name and only the encoding that is needed.
        let mut clear = Vec::new();
        let mut rest = &self.clear[..];
        if let Some(i) = find(rest, b"/FontName") {
            let end = i + rest[i..].iter().position(|&b| b == b'\n' || b == b'\r').unwrap_or(0);
            clear.extend(&rest[..i]);
            clear.extend(format!("/FontName /{name} def").bytes());
            rest = &rest[end..];
        }
        if slant != 0.0 || extend != 1.0 {
            if let Some(i) = find(rest, b"/FontMatrix") {
                let end = i + rest[i..].iter().position(|b| b"]}".contains(b)).unwrap_or(0) + 1;
                clear.extend(&rest[..i]);
                clear.extend(format!("/FontMatrix [{} 0 {} 0.001 0 0]", 0.001 * extend, 0.001 * slant).bytes());
                rest = &rest[end..];
            }
        }
        if let Some(i) = find(rest, b"/Encoding") {
            let after = &rest[i..];
            let end = if after[9..].trim_ascii_start().starts_with(b"StandardEncoding") {
                find(after, b"def").map_or(0, |e| e + 3)
            } else {
                // It ends with the `def` that follows the last `put`.
                let mut words = Words::new(after, 9);
                while words.next().is_some_and(|w| w != "def") {}
                words.at
            };
            clear.extend(&rest[..i]);
            clear.extend(b"/Encoding 256 array\n0 1 255 {1 index exch /.notdef put} for\n");
            for (c, glyph) in encoding {
                clear.extend(format!("dup {c} /{glyph} put\n").bytes());
            }
            clear.extend(b"readonly def");
            rest = &after[end..];
        }
        clear.extend(rest);

        let [read, put, end] = &self.calls;
        let mut private = self.private[..self.subrs_at.0].to_vec();
        if !self.subrs.is_empty() {
            private.extend(format!("/Subrs {} array\n", self.subrs.len()).bytes());
            let stub = &encrypt_charstring(&[11], self.hidden);
            for (i, place) in self.subrs.iter().enumerate() {
                let bytes = place.filter(|_| subrs.contains(&i)).map_or(&stub[..], |(a, b)| &self.private[a..b]);
                private.extend(format!("dup {i} {} {read} ", bytes.len()).bytes());
                private.extend(bytes);
                private.extend(format!(" {put}\n").bytes());
            }
            // As the font itself would end it: Apple's PDF reader refuses a plain `def`.
            private.extend(end.bytes());
        }
        private.extend(&self.private[self.subrs_at.1..self.glyphs_at.0]);
        let kept: Vec<_> = keep.iter().filter_map(|g| self.glyphs.get(g).map(|p| (g, *p))).collect();
        private.extend(format!("/CharStrings {} dict dup begin\n", kept.len()).bytes());
        for (glyph, (a, b)) in kept {
            private.extend(format!("/{glyph} {} {read} ", b - a).bytes());
            private.extend(&self.private[a..b]);
            private.extend(format!(" {end}\n").bytes());
        }
        private.extend(b"end");
        private.extend(&self.private[self.glyphs_at.1..]);
        let secret = encrypt(&private, 55665);
        let lengths = vec![clear.len(), secret.len(), 0];
        clear.extend(secret);
        (clear, lengths)
    }
}

fn encrypt_charstring(code: &[u8], hidden: usize) -> Vec<u8> {
    let mut r = 4330u16;
    let secret = vec![0; hidden].into_iter().chain(code.iter().copied()).map(|p: u8| {
        let c = p ^ (r >> 8) as u8;
        r = (u16::from(c).wrapping_add(r)).wrapping_mul(52845).wrapping_add(22719);
        c
    });
    secret.collect()
}

/// Adobe's standard encoding, which accented letters in Type 1 refer to.
fn standard(code: u8) -> &'static str {
    const LOW: &str = "space exclam quotedbl numbersign dollar percent ampersand quoteright parenleft parenright asterisk plus comma \
        hyphen period slash zero one two three four five six seven eight nine colon semicolon less equal greater question at \
        A B C D E F G H I J K L M N O P Q R S T U V W X Y Z bracketleft backslash bracketright asciicircum underscore quoteleft \
        a b c d e f g h i j k l m n o p q r s t u v w x y z braceleft bar braceright asciitilde";
    const HIGH: &str = "exclamdown cent sterling fraction yen florin section currency quotesingle quotedblleft guillemotleft \
        guilsinglleft guilsinglright fi fl .notdef endash dagger daggerdbl periodcentered .notdef paragraph bullet quotesinglbase \
        quotedblbase quotedblright guillemotright ellipsis perthousand .notdef questiondown .notdef grave acute circumflex tilde \
        macron breve dotaccent dieresis .notdef ring cedilla .notdef hungarumlaut ogonek caron emdash .notdef .notdef .notdef \
        .notdef .notdef .notdef .notdef .notdef .notdef .notdef .notdef .notdef .notdef .notdef .notdef .notdef AE .notdef \
        ordfeminine .notdef .notdef .notdef .notdef Lslash Oslash OE ordmasculine .notdef .notdef .notdef .notdef .notdef ae \
        .notdef .notdef .notdef dotlessi .notdef .notdef lslash oslash oe germandbls";
    let name = match code {
        32..=126 => LOW.split_whitespace().nth(usize::from(code) - 32),
        161.. => HIGH.split_whitespace().nth(usize::from(code) - 161),
        _ => None,
    };
    name.unwrap_or(".notdef")
}

#[test]
fn standard_names() {
    assert_eq!(
        [standard(65), standard(126), standard(174), standard(193), standard(208), standard(251)],
        ["A", "asciitilde", "fi", "grave", "emdash", "germandbls"]
    );
}
