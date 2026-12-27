//! Reading other people's PDFs, as far as needed to put one of their pages into ours.

use crate::fonts::find;
use crate::write::Body;
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Read;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// Numbers, `true`, `null` and strings: whatever can be copied as it is.
    Raw(Vec<u8>),
    Name(Vec<u8>),
    Array(Vec<Value>),
    Dict(Vec<(Vec<u8>, Value)>),
    Ref(i32),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Dict(entries) => entries.iter().find(|e| e.0 == key.as_bytes()).map(|e| &e.1),
            _ => None,
        }
    }
    fn number(&self) -> Option<f64> {
        match self {
            Value::Raw(text) => std::str::from_utf8(text).ok()?.parse().ok(),
            _ => None,
        }
    }
    fn int(&self) -> Option<i64> {
        self.number().map(|n| n as i64)
    }
}

struct Lexer<'a> {
    text: &'a [u8],
    at: usize,
}

fn is_space(b: u8) -> bool {
    matches!(b, 0 | 9 | 10 | 12 | 13 | 32)
}

impl Lexer<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.get(self.at).copied()
    }

    fn skip(&mut self) {
        while let Some(b) = self.peek() {
            if b == b'%' {
                while self.peek().is_some_and(|b| b != b'\n' && b != b'\r') {
                    self.at += 1;
                }
            } else if is_space(b) {
                self.at += 1;
            } else {
                break;
            }
        }
    }

    fn word(&mut self) -> &[u8] {
        let start = self.at;
        while self.peek().is_some_and(|b| !is_space(b) && !b"()<>[]{}/%".contains(&b)) {
            self.at += 1;
        }
        &self.text[start..self.at]
    }

    fn value(&mut self, depth: usize) -> Option<Value> {
        if depth > 100 {
            return None;
        }
        self.skip();
        let start = self.at;
        match self.peek()? {
            b'/' => {
                self.at += 1;
                Some(Value::Name(self.word().to_vec()))
            }
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                loop {
                    self.skip();
                    if self.peek()? == b']' {
                        self.at += 1;
                        return Some(Value::Array(items));
                    }
                    items.push(self.value(depth + 1)?);
                }
            }
            b'<' if self.text.get(self.at + 1) == Some(&b'<') => {
                self.at += 2;
                let mut entries = Vec::new();
                loop {
                    self.skip();
                    if self.peek()? == b'>' {
                        self.at += 2;
                        return Some(Value::Dict(entries));
                    }
                    let Value::Name(key) = self.value(depth + 1)? else { return None };
                    entries.push((key, self.value(depth + 1)?));
                }
            }
            b'<' => {
                self.at += self.text[self.at..].iter().position(|&b| b == b'>')? + 1;
                Some(Value::Raw(self.text[start..self.at].to_vec()))
            }
            b'(' => {
                let mut open = 0;
                loop {
                    match self.peek()? {
                        b'\\' => self.at += 1,
                        b'(' => open += 1,
                        b')' => open -= 1,
                        _ => {}
                    }
                    self.at += 1;
                    if open == 0 {
                        return Some(Value::Raw(self.text.get(start..self.at)?.to_vec()));
                    }
                }
            }
            _ => {
                let word = self.word().to_vec();
                if word.is_empty() {
                    return None;
                }
                if word.iter().all(u8::is_ascii_digit) {
                    // Perhaps `12 0 R`
                    let after = self.at;
                    self.skip();
                    if self.word().iter().all(u8::is_ascii_digit) && self.at > after + 1 {
                        self.skip();
                        if self.word() == b"R" {
                            return Some(Value::Ref(std::str::from_utf8(&word).ok()?.parse().ok()?));
                        }
                    }
                    self.at = after;
                }
                Some(Value::Raw(word))
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Place {
    At(usize),
    /// In an object stream, at this place among its objects.
    In(i32, usize),
}

type Object = (Value, Option<(usize, usize)>);

pub struct Reader<'a> {
    file: &'a [u8],
    places: HashMap<i32, Place>,
    trailer: Value,
    /// Object streams that have been opened: where their objects begin, and their bytes.
    opened: RefCell<HashMap<i32, Arc<OpenedStream>>>,
}

type OpenedStream = (Vec<usize>, Vec<u8>);

pub struct PageFound {
    pub bounds: [f64; 4],
    pub rotate: i64,
    pub pages: i32,
    page: Value,
    resources: Value,
}

impl<'a> Reader<'a> {
    pub fn new(file: &'a [u8]) -> Result<Self, String> {
        let mut reader =
            Reader { file, places: HashMap::new(), trailer: Value::Dict(Vec::new()), opened: RefCell::default() };
        let tail = &file[file.len().saturating_sub(2048)..];
        let start = tail.windows(9).rposition(|w| w == b"startxref").and_then(|i| {
            let mut lexer = Lexer { text: tail, at: i + 9 };
            lexer.value(0)?.int()
        });
        let ok = start.is_some_and(|s| reader.table(s as usize, 0).is_some()) && reader.root().is_some();
        if !ok {
            reader.rebuild();
        }
        if reader.trailer.get("Encrypt").is_some() {
            return Err("it is encrypted".into());
        }
        reader.root().is_some().then_some(reader).ok_or("it is damaged".into())
    }

    fn root(&self) -> Option<Value> {
        self.follow(self.trailer.get("Root")?).get("Pages").cloned()
    }

    fn table(&mut self, at: usize, depth: usize) -> Option<()> {
        if depth > 200 {
            return None;
        }
        let mut lexer = Lexer { text: self.file, at };
        lexer.skip();
        let trailer = if self.file.get(lexer.at..)?.starts_with(b"xref") {
            lexer.at += 4;
            loop {
                lexer.skip();
                if self.file.get(lexer.at..)?.starts_with(b"trailer") {
                    lexer.at += 7;
                    break lexer.value(0)?;
                }
                let first = lexer.value(0)?.int()?;
                let count = lexer.value(0)?.int()?;
                for i in 0..count {
                    let place = lexer.value(0)?.int()?;
                    lexer.value(0)?;
                    lexer.skip();
                    if lexer.word() == b"n" {
                        self.places.entry((first + i) as i32).or_insert(Place::At(place as usize));
                    }
                }
            }
        } else {
            let (dict, stream) = self.object_at(at)?;
            let data = self.decode(&dict, stream?)?;
            let widths: Vec<usize> = match dict.get("W")? {
                Value::Array(w) => w.iter().map(|n| n.int().unwrap_or(0) as usize).collect(),
                _ => return None,
            };
            let index: Vec<i64> = match dict.get("Index") {
                Some(Value::Array(i)) => i.iter().filter_map(Value::int).collect(),
                _ => vec![0, dict.get("Size")?.int()?],
            };
            let mut rows = data.chunks_exact(widths.iter().sum::<usize>().max(1));
            for part in index.as_chunks::<2>().0 {
                for n in part[0]..part[0] + part[1] {
                    let Some(row) = rows.next() else { break };
                    let mut from = 0;
                    let mut field = |i: usize, default: usize| {
                        let width = *widths.get(i).unwrap_or(&0);
                        let value = row[from..from + width].iter().fold(0usize, |a, &b| a << 8 | usize::from(b));
                        from += width;
                        if width == 0 {
                            default
                        } else {
                            value
                        }
                    };
                    let (kind, a, b) = (field(0, 1), field(1, 0), field(2, 0));
                    let place = match kind {
                        1 => Place::At(a),
                        2 => Place::In(a as i32, b),
                        _ => continue,
                    };
                    self.places.entry(n as i32).or_insert(place);
                }
            }
            dict
        };
        let next = |key: &str| trailer.get(key).and_then(Value::int);
        let (hybrid, previous) = (next("XRefStm"), next("Prev"));
        if let (Value::Dict(all), Value::Dict(new)) = (&mut self.trailer, &trailer) {
            for entry in new {
                if !all.iter().any(|e| e.0 == entry.0) {
                    all.push(entry.clone());
                }
            }
        }
        if let Some(at) = hybrid {
            self.table(at as usize, depth + 1);
        }
        if let Some(at) = previous {
            self.table(at as usize, depth + 1)?;
        }
        Some(())
    }

    /// The table is missing or wrong: find the objects by looking for them.
    fn rebuild(&mut self) {
        self.places.clear();
        let mut at = 0;
        while let Some(i) = find(&self.file[at..], b" obj") {
            let end = at + i;
            let digits = |to: usize| (0..to).rev().take_while(|&i| self.file[i].is_ascii_digit()).last();
            if let Some(space) = digits(end).and_then(|g| g.checked_sub(1)) {
                if let Some(start) = digits(space) {
                    if let Some(n) = std::str::from_utf8(&self.file[start..space]).ok().and_then(|n| n.parse().ok()) {
                        self.places.insert(n, Place::At(start));
                    }
                }
            }
            at = end + 4;
        }
        let mut trailer = Vec::new();
        for (&n, place) in &self.places.clone() {
            let Place::At(at) = *place else { continue };
            let Some((value, stream)) = self.object_at(at) else { continue };
            match value.get("Type") {
                Some(Value::Name(t)) if t == b"Catalog" => trailer.push((b"Root".to_vec(), Value::Ref(n))),
                Some(Value::Name(t)) if t == b"ObjStm" && stream.is_some() => {
                    if let Some(opened) = self.open(n) {
                        let mut lexer = Lexer { text: &opened.1, at: 0 };
                        for i in 0..opened.0.len() {
                            let Some(m) = lexer.value(0).and_then(|v| v.int()) else { break };
                            lexer.value(0);
                            self.places.entry(m as i32).or_insert(Place::In(n, i));
                        }
                    }
                }
                _ => {}
            }
        }
        if let Some(i) = find(self.file, b"trailer") {
            if let Some(Value::Dict(entries)) = (Lexer { text: self.file, at: i + 7 }).value(0) {
                trailer.extend(entries);
            }
        }
        self.trailer = Value::Dict(trailer);
    }

    fn object_at(&self, at: usize) -> Option<Object> {
        let mut lexer = Lexer { text: self.file, at };
        lexer.skip();
        lexer.word();
        lexer.skip();
        lexer.word();
        lexer.skip();
        if lexer.word() != b"obj" {
            return None;
        }
        let value = lexer.value(0)?;
        lexer.skip();
        if !self.file[lexer.at..].starts_with(b"stream") {
            return Some((value, None));
        }
        let mut start = lexer.at + 6;
        start += match self.file.get(start..start + 2) {
            Some(b"\r\n") => 2,
            Some([b'\n' | b'\r', _]) => 1,
            _ => 0,
        };
        let length = value.get("Length").and_then(|l| self.follow(l).int()).map(|l| start + l as usize);
        let right = |end: usize| self.file.get(end..end + 20).is_some_and(|t| find(t, b"endstream").is_some());
        let end =
            length.filter(|&end| right(end)).or_else(|| find(&self.file[start..], b"endstream").map(|i| start + i))?;
        Some((value, Some((start, end))))
    }

    fn open(&self, n: i32) -> Option<Arc<OpenedStream>> {
        if let Some(opened) = self.opened.borrow().get(&n) {
            return Some(opened.clone());
        }
        let Place::At(at) = *self.places.get(&n)? else { return None };
        let (dict, stream) = self.object_at(at)?;
        let data = self.decode(&dict, stream?)?;
        let (count, first) = (dict.get("N")?.int()?, dict.get("First")?.int()? as usize);
        let mut lexer = Lexer { text: &data, at: 0 };
        let mut starts = Vec::new();
        for _ in 0..count {
            lexer.value(0)?;
            starts.push(first + lexer.value(0)?.int()? as usize);
        }
        let opened = Arc::new((starts, data));
        self.opened.borrow_mut().insert(n, opened.clone());
        Some(opened)
    }

    fn object(&self, n: i32) -> Option<Object> {
        match *self.places.get(&n)? {
            Place::At(at) => self.object_at(at),
            Place::In(stream, i) => {
                let opened = self.open(stream)?;
                let value = Lexer { text: &opened.1, at: *opened.0.get(i)? }.value(0)?;
                Some((value, None))
            }
        }
    }

    /// What a value is, if it only says where that is.
    fn follow(&self, value: &Value) -> Value {
        let mut value = value.clone();
        for _ in 0..20 {
            match value {
                Value::Ref(n) => value = self.object(n).map_or(Value::Raw(b"null".to_vec()), |o| o.0),
                _ => break,
            }
        }
        value
    }

    fn decode(&self, dict: &Value, (from, to): (usize, usize)) -> Option<Vec<u8>> {
        let mut data = self.file[from..to].to_vec();
        let list = |key: &str| match dict.get(key).map(|v| self.follow(v)) {
            Some(Value::Array(items)) => items.iter().map(|i| self.follow(i)).collect(),
            Some(one) => vec![one],
            None => Vec::new(),
        };
        let settings = list("DecodeParms");
        for (i, filter) in list("Filter").iter().enumerate() {
            if *filter != Value::Name(b"FlateDecode".to_vec()) && *filter != Value::Name(b"Fl".to_vec()) {
                return None;
            }
            let mut out = Vec::new();
            // Files that end too early are common, and what came out so far is good.
            let _ = flate2::read::ZlibDecoder::new(&data[..]).read_to_end(&mut out);
            data = out;
            let setting = |key: &str, default: i64| {
                settings.get(i).and_then(|s| s.get(key)).and_then(Value::int).unwrap_or(default).max(0) as usize
            };
            if setting("Predictor", 1) >= 10 {
                let part = (setting("Colors", 1) * setting("BitsPerComponent", 8)).div_ceil(8);
                let row = (setting("Colors", 1) * setting("BitsPerComponent", 8) * setting("Columns", 1)).div_ceil(8);
                data = unpredict(&data, row, part);
            }
        }
        Some(data)
    }

    pub fn page(&self, wanted: i32) -> Option<PageFound> {
        let root = self.follow(&self.root()?);
        let pages = root.get("Count").map(|c| self.follow(c)).and_then(|c| c.int()).unwrap_or(1) as i32;
        let mut passed = 0;
        let mut inherited = HashMap::new();
        let page = self.walk(&root, wanted.max(1), &mut passed, &mut inherited, 0)?;
        let given = |key: &str| page.get(key).map(|v| self.follow(v)).or_else(|| inherited.get(key).cloned());
        let edges = |key: &str| match given(key) {
            Some(Value::Array(items)) => {
                let n: Vec<f64> = items.iter().filter_map(|i| self.follow(i).number()).collect();
                (n.len() == 4).then(|| [n[0].min(n[2]), n[1].min(n[3]), n[0].max(n[2]), n[1].max(n[3])])
            }
            _ => None,
        };
        let media = edges("MediaBox").unwrap_or([0.0, 0.0, 612.0, 792.0]);
        let crop = edges("CropBox").unwrap_or(media);
        // What is cropped cannot be outside the paper.
        let bounds = [crop[0].max(media[0]), crop[1].max(media[1]), crop[2].min(media[2]), crop[3].min(media[3])];
        let rotate = given("Rotate").and_then(|r| r.int()).unwrap_or(0).rem_euclid(360);
        let resources = given("Resources").unwrap_or(Value::Dict(Vec::new()));
        Some(PageFound { bounds, rotate, pages, page, resources })
    }

    fn walk(
        &self,
        node: &Value,
        wanted: i32,
        passed: &mut i32,
        inherited: &mut HashMap<&'static str, Value>,
        depth: usize,
    ) -> Option<Value> {
        let Some(Value::Array(kids)) = node.get("Kids").map(|k| self.follow(k)) else {
            *passed += 1;
            return (*passed == wanted).then(|| node.clone());
        };
        if depth > 60 {
            return None;
        }
        let before = inherited.clone();
        for key in ["MediaBox", "CropBox", "Rotate", "Resources"] {
            if let Some(value) = node.get(key) {
                inherited.insert(key, self.follow(value));
            }
        }
        for kid in &kids {
            if let Some(page) = self.walk(&self.follow(kid), wanted, passed, inherited, depth + 1) {
                return Some(page);
            }
        }
        *inherited = before;
        None
    }

    /// A page as a form with its corner at the origin, and all it needs. The form is
    /// first; others are referred to by their place in the list, between two bytes of 2.
    pub fn form(&self, found: &PageFound, attr: &str) -> Result<Vec<Body>, String> {
        let streams = match found.page.get("Contents").map(|c| (c, self.follow(c))) {
            Some((_, Value::Array(parts))) => parts,
            Some((one, _)) => vec![one.clone()],
            None => Vec::new(),
        };
        let mut data = Vec::new();
        let mut filter = Vec::new();
        for part in &streams {
            let Value::Ref(n) = part else { continue };
            let Some((dict, Some(place))) = self.object(*n) else { continue };
            if streams.len() == 1 {
                // One stream can stay as it is, however it is packed.
                data = self.file[place.0..place.1].to_vec();
                for key in ["Filter", "DecodeParms"] {
                    if let Some(value) = dict.get(key) {
                        filter.extend(format!("/{key} ").bytes());
                        write_value(&self.follow(value), &mut filter, &mut |_| 0);
                        filter.push(b' ');
                    }
                }
            } else {
                data.extend(self.decode(&dict, place).ok_or("it is packed in a way that cannot be read")?);
                data.push(b'\n');
            }
        }
        if streams.len() > 1 {
            data = crate::write::squeeze(&data, 6);
            filter = b"/Filter /FlateDecode ".to_vec();
        }

        let [x0, y0, x1, y1] = found.bounds;
        let (turn, x, y) = match found.rotate {
            90 => ("0 -1 1 0", 0.0 - y0, x1),
            180 => ("-1 0 0 -1", x1, y1),
            270 => ("0 1 -1 0", y1, 0.0 - x0),
            _ => ("1 0 0 1", 0.0 - x0, 0.0 - y0),
        };
        let group = found.page.get("Group");
        let attr = if group.is_some() { without_group(attr) } else { attr.into() };
        let mut dict = format!(
            "/Type /XObject /Subtype /Form /FormType 1 /BBox [{x0} {y0} {x1} {y1}] /Matrix [{turn} {x} {y}] {attr} "
        )
        .into_bytes();
        dict.extend(filter);

        // Copy whatever is referred to, and what that refers to, and so on.
        let mut numbers: HashMap<i32, usize> = HashMap::new();
        let mut queue = Vec::new();
        let mut bodies = Vec::new();
        {
            let mut give = |n: i32| {
                let next = numbers.len() + 1;
                *numbers.entry(n).or_insert_with(|| {
                    queue.push(n);
                    next
                })
            };
            dict.extend(b"/Resources ");
            write_value(&found.resources, &mut dict, &mut give);
            if let Some(group) = group {
                dict.extend(b" /Group ");
                write_value(group, &mut dict, &mut give);
            }
        }
        bodies.push(Body::Stream(dict, Arc::new(data)));
        let mut done = 0;
        while done < queue.len() {
            let n = queue[done];
            done += 1;
            let (value, stream) = self.object(n).unwrap_or((Value::Raw(b"null".to_vec()), None));
            let mut give = |n: i32| {
                let next = numbers.len() + 1;
                *numbers.entry(n).or_insert_with(|| {
                    queue.push(n);
                    next
                })
            };
            let mut out = Vec::new();
            // A page referred to from inside one would bring its whole document along.
            if matches!(value.get("Type"), Some(Value::Name(t)) if t == b"Page" || t == b"Pages" || t == b"Catalog") {
                bodies.push(Body::Plain(b"null".to_vec()));
                continue;
            }
            match (stream, value) {
                (Some((from, to)), Value::Dict(entries)) => {
                    for (key, value) in entries.iter().filter(|e| e.0 != b"Length") {
                        out.push(b'/');
                        out.extend(key);
                        out.push(b' ');
                        write_value(value, &mut out, &mut give);
                        out.push(b' ');
                    }
                    bodies.push(Body::Stream(out, Arc::new(self.file[from..to].to_vec())));
                }
                (_, value) => {
                    write_value(&value, &mut out, &mut give);
                    bodies.push(Body::Plain(out));
                }
            }
        }
        Ok(bodies)
    }
}

/// What the document says of an image, but for the group: LaTeX always asks for one, and
/// the page has its own.
fn without_group(attr: &str) -> String {
    let Some((before, group)) = attr.split_once("/Group") else { return attr.into() };
    let mut rest = Lexer { text: group.as_bytes(), at: 0 };
    let end = rest.value(0).map_or(0, |_| rest.at);
    format!("{before}{}", String::from_utf8_lossy(&group.as_bytes()[end..]))
}

fn write_value(value: &Value, out: &mut Vec<u8>, give: &mut dyn FnMut(i32) -> usize) {
    match value {
        // A string may hold a byte of 2, which here marks where a number goes.
        Value::Raw(text) if text.contains(&2) => {
            let mut quoted = false;
            for &b in text {
                if b == 2 {
                    out.truncate(out.len() - usize::from(quoted));
                    out.extend(b"\\002");
                } else {
                    out.push(b);
                }
                quoted = b == b'\\' && !quoted;
            }
        }
        Value::Raw(text) => out.extend(text),
        Value::Name(name) => {
            out.push(b'/');
            out.extend(name);
        }
        Value::Array(items) => {
            out.push(b'[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(b' ');
                }
                write_value(item, out, give);
            }
            out.push(b']');
        }
        Value::Dict(entries) => {
            out.extend(b"<<");
            for (key, value) in entries {
                out.push(b'/');
                out.extend(key);
                out.push(b' ');
                write_value(value, out, give);
            }
            out.extend(b">>");
        }
        Value::Ref(n) => out.extend(format!("\x02{}\x02 0 R", give(*n)).bytes()),
    }
}

