//! Watching TeX work: where everything landed, which element owns it, which line of
//! the source it came from, and what went wrong.
//!
//! One rule governs this file: observe, never disturb. Nodes are tagged in a table
//! beside TeX's memory, and nothing is ever added to a list.

use crate::host::{Stream, NULL_FLAG};
use crate::primitives::Node;
use crate::tex::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

/// Scaled points to a PDF point.
const PT: f64 = 65536.0 * 72.27 / 72.0;

/// What there was to see, in order. `look.lua` in `ltx` says the same things.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Event {
    Error {
        file: String,
        line: i32,
        #[serde(default)]
        message: String,
        context: String,
        command: Option<String>,
        #[serde(default)]
        similar: Vec<String>,
    },
    Warning {
        file: String,
        line: i32,
        message: String,
    },
    Open {
        id: usize,
        kind: String,
        file: String,
        line: i32,
        #[serde(default)]
        level: String,
        #[serde(default)]
        title: String,
    },
    Close {
        id: usize,
        line: i32,
    },
    Caption {
        id: usize,
        title: String,
    },
    Geometry {
        paper_width: f64,
        paper_height: f64,
        top: f64,
        width: f64,
        height: f64,
        column_width: f64,
        columns: i32,
        leading: f64,
    },
    Page {
        number: usize,
        #[serde(default)]
        folio: String,
        left: f64,
        lines: Vec<Line>,
        marks: Vec<Mark>,
        spills: Vec<Spill>,
        extents: Vec<Extent>,
    },
}

