//! From a page as TeX ships it to a page as PDF draws it.
//!
//! Every page is painted by itself, knowing nothing of the others, so that many can be
//! painted at once.

use crate::fonts::{fix, Face, Fonts, Shapes};
use crate::host::NULL_FLAG;
use crate::image::is_pdf;
use crate::pdf::{Page, Pdf, Where};
use crate::primitives::{Node, DVI_NODE};
use std::collections::{BTreeSet, HashMap};

/// What painting needs to know, the same for every page.
pub struct Paints<'a> {
    pub fonts: &'a Fonts,
    /// The face of each TeX font.
    pub faces: &'a HashMap<i32, usize>,
    /// For the texts of literals.
    pub pdf: &'a Pdf,
    pub link_margin: i32,
    pub dest_margin: i32,
}

/// Something to put into the page's `/Annots`: where it is, and what.
pub enum Note {
    Link { link: i32, first: bool, bounds: [i64; 4] },
    Annot { object: i32, text: i32, bounds: [i64; 4] },
}

#[derive(Default)]
pub struct Painted {
    pub out: Vec<u8>,
    // DVI stores indices, not the actual literal or matrix bytes.
    pub literals: Vec<(i32, Vec<u8>)>,
    pub programs: HashMap<usize, [bool; 256]>,
    /// Forms and images drawn.
    pub objects: BTreeSet<i32>,
    pub notes: Vec<Note>,
    /// Destinations, with where they are: x, y, and the box around them as for `fitr`.
    pub dests: Vec<(i32, [i64; 4])>,
}

/// Thousandths of a PDF point, in which everything is written.
#[inline]
fn milli(sp: i64) -> i64 {
    // 65781.76 sp to the point: x * 1000 / 65781.76, exactly and rounded
    let n = sp * 100_000;
    let d = 6_578_176;
    if n < 0 {
        -((-n + d / 2) / d)
    } else {
        (n + d / 2) / d
    }
}

pub fn number(out: &mut Vec<u8>, milli: i64) {
    if milli < 0 {
        out.push(b'-');
    }
    let (whole, mut part) = (milli.unsigned_abs() / 1000, milli.unsigned_abs() % 1000);
    let mut digits = [0u8; 20];
    let mut i = digits.len();
    let mut w = whole;
    loop {
        i -= 1;
        digits[i] = b'0' + (w % 10) as u8;
        w /= 10;
        if w == 0 {
            break;
        }
    }
    if whole > 0 || part == 0 {
        out.extend(&digits[i..]);
    }
    if part > 0 {
        out.push(b'.');
        let mut unit = 100;
        while part > 0 {
            out.push(b'0' + (part / unit) as u8);
            part %= unit;
            unit /= 10;
        }
    }
}

struct OpenLink {
    link: i32,
    level: usize,
    /// Its size as asked: width, depth, height, any of them `NULL_FLAG` to follow the line.
    size: [i32; 3],
    /// Where this piece of it began, with the line's height and depth; none between lines.
    from: Option<(i64, i64, i32, i32)>,
    first: bool,
}

struct Painter<'a> {
    with: &'a Paints<'a>,
    page: &'a Page,
    done: Painted,
    h: i64,
    v: i64,
    level: usize,
    links: Vec<OpenLink>,
    /// The origin of PDF's coordinates, moved by literals; and where `save` left it.
    origin: (i64, i64),
    saved: Vec<(i64, i64)>,
    in_text: bool,
    in_array: bool,
    in_string: bool,
    font: Option<(usize, i32, i32)>,
    line: (i64, i64),
    /// Where PDF thinks the next letter goes, in points.
    pen: f64,
}