/// Undo the filters of PNG, which PDF borrowed.
fn unpredict(data: &[u8], row: usize, part: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(data.len());
    let mut above = vec![0u8; row];
    for line in data.chunks(row + 1) {
        let mut now = line[1..].to_vec();
        now.resize(row, 0);
        for i in 0..row {
            let left = if i >= part { now[i - part] } else { 0 };
            let corner = if i >= part { above[i - part] } else { 0 };
            let guess = match line[0] {
                1 => left,
                2 => above[i],
                3 => ((u16::from(left) + u16::from(above[i])) / 2) as u8,
                4 => {
                    let (a, b, c) = (i32::from(left), i32::from(above[i]), i32::from(corner));
                    let p = a + b - c;
                    let (da, db, dc) = ((p - a).abs(), (p - b).abs(), (p - c).abs());
                    if da <= db && da <= dc {
                        left
                    } else if db <= dc {
                        above[i]
                    } else {
                        corner
                    }
                }
                _ => 0,
            };
            now[i] = now[i].wrapping_add(guess);
        }
        out.extend(&now);
        above = now;
    }
    out
}

#[test]
fn a_page_keeps_its_own_group() {
    assert_eq!(without_group("/A 1 /Group<</S/Transparency/K false>> /B 2"), "/A 1  /B 2");
    assert_eq!(without_group("/A 1"), "/A 1");
}

#[test]
fn values_come_back_as_they_were() {
    let text = b"<</A [1 0 R -2.5 (a\\)b(c)) <0F>]/B/C#20d/D <</E true>>/F (\x02\\\x02\\\\\x02)>>";
    let value = Lexer { text, at: 0 }.value(0).unwrap();
    assert_eq!(value.get("D").and_then(|d| d.get("E")), Some(&Value::Raw(b"true".to_vec())));
    let mut out = Vec::new();
    write_value(&value, &mut out, &mut |n| n as usize + 6);
    assert_eq!(out, b"<</A [\x027\x02 0 R -2.5 (a\\)b(c)) <0F>]/B /C#20d/D <</E true>>/F (\\002\\002\\\\\\002)>>");
}