/// A line of a paragraph. Positions are in PDF points from the top left.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Line {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub d: f64,
    /// How far its text reaches.
    pub reach: f64,
    /// Whether a paragraph ends with it.
    #[serde(default)]
    pub last: bool,
    /// The file it came from, as a number.
    pub tag: Option<usize>,
    pub line: Option<i32>,
    pub element: Option<usize>,
    /// How much of it sticks out.
    pub excess: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mark {
    pub id: usize,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Spill {
    pub x: f64,
    pub y: f64,
    pub excess: f64,
    pub element: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Extent {
    pub id: usize,
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

/// Where a node came from.
#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
struct Spot {
    element: i32,
    mark: i32,
    file: usize,
    line: i32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Look {
    spots: Vec<Spot>,
    /// For each word of memory that begins a node, its spot; or `LINE`.
    #[serde(skip)]
    tags: Vec<i32>,
    /// The same while at rest: only the ones that are set.
    set: Vec<(i32, i32)>,
    /// While a paragraph is broken, new nodes come from nowhere in particular.
    paused: bool,
    files: Vec<String>,
    /// The file read at each depth, if it is one.
    open: Vec<Option<usize>>,
    pub events: Vec<Arc<Event>>,
    /// How much of the log has been told.
    told: usize,
    before_context: usize,
    /// Elements by number, from 1: the one around each, and whether it is a drawing.
    elements: Vec<(usize, bool)>,
    stack: Vec<(usize, String)>,
    sheets: usize,
}

/// The tag of a box that is a line of a paragraph.
const LINE: i32 = -1;

const ELEMENT: &str = "ltxelement";
const MARK: &str = "ltxmark";

impl Look {
    pub fn files(&self) -> &[String] {
        &self.files
    }

    /// A copy to put aside, with only the tags that are set.
    pub(crate) fn rested(&mut self, used: [Range<usize>; 2]) -> Look {
        let tags = std::mem::take(&mut self.tags);
        let mut copy = self.clone();
        if !tags.is_empty() {
            copy.set = used.into_iter().flatten().filter(|&i| tags[i] != 0).map(|i| (i as i32, tags[i])).collect();
        }
        self.tags = tags;
        copy
    }

    /// Clear the table, for another to use.
    pub(crate) fn forget(&mut self, used: [Range<usize>; 2]) {
        if !self.tags.is_empty() {
            used.into_iter().for_each(|part| self.tags[part].fill(0));
        }
    }

    /// Wake up with the table that `old` had, which is clear.
    pub(crate) fn wake(&mut self, old: &mut Look, size: usize) {
        self.tags = std::mem::take(&mut old.tags);
        if self.tags.len() != size {
            self.tags = bytemuck::zeroed_vec(size);
        }
        for (i, tag) in std::mem::take(&mut self.set) {
            self.tags[i as usize] = tag;
        }
    }

    /// A file has been opened at this depth.
    pub(crate) fn opened(&mut self, depth: usize, name: &str) {
        let file = self.files.iter().position(|f| f == name).unwrap_or_else(|| {
            self.files.push(name.to_string());
            self.files.len() - 1
        });
        self.open.resize(depth.max(1), None);
        self.open[depth.max(1) - 1] = Some(file);
    }
}

impl Tex {
    /// Begin to watch.
    pub(crate) fn watch(&mut self) {
        self.looking = true;
        self.look.tags = bytemuck::zeroed_vec(self.size.mem_max as usize + 1);
        self.look.spots = vec![Spot::default()];
    }

    pub(crate) fn ltx_new_level(&mut self) {
        let depth = self.in_open as usize;
        self.look.open.resize(depth, None);
        self.look.open[depth - 1] = None;
    }

    /// The file and line being read. What comes from no file, such as `\scantokens`, is
    /// where the file that asked for it is.
    #[inline]
    fn place(&self) -> (usize, i32) {
        let (mut depth, mut line) = (self.in_open as usize, self.line);
        while depth > 1 && self.look.open.get(depth - 1).is_none_or(|f| f.is_none()) {
            line = self.line_stack[depth - 1];
            depth -= 1;
        }
        (self.look.open.get(depth.max(1) - 1).copied().flatten().unwrap_or(0), line)
    }

    #[inline]
    fn spot(&mut self) -> i32 {
        if self.look.paused {
            return 0;
        }
        let at = |t: &Tex, place: i32| t.eqtb[(place - ACTIVE_BASE) as usize].int();
        let (element, mark) = (at(self, self.element_place()), at(self, self.element_place() + 1));
        let (file, line) = self.place();
        let now = Spot { element, mark, file, line };
        if self.look.spots.last() != Some(&now) {
            self.look.spots.push(now);
        }
        self.look.spots.len() as i32 - 1
    }

    pub(crate) fn ltx_tag(&mut self, p: i32) {
        self.look.tags[p as usize] = self.spot();
    }
    pub(crate) fn ltx_same_tag(&mut self, new: i32, old: i32) {
        self.look.tags[new as usize] = self.look.tags[old as usize];
    }
    pub(crate) fn ltx_tag_line(&mut self, p: i32) {
        self.look.tags[p as usize] = LINE;
    }
    pub(crate) fn pause_look(&mut self) {
        self.look.paused = true;
    }
    pub(crate) fn ltx_end_lines(&mut self) {
        self.look.paused = false;
    }

    fn tell(&mut self, event: Event) {
        self.look.events.push(Arc::new(event));
    }

    /// Something is wrong with the PDF, at no line in particular.
    pub(crate) fn warn(&mut self, message: String) {
        if self.looking {
            self.tell(Event::Warning { file: String::new(), line: 0, message });
        }
    }

    fn here(&self) -> (String, i32) {
        let (file, line) = self.place();
        (self.look.files.get(file).cloned().unwrap_or_default(), line)
    }

    // --- Errors

    pub(crate) fn ltx_before_context(&mut self) {
        self.look.before_context = self.host.written(Stream::LogFile).len();
    }

    pub(crate) fn ltx_error(&mut self) {
        let log = self.host.written(Stream::LogFile);
        let split = self.look.before_context.min(log.len());
        let said = String::from_utf8_lossy(&log[self.look.told.min(split)..split]).into_owned();
        // LaTeX prints some errors itself and then gives up, so there may be two.
        let message = said.find("\n! ").map_or(said.as_str(), |i| &said[i + 1..]).to_string();
        let last = message.rfind("\n! ").map_or(message.as_str(), |i| &message[i + 1..]);
        let context = String::from_utf8_lossy(&log[split..]).trim_matches('\n').to_string();
        self.look.told = log.len();
        let mut command = None;
        let mut similar = Vec::new();
        if last.starts_with("! Undefined control sequence") {
            let first = context.lines().next().unwrap_or("").trim_end();
            command = first
                .rfind('\\')
                .map(|i| &first[i + 1..])
                .filter(|c| !c.is_empty() && c.bytes().all(|b| b.is_ascii_alphabetic()));
            similar = command.map_or(Vec::new(), |c| self.neighbours(c));
        }
        let (command, message) = (command.map(String::from), message.clone());
        let (file, line) = self.here();
        self.tell(Event::Error { file, line, message, context, command, similar });
    }

    /// What was said since the last event, if TeX could not go on.
    pub fn last_words(&self) -> Vec<String> {
        if self.history < FATAL_ERROR_STOP {
            return Vec::new();
        }
        let said = String::from_utf8_lossy(&self.host.last_log).into_owned();
        let from = said.rfind("\n! ").map_or(0, |i| i + 1);
        said[from..].lines().take(12).map(String::from).collect()
    }

    /// The commands closest to a misspelt one, of all that are defined.
    fn neighbours(&self, name: &str) -> Vec<String> {
        let limit = if name.len() < 5 { 1 } else { 2 };
        let mut found = Vec::new();
        for cs in HASH_BASE..UNDEFINED_CONTROL_SEQUENCE {
            let text = self.hash[(cs - HASH_BASE) as usize].rh();
            if text <= 0 || self.eqtb[(cs - ACTIVE_BASE) as usize].b0() == UNDEFINED_CS {
                continue;
            }
            let (from, to) = (self.str_start[text as usize] as usize, self.str_start[text as usize + 1] as usize);
            let other = &self.str_pool[from..to];
            if other.len().abs_diff(name.len()) <= limit
                && other != name.as_bytes()
                && other.iter().all(u8::is_ascii_alphabetic)
            {
                let away = distance(name.as_bytes(), other);
                if away <= limit {
                    found.push((away, String::from_utf8_lossy(other).into_owned()));
                }
            }
        }
        found.sort();
        found.dedup();
        let nearest = found.first().map_or(0, |f| f.0);
        found.into_iter().filter(|f| f.0 == nearest).map(|f| f.1).take(3).collect()
    }

    // --- What LaTeX tells us, through \ltxlook

    /// `\ltxlook{what}{...}`: see `look.tex`.
    pub(crate) fn hear(&mut self, what: &str, detail: &str) {
        if !self.looking {
            return;
        }
        let (file, line) = self.here();
        match what {
            "open" => {
                let outer = self.look.stack.last().map_or(0, |s| s.0);
                let id = self.register(detail, outer, String::new(), String::new());
                self.look.stack.push((id, detail.to_string()));
                self.eq_word_define(self.element_place(), id as i32);
            }
            "close" => {
                if let Some(i) = self.look.stack.iter().rposition(|s| s.1 == detail) {
                    let id = self.look.stack[i].0;
                    self.look.stack.truncate(i);
                    self.tell(Event::Close { id, line });
                }
            }
            "warning" => {
                let message = self.macro_text("ltx@message");
                self.tell(Event::Warning { file, line, message });
            }
            "contents" => {
                let title = self.macro_text("ltx@title");
                let (list, level) = detail.split_once('|').unwrap_or((detail, ""));
                if list == "toc" {
                    let id = self.register("heading", 0, level.into(), title);
                    self.eq_word_define(self.element_place() + 1, id as i32);
                } else if let Some(owner) = self.look.stack.iter().rev().find(|s| s.1.starts_with(level)) {
                    self.tell(Event::Caption { id: owner.0, title });
                }
            }
            "done" => self.eq_word_define(self.element_place() + 1, 0),
            "geometry" => {
                let pt = |sp: i32| f64::from(sp) / PT;
                let dimen = |t: &Tex, name: &str| pt(t.dimen_named(name));
                let (wide, high) = self.page_size();
                let event = Event::Geometry {
                    paper_width: pt(wide),
                    paper_height: pt(high),
                    top: pt(self.pdf_dimen("pdfvorigin") + self.offset(V_OFFSET_CODE))
                        + dimen(self, "topmargin")
                        + dimen(self, "headheight")
                        + dimen(self, "headsep"),
                    width: dimen(self, "textwidth"),
                    height: dimen(self, "textheight"),
                    column_width: dimen(self, "columnwidth"),
                    columns: detail.parse().unwrap_or(1),
                    leading: {
                        let glue = self.eqtb[(GLUE_BASE + BASELINE_SKIP_CODE - ACTIVE_BASE) as usize].rh();
                        pt(self.mem[glue as usize + 1].int())
                    },
                };
                self.tell(event);
            }
            _ => {}
        }
    }

    fn register(&mut self, kind: &str, parent: usize, level: String, title: String) -> usize {
        self.look.elements.push((parent, kind == "tikzpicture"));
        let id = self.look.elements.len();
        let (file, line) = self.here();
        self.tell(Event::Open { id, kind: kind.into(), file, line, level, title });
        id
    }

    /// The control sequence of this name, if anything has it.
    fn named(&self, name: &str) -> Option<i32> {
        let mut h = 0;
        for b in name.bytes() {
            h = (h + h + i32::from(b)) % HASH_PRIME;
        }
        let mut p = h + HASH_BASE;
        loop {
            let entry = self.hash[(p - HASH_BASE) as usize];
            if entry.rh() > 0 && self.pool_bytes(entry.rh()) == name.as_bytes() {
                return Some(p);
            }
            if entry.lh() == 0 {
                return None;
            }
            p = entry.lh();
        }
    }

    /// The text of a macro without parameters, as it stands.
    fn macro_text(&mut self, name: &str) -> String {
        let Some(meaning) = self.named(name).map(|cs| self.eqtb[(cs - ACTIVE_BASE) as usize]) else {
            return String::new();
        };
        if meaning.b0() < CALL {
            return String::new();
        }
        let text = self.printed(|t| t.token_show(meaning.rh()));
        let text = String::from_utf8_lossy(&text).into_owned();
        text.split_once("->").map_or(String::new(), |t| t.1.to_string())
    }

    fn dimen_named(&self, name: &str) -> i32 {
        let Some(meaning) = self.named(name).map(|cs| self.eqtb[(cs - ACTIVE_BASE) as usize]) else { return 0 };
        match meaning.b0() {
            ASSIGN_DIMEN => self.eqtb[(meaning.rh() - ACTIVE_BASE) as usize].int(),
            REGISTER if meaning.rh() > 19 => self.mem[meaning.rh() as usize + 2].int(),
            _ => 0,
        }
    }

    // --- Pages

    /// A page is about to be shipped: note where everything landed.
    pub(crate) fn look_at_page(&mut self, p: i32) {
        let hfuzz = self.eqtb[(DIMEN_BASE + HFUZZ_CODE - ACTIVE_BASE) as usize].int();
        let origin = (
            self.pdf_dimen("pdfhorigin") + self.offset(H_OFFSET_CODE),
            self.pdf_dimen("pdfvorigin") + self.offset(V_OFFSET_CODE),
        );
        let height = self.mem[p as usize + 3].int();
        let mut walk = Walk {
            tex: self,
            hfuzz,
            overlaid: 0,
            lines: vec![],
            marks: vec![],
            spills: vec![],
            extents: BTreeMap::new(),
            seen: HashSet::new(),
        };
        walk.a_box(p, origin.0.into(), i64::from(origin.1) + i64::from(height), None);
        let Walk { lines, marks, spills, extents, .. } = walk;
        self.look.sheets += 1;
        let extents = extents.into_iter().map(|(id, b)| {
            let [x0, y0, x1, y1] = b.map(|v| v as f64 / PT);
            Extent { id, x0, y0, x1, y1 }
        });
        // Two-sided documents have another margin on even pages.
        let two_sided =
            self.named("if@twoside").is_some_and(|cs| self.eqtb[(cs - ACTIVE_BASE) as usize].rh() == IF_TRUE_CODE);
        let page = self.eqtb[(COUNT_BASE - ACTIVE_BASE) as usize].int();
        let margin = self.dimen_named(if two_sided && page % 2 == 0 { "evensidemargin" } else { "oddsidemargin" });
        let folio = self.macro_text("ltx@folio");
        let extents = extents.collect();
        self.tell(Event::Page {
            number: self.look.sheets,
            folio,
            left: f64::from(origin.0 + margin) / PT,
            lines,
            marks,
            spills,
            extents,
        });
    }
}

struct Walk<'a> {
    tex: &'a Tex,
    hfuzz: i32,
    /// Boxes of no width hold things that claim no space, such as the line numbers of a
    /// review copy. They belong to no element and no line of text.
    overlaid: i32,
    lines: Vec<Line>,
    marks: Vec<Mark>,
    spills: Vec<Spill>,
    extents: BTreeMap<usize, [i64; 4]>,
    seen: HashSet<usize>,
}

/// A line as it is being read.
#[derive(Default)]
struct Reading {
    text: String,
    spot: Option<Spot>,
    element: Option<usize>,
    reach: Option<i64>,
}

impl Walk<'_> {
    fn word(&self, p: i32) -> crate::host::Word {
        self.tex.mem[p as usize]
    }
    fn size(&self, p: i32, which: i32) -> i64 {
        i64::from(self.word(p + which).int())
    }
    fn spot(&self, p: i32) -> Option<Spot> {
        let tag = self.tex.look.tags[p as usize];
        (tag > 0).then(|| self.tex.look.spots[tag as usize])
    }
    fn element(&self, p: i32) -> Option<usize> {
        self.spot(p).map(|s| s.element as usize).filter(|&e| e > 0)
    }

    fn touch(&mut self, element: Option<usize>, bounds: [i64; 4], solid: bool) {
        let mut id = element.unwrap_or(0);
        while id > 0 && (solid || self.overlaid == 0) {
            let [x0, y0, x1, y1] = bounds;
            let b = self.extents.entry(id).or_insert(bounds);
            *b = [b[0].min(x0), b[1].min(y0), b[2].max(x1), b[3].max(y1)];
            id = self.tex.look.elements.get(id - 1).map_or(0, |e| e.0);
        }
    }

    /// Glue as it was set in this box.
    fn glue(&self, p: i32, inside: i32) -> i64 {
        let spec = self.word(p + 1).lh();
        let kind = self.word(spec);
        let (sign, order) = (self.word(inside + 5).b0(), self.word(inside + 5).b1());
        let ratio = self.word(inside + 6).gr();
        let more = match sign {
            STRETCHING if kind.b0() == order => ratio * f64::from(self.word(spec + 2).int()),
            SHRINKING if kind.b1() == order => -ratio * f64::from(self.word(spec + 3).int()),
            _ => 0.0,
        };
        self.size(spec, 1) + more.round() as i64
    }

    fn a_box(&mut self, p: i32, x: i64, baseline: i64, line: Option<&mut Reading>) {
        let overlay = i32::from(self.size(p, 1) == 0);
        self.overlaid += overlay;
        if self.word(p).b0() == HLIST_NODE {
            self.across(p, x, baseline, if overlay == 0 { line } else { None });
        } else {
            self.down(p, x, baseline - self.size(p, 3));
        }
        self.overlaid -= overlay;
    }

    fn note(&mut self, p: i32, x: i64, y: i64) {
        let Some(id) = self.spot(p).map(|s| s.mark as usize).filter(|&m| m > 0) else { return };
        if self.seen.insert(id) {
            self.marks.push(Mark { id, x: x as f64 / PT, y: y as f64 / PT });
        }
    }

    fn across(&mut self, p: i32, x: i64, baseline: i64, line: Option<&mut Reading>) {
        let own = self.tex.look.tags[p as usize] == LINE;
        let mut fresh = Reading::default();
        let line = if own { Some(&mut fresh) } else { line };
        let (wide, deep, high) = (self.size(p, 1), self.size(p, 2), self.size(p, 3));

        // Drawings are made of PDF operators, which have no size. Their boxes do.
        let element = self.element(p);
        if !own && wide > 0 && element.is_some_and(|e| self.tex.look.elements.get(e - 1).is_some_and(|e| e.1)) {
            self.touch(element, [x, baseline - high, x + wide, baseline + deep], false);
        }

        let reach = self.contents(p, x, baseline, line);

        // TeX sets a line as tight as it goes and lets the rest stick out. Read that from
        // the page, not from the log, and trial boxes that were thrown away do not count.
        let over = reach - x - wide;
        let rigid = own || self.word(p + 5).b0() == SHRINKING;
        let out = rigid && self.word(p + 5).b1() == NORMAL && over > self.hfuzz.into() && over > 0;
        let excess = out.then_some(over as f64 / PT);
        let text = fresh.text.trim();
        if own && !text.is_empty() {
            let line = Line {
                text: text.into(),
                x: x as f64 / PT,
                y: baseline as f64 / PT,
                w: wide as f64 / PT,
                h: high as f64 / PT,
                d: deep as f64 / PT,
                reach: (fresh.reach.unwrap_or(reach) - x) as f64 / PT,
                last: fresh.reach.is_some(),
                tag: fresh.spot.map(|s| s.file),
                line: fresh.spot.map(|s| s.line),
                element: fresh.element,
                excess,
            };
            self.lines.push(line);
        } else if let Some(excess) = excess {
            self.spills.push(Spill { x: (x + wide) as f64 / PT, y: baseline as f64 / PT, excess, element });
        }
    }

    fn contents(&mut self, inside: i32, mut x: i64, baseline: i64, mut line: Option<&mut Reading>) -> i64 {
        let mut p = self.word(inside + LIST_OFFSET).rh();
        while p != 0 {
            let letter = p >= self.tex.hi_mem_min;
            let word = self.word(p);
            if letter || word.b0() == LIGATURE_NODE {
                let char = if letter { word } else { self.word(p + 1) };
                let (font, code) = (char.b0(), char.b1());
                let info = self.tex.font_info[(self.tex.char_base[font as usize] + code) as usize];
                let wide = i64::from(self.tex.char_wide(font, code));
                let measure = |base: i32, index: i32| i64::from(self.tex.font_info[(base + index) as usize].int());
                let high = measure(self.tex.height_base[font as usize], info.b1() / 16);
                let deep = measure(self.tex.depth_base[font as usize], info.b1() % 16);
                let spot = self.spot(p);
                let element = self.element(p).or(line.as_ref().and_then(|l| l.element));
                self.touch(element, [x, baseline - high, x + wide, baseline + deep], false);
                if let Some(line) = line.as_deref_mut() {
                    self.spell(p, &mut line.text);
                    line.spot = line.spot.or(spot);
                    line.element = line.element.or(element);
                }
                x += wide;
                p = word.rh();
                continue;
            }
            match word.b0() {
                GLUE_NODE => {
                    if let Some(line) = line.as_deref_mut().filter(|_| word.b1() == PAR_FILL_SKIP_CODE + 1) {
                        line.reach = Some(x);
                    }
                    let wide = self.glue(p, inside);
                    if let Some(line) = line.as_deref_mut() {
                        if wide as f64 > PT && !line.text.ends_with(' ') {
                            line.text.push(' ');
                        }
                    }
                    x += wide;
                }
                KERN_NODE | MATH_NODE => x += self.size(p, 1),
                HLIST_NODE | VLIST_NODE => {
                    let shift = self.size(p, 4);
                    self.a_box(p, x, baseline + shift, line.as_deref_mut());
                    x += self.size(p, 1);
                }
                RULE_NODE => {
                    let (wide, deep, high) = (self.size(p, 1), self.size(p, 2), self.size(p, 3));
                    if high > NULL_FLAG.into() && deep > NULL_FLAG.into() {
                        self.touch(self.element(p), [x, baseline - high, x + wide, baseline + deep], false);
                    }
                    x += wide;
                }
                WHATSIT_NODE => x += self.whatsit(p, x, baseline),
                _ => {}
            }
            p = word.rh();
        }
        x
    }

    /// Images take room, and so do forms. LaTeX puts images in boxes of no width too, but
    /// they do claim space.
    fn whatsit(&mut self, p: i32, x: i64, baseline: i64) -> i64 {
        self.note(p, x, baseline);
        match Node::from(self.word(p).b1()) {
            kind @ (Node::RefXimage | Node::RefXform) if self.word(p).b1() >= LTX_BASE => {
                let (wide, deep, high) = (self.size(p, 1), self.size(p, 2), self.size(p, 3));
                self.touch(self.element(p), [x, baseline - high, x + wide, baseline + deep], kind == Node::RefXimage);
                wide
            }
            _ => 0,
        }
    }

    fn down(&mut self, inside: i32, x: i64, mut y: i64) {
        let mut p = self.word(inside + LIST_OFFSET).rh();
        while p != 0 {
            let word = self.word(p);
            match word.b0() {
                HLIST_NODE | VLIST_NODE => {
                    y += self.size(p, 3);
                    self.a_box(p, x + self.size(p, 4), y, None);
                    y += self.size(p, 2);
                }
                GLUE_NODE => y += self.glue(p, inside),
                KERN_NODE => y += self.size(p, 1),
                RULE_NODE => {
                    let (wide, deep, high) = (self.size(p, 1), self.size(p, 2), self.size(p, 3));
                    if wide > NULL_FLAG.into() {
                        self.touch(self.element(p), [x, y, x + wide, y + high + deep], false);
                    }
                    y += high + deep;
                }
                WHATSIT_NODE => {
                    let sized = self.word(p).b1() >= LTX_BASE && self.word(p).b1() < LTX_BASE + 2;
                    if sized {
                        y += self.size(p, 3);
                    }
                    self.whatsit(p, x, y);
                    if sized {
                        y += self.size(p, 2);
                    }
                }
                _ => {}
            }
            p = word.rh();
        }
    }

    /// A letter as a person would type it. A ligature remembers what it was made from.
    fn spell(&self, p: i32, out: &mut String) {
        if p >= self.tex.hi_mem_min {
            let word = self.word(p);
            return out.extend(self.letter(word.b0(), word.b1()));
        }
        let mut parts = String::new();
        let mut q = self.word(p + 1).rh();
        while q != 0 {
            self.spell(q, &mut parts);
            q = self.word(q).rh();
        }
        if parts.is_empty() {
            let word = self.word(p + 1);
            return out.extend(self.letter(word.b0(), word.b1()));
        }
        out.push_str(match parts.as_str() {
            "``" => "\u{201C}",
            "''" => "\u{201D}",
            "--" => "\u{2013}",
            "---" => "\u{2014}",
            other => other,
        });
    }

    fn letter(&self, font: i32, code: i32) -> Option<char> {
        const T1: &str = "ĂĄĆČĎĚĘĞĹĽŁŃŇŊŐŔŘŚŠŞŤŢŰŮŸŹŽŻĲİđ§ăąćčďěęğĺľłńňŋőŕřśšşťţűůÿźžżĳ¡¿£\
                          ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖŒØÙÚÛÜÝÞẞàáâãäåæçèéêëìíîïðñòóôõöœøùúûüýþß";
        const T2A: &str = "ҐҒЂЋҺҖҘЉЇҚҠҜӔҢҤЅӨҪЎҮҰҲЏҸҶЄӘЊЁ№¤§ґғђћһҗҙљїқҡҝӕңҥѕөҫўүұҳџҹҷєәњё„«»\
                           АБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдежзийклмнопрстуфхцчшщъыьэюя";
        let code = code as u8;
        if code < 32 || code == 127 {
            return None;
        }
        if code < 128 {
            return Some(code.into());
        }
        let name = self.tex.hash[(FONT_ID_BASE + font - HASH_BASE) as usize].rh();
        let name = if name > 0 { self.tex.pool_bytes(name) } else { Vec::new() };
        let table = match name.split(|&b| b == b'/').next() {
            Some(b"T1") => T1,
            Some(b"T2A") => T2A,
            _ => return Some(code.into()),
        };
        table.chars().nth(usize::from(code) - 128)
    }
}

/// Optimal string alignment: letters changed, missing, added or swapped.
fn distance(a: &[u8], b: &[u8]) -> usize {
    let mut rows = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            rows[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let same = usize::from(a[i - 1] != b[j - 1]);
                let mut best = (rows[i - 1][j] + 1).min(rows[i][j - 1] + 1).min(rows[i - 1][j - 1] + same);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    best = best.min(rows[i - 2][j - 2] + 1);
                }
                best
            };
        }
    }
    rows[a.len()][b.len()]
}

#[test]
fn near_misses() {
    assert_eq!(distance(b"textbf", b"textfb"), 1);
    assert_eq!(distance(b"section", b"secton"), 1);
    assert_eq!(distance(b"abc", b"xyz"), 3);
}

pub(crate) const LOOK_INTS: [&str; 2] = [ELEMENT, MARK];