pub fn paint(with: &Paints, page: &Page) -> Painted {
    let mut p = Painter {
        with,
        page,
        done: Painted::default(),
        h: 0,
        v: 0,
        level: 0,
        links: Vec::new(),
        origin: (0, 0),
        saved: Vec::new(),
        in_text: false,
        in_array: false,
        in_string: false,
        font: None,
        line: (0, 0),
        pen: 0.0,
    };
    p.done.out.reserve(page.dvi.len());
    p.run(&page.dvi, None);
    p.end_text();
    p.done
}

impl Painter<'_> {
    fn out(&mut self, text: &str) {
        self.done.out.extend(text.as_bytes());
    }
    fn numbers(&mut self, values: &[i64], operator: &str) {
        for &v in values {
            number(&mut self.done.out, v);
            self.done.out.push(b' ');
        }
        self.out(operator);
        self.done.out.push(b'\n');
    }

    fn x(&self, h: i64) -> i64 {
        milli(i64::from(self.page.origin.0) + h)
    }
    fn y(&self, v: i64) -> i64 {
        milli(i64::from(self.page.size.1) - i64::from(self.page.origin.1) - v)
    }

    /// DVI commands: a page's, or those of a character in a virtual font.
    fn run(&mut self, code: &[u8], inside: Option<&Face>) {
        let mut at = 0;
        let (mut w, mut x, mut y, mut z) = (0i64, 0i64, 0i64, 0i64);
        let mut stack = Vec::new();
        let mut face = match inside.map(|f| &f.shapes) {
            Some(Shapes::Virtual { faces, .. }) => faces.first().map(|f| f.1),
            _ => None,
        };
        let get = |at: &mut usize, n: usize, signed: bool| {
            let mut value = 0i64;
            for i in 0..n {
                let b = code.get(*at + i).copied().unwrap_or(0);
                value = value << 8 | if i == 0 && signed { i64::from(b as i8) } else { i64::from(b) };
            }
            *at += n;
            value
        };
        let sized = |value: i64| inside.map_or(value, |f| i64::from(fix(value as i32, f.size)));
        while let Some(&op) = code.get(at) {
            at += 1;
            let n = |base: u8| usize::from(op - base) + 1;
            match op {
                0..=127 => self.letter(face, op, true),
                128..=131 => {
                    let c = get(&mut at, n(128), false);
                    self.letter(face, c as u8, true);
                }
                133..=136 => {
                    let c = get(&mut at, n(133), false);
                    self.letter(face, c as u8, false);
                }
                132 | 137 => {
                    let (high, wide) = (sized(get(&mut at, 4, true)), sized(get(&mut at, 4, true)));
                    self.rule(high, wide);
                    if op == 132 {
                        self.h += wide;
                    }
                }
                139 => at += 44,
                141 => {
                    stack.push((self.h, self.v, w, x, y, z));
                    self.level += usize::from(inside.is_none());
                }
                142 => {
                    if inside.is_none() {
                        self.leave_line();
                        self.level = self.level.saturating_sub(1);
                    }
                    if let Some(s) = stack.pop() {
                        (self.h, self.v, w, x, y, z) = s;
                    }
                }
                143..=146 => self.h += sized(get(&mut at, n(143), true)),
                147 => self.h += w,
                148..=151 => {
                    w = sized(get(&mut at, n(148), true));
                    self.h += w;
                }
                152 => self.h += x,
                153..=156 => {
                    x = sized(get(&mut at, n(153), true));
                    self.h += x;
                }
                157..=160 => self.v += sized(get(&mut at, n(157), true)),
                161 => self.v += y,
                162..=165 => {
                    y = sized(get(&mut at, n(162), true));
                    self.v += y;
                }
                166 => self.v += z,
                167..=170 => {
                    z = sized(get(&mut at, n(167), true));
                    self.v += z;
                }
                171..=234 => face = self.pick(inside, i64::from(op) - 171),
                235..=238 => {
                    let number = get(&mut at, n(235), false);
                    face = self.pick(inside, number);
                }
                239..=242 => {
                    let length = get(&mut at, n(239), false) as usize;
                    let text = code.get(at..at + length).unwrap_or(b"").to_vec();
                    self.special(&text);
                    at += length;
                }
                243..=246 => {
                    at += n(243) + 12;
                    let length = get(&mut at, 1, false) + get(&mut at, 1, false);
                    at += length as usize;
                }
                247 => {
                    at += 13;
                    at += get(&mut at, 1, false) as usize;
                }
                _ if i32::from(op) == DVI_NODE => {
                    let kind = Node::from(get(&mut at, 1, false) as i32);
                    let values: [i32; 7] = std::array::from_fn(|_| get(&mut at, 4, true) as i32);
                    self.node(kind, values);
                }
                _ => {}
            }
        }
    }

    fn pick(&self, inside: Option<&Face>, number: i64) -> Option<usize> {
        match inside.map(|f| &f.shapes) {
            Some(Shapes::Virtual { faces, .. }) => faces.iter().find(|f| i64::from(f.0) == number).map(|f| f.1),
            _ => self.with.faces.get(&(number as i32 + 1)).copied(),
        }
    }

    // --- Text

    #[inline]
    fn letter(&mut self, face: Option<usize>, c: u8, moves: bool) {
        let Some(index) = face else { return };
        let fonts = self.with.fonts;
        let face = &fonts.faces[index];
        self.h += i64::from(face.shift);
        match &face.shapes {
            Shapes::Real(program) => {
                let wide = fonts.programs[*program].widths[usize::from(c)];
                self.show(*program, face, c, wide);
            }
            Shapes::Virtual { packets, .. } => {
                if let Some(packet) = packets.get(&c) {
                    let (h, v) = (self.h, self.v);
                    self.run(packet, Some(face));
                    (self.h, self.v) = (h, v);
                }
            }
            Shapes::Missing => {}
        }
        self.h -= i64::from(face.shift);
        if moves {
            self.h += i64::from(face.widths[usize::from(c)]);
        }
    }

    #[inline]
    fn show(&mut self, program: usize, face: &Face, c: u8, wide: f64) {
        self.done.programs.entry(program).or_insert([false; 256])[usize::from(c)] = true;
        if !self.in_text {
            self.out("BT\n");
            self.in_text = true;
            self.font = None;
            self.line = (0, 0);
        }
        let (x, y) = (self.x(self.h) - self.origin.0, self.y(self.v) - self.origin.1);
        // Ten-thousandths of a point, as the size is written.
        let size = (f64::from(face.size) / 6.578176).round() / 10_000.0;
        let grown = f64::from(1000 + face.by) / 1000.0;
        let same = self.font == Some((program, face.size, face.by));
        if !same {
            self.end_array();
            let old = self.font.replace((program, face.size, face.by));
            if old.map(|o| (o.0, o.1)) != Some((program, face.size)) {
                self.out(&format!("/{} {size} Tf\n", self.with.fonts.programs[program].label()));
            }
            if old.map_or(0, |o| o.2) != face.by {
                self.out(&format!("{} Tz\n", f64::from(1000 + face.by) / 10.0));
            }
        }
        let target = (f64::from(self.page.origin.0) + self.h as f64) / 65781.76 - self.origin.0 as f64 / 1000.0;
        let unit = size * grown / 1000.0;
        let gap = ((self.pen - target) / unit).round();
        if !self.in_array || y != self.line.1 || gap.abs() > 20_000.0 {
            self.end_array();
            self.numbers(&[x - self.line.0, y - self.line.1], "Td");
            self.line = (x, y);
            self.pen = x as f64 / 1000.0;
            self.out("[(");
            (self.in_array, self.in_string) = (true, true);
        } else if gap != 0.0 {
            if self.in_string {
                self.done.out.push(b')');
            }
            number(&mut self.done.out, gap as i64 * 1000);
            self.done.out.push(b'(');
            self.in_string = true;
            self.pen -= gap * unit;
        }
        match c {
            b'(' | b')' | b'\\' => self.done.out.extend([b'\\', c]),
            b'\r' => self.out("\\r"),
            b'\n' => self.out("\\n"),
            _ => self.done.out.push(c),
        }
        self.pen += wide * unit;
    }

    fn end_array(&mut self) {
        if self.in_array {
            self.out(")]TJ\n");
            (self.in_array, self.in_string) = (false, false);
        }
    }

    fn end_text(&mut self) {
        self.end_array();
        if self.in_text {
            // The scale outlives the text block, unlike the position.
            self.out(if self.font.is_some_and(|f| f.2 != 0) { "100 Tz\nET\n" } else { "ET\n" });
            self.in_text = false;
        }
    }

    // --- Everything else

    fn rule(&mut self, high: i64, wide: i64) {
        if high <= 0 || wide <= 0 {
            return;
        }
        self.end_text();
        let (x, y) = (self.x(self.h) - self.origin.0, self.y(self.v) - self.origin.1);
        let (w, h) = (milli(wide).max(1), milli(high).max(1));
        self.numbers(&[x, y, w, h], "re f");
    }

    /// Put PDF's origin where TeX is.
    fn move_origin(&mut self) {
        self.end_text();
        let here = (self.x(self.h), self.y(self.v));
        if here != self.origin {
            self.out("1 0 0 1 ");
            self.numbers(&[here.0 - self.origin.0, here.1 - self.origin.1], "cm");
            self.origin = here;
        }
    }

    fn literal(&mut self, text: &[u8], place: Where) {
        match place {
            Where::Direct => self.end_array(),
            Where::Page => self.end_text(),
            Where::Origin => self.move_origin(),
        }
        self.done.out.extend(text);
        self.done.out.push(b'\n');
    }

    /// `\special{pdf: ...}` is another way to write a literal.
    fn special(&mut self, text: &[u8]) {
        let Some(rest) = text.trim_ascii_start().strip_prefix(b"pdf:") else { return };
        let (place, rest) = if let Some(rest) = rest.strip_prefix(b"direct:") {
            (Where::Direct, rest)
        } else if let Some(rest) = rest.strip_prefix(b"page:") {
            (Where::Page, rest)
        } else {
            (Where::Origin, rest)
        };
        self.literal(rest, place);
    }

    /// The rectangle of a link or note: its size where given, and the box around it where not.
    fn bounds(&self, x0: i64, x1: i64, v: i64, high: i32, deep: i32, margin: i32) -> [i64; 4] {
        let m = i64::from(margin);
        [self.x(x0 - m), self.y(v + i64::from(deep) + m), self.x(x1 + m), self.y(v - i64::from(high) - m)]
    }

    fn close_piece(&mut self, i: usize) {
        let l = &self.links[i];
        let Some((h, v, high, deep)) = l.from else { return };
        let or = |asked: i32, line: i32| if asked == NULL_FLAG { line } else { asked };
        let end = if l.size[0] == NULL_FLAG { self.h } else { h + i64::from(l.size[0]) };
        let bounds = self.bounds(h, end, v, or(l.size[2], high), or(l.size[1], deep), self.with.link_margin);
        let (link, first) = (l.link, l.first);
        self.links[i].from = None;
        self.links[i].first = false;
        self.done.notes.push(Note::Link { link, first, bounds });
    }

    /// A box ends: so do the pieces of links that began in it.
    fn leave_line(&mut self) {
        for i in 0..self.links.len() {
            if self.links[i].level == self.level {
                self.close_piece(i);
            }
        }
    }

    fn node(&mut self, kind: Node, [a, b, wide, deep, high, line_high, line_deep]: [i32; 7]) {
        let place = [Where::Origin, Where::Page, Where::Direct];
        match kind {
            Node::Literal => {
                let text = self.with.pdf.text(a);
                self.done.literals.push((a, text.to_vec()));
                self.literal(text, place[b as usize % 3]);
            }
            Node::SetMatrix => {
                self.move_origin();
                let text = self.with.pdf.text(a);
                self.done.literals.push((a, text.to_vec()));
                self.done.out.extend(text);
                self.out(" 0 0 cm\n");
            }
            Node::Save => {
                self.move_origin();
                self.saved.push(self.origin);
                self.out("q\n");
            }
            Node::Restore => {
                self.end_text();
                self.out("Q\n");
                if let Some(origin) = self.saved.pop() {
                    self.origin = origin;
                }
            }
            Node::RefXform | Node::RefXimage => {
                self.end_text();
                self.done.objects.insert(a);
                let (x, y) = (self.x(self.h) - self.origin.0, self.y(self.v + i64::from(deep)) - self.origin.1);
                self.out("q ");
                match self.with.pdf.images.get(&a) {
                    None => self.out("1 0 0 1 "),
                    // A page is as large as it was. Shrunk to a square of one by one, as
                    // pictures are, it would lose its soft masks in Apple's PDF reader.
                    Some(image) if is_pdf(&image.file) => {
                        let [x0, y0, x1, y1] = image.bounds.map(f64::from);
                        let across = f64::from(wide) / (x1 - x0).max(1.0);
                        let up = (f64::from(high) + f64::from(deep)) / (y1 - y0).max(1.0);
                        let [across, up] = [across, up].map(|x| (x * 1e6).round() / 1e6);
                        self.out(&format!("{across} 0 0 {up} "));
                    }
                    Some(_) => {
                        number(&mut self.done.out, milli(i64::from(wide)));
                        self.out(" 0 0 ");
                        number(&mut self.done.out, milli(i64::from(high) + i64::from(deep)));
                        self.out(" ");
                    }
                }
                self.numbers(&[x, y], "cm");
                self.out(&format!("/X{a} Do Q\n"));
            }
            Node::StartLink => {
                // `b` is set on a link that was open when the last page ended: then its
                // level comes with it, and it goes on with the next line there.
                let (level, from) = if b == 0 {
                    (self.level, Some((self.h, self.v, line_high, line_deep)))
                } else {
                    (line_high as usize, None)
                };
                self.links.push(OpenLink { link: a, level, size: [wide, deep, high], from, first: b == 0 });
            }
            Node::EndLink => {
                if let Some(last) = self.links.len().checked_sub(1) {
                    self.close_piece(last);
                    self.links.pop();
                }
            }
            Node::Line => {
                for l in self.links.iter_mut().filter(|l| l.from.is_none() && l.level == self.level) {
                    l.from = Some((self.h, self.v, line_high, line_deep));
                }
            }
            Node::Annot => {
                let or = |asked: i32, line: i32| if asked == NULL_FLAG { line } else { asked };
                let end = self.h + if wide == NULL_FLAG { 0 } else { i64::from(wide) };
                let bounds = self.bounds(self.h, end, self.v, or(high, line_high), or(deep, line_deep), 0);
                self.done.notes.push(Note::Annot { object: b, text: a, bounds });
            }
            Node::Dest => {
                let m = i64::from(self.with.dest_margin);
                let bounds = self.bounds(self.h, self.h, self.v, line_high, line_deep, self.with.dest_margin);
                self.done.dests.push((a, [self.x(self.h - m), self.y(self.v - m), bounds[1], bounds[3]]));
            }
            Node::ColorStack | Node::RefObj | Node::SavePos | Node::Nothing => {}
        }
    }
}

#[test]
fn numbers_are_short() {
    let write = |m| {
        let mut out = Vec::new();
        number(&mut out, m);
        String::from_utf8(out).unwrap()
    };
    assert_eq!([0, 1, -500, 12000, 1230, -1001].map(write), ["0", ".001", "-.5", "12", "1.23", "-1.001"]);
    assert_eq!(milli(6578176), 100000);
}
