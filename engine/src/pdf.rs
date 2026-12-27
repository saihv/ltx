//! What a document asks to have in its PDF, collected while TeX runs.
//!
//! TeX's side only ever sees object numbers. Pages are kept as TeX shipped them, and
//! `write.rs` turns them into PDF, several at once.

use serde::{Deserialize, Serialize};
use crate::host::NULL_FLAG;
use crate::primitives::Node;
use crate::tex::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Where {
    Origin,
    Page,
    Direct,
}

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Dest {
    Name(Vec<u8>),
    Number(i32),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Fit {
    Xyz(i32),
    R([i32; 3]),
    Bh,
    Bv,
    B,
    H,
    V,
    Page,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Action {
    User(Vec<u8>),
    GoTo { file: Option<Vec<u8>>, dest: Dest, new_window: Option<bool> },
    Page { file: Option<Vec<u8>>, page: i32, view: Vec<u8> },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Link {
    pub attr: Vec<u8>,
    pub action: Action,
    pub object: i32,
}

/// Something shipped: its bytes in DVI, and what it needs to be placed.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Page {
    pub dvi: Vec<u8>,
    /// Width and height of the paper, or of the box if this is a form.
    pub size: (i32, i32),
    /// Where TeX's (0, 0) is, from the top left.
    pub origin: (i32, i32),
    pub attr: Vec<u8>,
    pub resources: Vec<u8>,
    pub object: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Object {
    Plain(Vec<u8>),
    Stream { attr: Vec<u8>, data: Vec<u8> },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Form {
    pub page: Page,
    /// Width, depth and height, as in a box node.
    pub size: [i32; 3],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Image {
    pub file: Arc<[u8]>,
    pub size: [i32; 3],
    pub attr: Vec<u8>,
    pub page: i32,
    pub pages: i32,
    pub bounds: [i32; 4],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Outline {
    pub attr: Vec<u8>,
    pub action: Action,
    pub count: i32,
    pub title: Vec<u8>,
    pub object: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Stack {
    place: Where,
    page: bool,
    first: Vec<u8>,
    values: Vec<Vec<u8>>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Pdf {
    texts: Vec<u8>,
    spans: Vec<(u32, u32)>,
    pub last_object: i32,
    pub objects: BTreeMap<i32, Object>,
    pub pages: Vec<Arc<Page>>,
    page_objects: HashMap<i32, i32>,
    pub fonts: BTreeMap<i32, i32>,
    /// Fonts made from others: which, and how far their letters are spaced.
    pub aliases: HashMap<i32, (i32, i32)>,
    pub forms: BTreeMap<i32, Form>,
    pub images: BTreeMap<i32, Image>,
    pub links: Vec<Link>,
    pub dests: Vec<(Dest, Fit)>,
    pub outlines: Vec<Outline>,
    stacks: Vec<Stack>,
    pub info: Vec<u8>,
    pub catalog: Vec<u8>,
    pub names: Vec<u8>,
    pub trailer: Vec<u8>,
    pub open: Option<Action>,
    pub maps: Vec<(bool, Vec<u8>)>,
    pub included: BTreeMap<i32, BTreeSet<u8>>,
    pub unicode: HashMap<Vec<u8>, Vec<u8>>,
    /// Links begun and not ended: which, how deep in boxes, and their size as asked.
    pub open_links: Vec<(i32, i32, [i32; 3])>,
}

impl Pdf {
    pub fn keep(&mut self, text: Vec<u8>) -> i32 {
        if self.spans.last().is_some_and(|&(a, b)| self.texts[a as usize..b as usize] == text) {
            return self.spans.len() as i32 - 1; // the same colour again, most often
        }
        let start = self.texts.len() as u32;
        self.texts.extend(&text);
        self.spans.push((start, self.texts.len() as u32));
        self.spans.len() as i32 - 1
    }

    pub fn text(&self, i: i32) -> &[u8] {
        let (a, b) = self.spans[i as usize];
        &self.texts[a as usize..b as usize]
    }

    pub fn reserve(&mut self) -> i32 {
        self.last_object += 1;
        self.last_object
    }

    pub fn set(&mut self, n: i32, object: Object) {
        self.objects.insert(n, object);
    }

    pub fn font_object(&mut self, font: i32) -> i32 {
        if let Some(&n) = self.fonts.get(&font) {
            return n;
        }
        let n = self.reserve();
        self.fonts.insert(font, n);
        n
    }

    pub fn page_object(&mut self, page: i32) -> i32 {
        if let Some(&n) = self.page_objects.get(&page) {
            return n;
        }
        let n = self.reserve();
        self.page_objects.insert(page, n);
        n
    }

    pub fn new_stack(&mut self, page: bool, place: Where, first: Vec<u8>) -> i32 {
        self.main_stack();
        self.stacks.push(Stack { place, page, first, values: Vec::new() });
        self.stacks.len() as i32 - 1
    }

    /// Stack 0 is always there: the colour of the text.
    fn main_stack(&mut self) {
        if self.stacks.is_empty() {
            self.stacks.push(Stack {
                place: Where::Direct,
                page: true,
                first: b"0 g 0 G".to_vec(),
                values: Vec::new(),
            });
        }
    }

    /// Change a colour stack; the literal to write now, and where.
    fn colour(&mut self, stack: i32, action: i32, text: Vec<u8>) -> Option<(Vec<u8>, Where)> {
        self.main_stack();
        let stack = self.stacks.get_mut(stack as usize)?;
        match action {
            0 => {
                stack.values.pop();
                stack.values.push(text);
            }
            1 => stack.values.push(text),
            2 => {
                stack.values.pop();
            }
            _ => {}
        }
        Some((stack.values.last().unwrap_or(&stack.first).clone(), stack.place))
    }

    /// What a new page must begin with, for colours that were on when the last one ended.
    fn colours(&self) -> Vec<(Vec<u8>, Where)> {
        let on = self.stacks.iter().filter(|s| s.page && s.values.last().is_some_and(|v| *v != s.first));
        on.map(|s| (s.values.last().unwrap().clone(), s.place)).collect()
    }

    pub fn new_link(&mut self, link: Link) -> i32 {
        self.links.push(link);
        self.links.len() as i32 - 1
    }

    pub fn new_dest(&mut self, name: Dest, fit: Fit) -> i32 {
        self.dests.push((name, fit));
        self.dests.len() as i32 - 1
    }

    pub fn outline(&mut self, attr: Vec<u8>, action: Action, count: i32, title: Vec<u8>) {
        let object = self.reserve();
        self.outlines.push(Outline { attr, action, count, title, object });
    }

    pub fn add_info(&mut self, text: &[u8]) {
        self.info.extend(text);
        self.info.push(b'\n');
    }
    pub fn add_catalog(&mut self, text: &[u8]) {
        self.catalog.extend(text);
        self.catalog.push(b'\n');
    }
    pub fn add_names(&mut self, text: &[u8]) {
        self.names.extend(text);
        self.names.push(b'\n');
    }
    pub fn add_trailer(&mut self, text: &[u8]) {
        self.trailer.extend(text);
        self.trailer.push(b'\n');
    }
    pub fn open_action(&mut self, action: Action) {
        self.open = Some(action);
    }
    pub fn map_file(&mut self, name: Vec<u8>) {
        self.maps.push((true, name));
    }
    pub fn map_line(&mut self, line: Vec<u8>) {
        self.maps.push((false, line));
    }
    pub fn include_chars(&mut self, font: i32, chars: &[u8]) {
        self.included.entry(font).or_default().extend(chars);
    }
    pub fn glyph_to_unicode(&mut self, glyph: Vec<u8>, code: Vec<u8>) {
        self.unicode.insert(glyph, code);
    }
    pub fn alias(&mut self, new: i32, old: i32, spaced: i32) {
        self.aliases.insert(new, (old, spaced));
    }

    pub fn form_size(&self, n: i32) -> [i32; 3] {
        self.forms.get(&n).map_or([0; 3], |f| f.size)
    }
    pub fn image_size(&self, n: i32) -> [i32; 3] {
        self.images.get(&n).map_or([0; 3], |i| i.size)
    }
    pub fn image_box(&self, n: i32) -> Option<[i32; 4]> {
        self.images.get(&n).map(|i| i.bounds)
    }
    pub fn image_pages(&self, n: i32) -> i32 {
        self.images.get(&n).map_or(0, |i| i.pages)
    }

    pub fn new_image(
        &mut self,
        file: Arc<[u8]>,
        asked: [i32; 3],
        attr: Vec<u8>,
        page: i32,
        resolution: i32,
    ) -> Result<i32, String> {
        let found = crate::image::measure(&file, page, resolution)?;
        let (wide, high) = (found.bounds[2] - found.bounds[0], found.bounds[3] - found.bounds[1]);
        let scale = |a: i32, b: i32, c: i32| (i64::from(a) * i64::from(b) / i64::from(c.max(1))) as i32;
        let given = |i: usize| (asked[i] != NULL_FLAG).then_some(asked[i]);
        let total = given(2).map(|h| h + given(1).unwrap_or(0));
        let depth = given(1).unwrap_or(0);
        let size = match (given(0), total) {
            (None, None) => [wide, depth, high - depth],
            (Some(w), None) => [w, depth, scale(high, w, wide) - depth],
            (None, Some(h)) => [scale(wide, h, high), depth, h - depth],
            (Some(w), Some(h)) => [w, depth, h - depth],
        };
        let n = self.reserve();
        self.images.insert(n, Image { file, size, attr, page, pages: found.pages, bounds: found.bounds });
        Ok(n)
    }
}

impl Tex {
    /// Everything TeX has written for this page, and an empty buffer for the next.
    fn take_dvi(&mut self) -> Vec<u8> {
        let mut dvi = self.host.take_page();
        if self.dvi_limit == self.half_buf {
            dvi.extend(&self.dvi_buf[self.half_buf as usize..self.size.dvi_buf_size as usize]);
        }
        dvi.extend(&self.dvi_buf[..self.dvi_ptr as usize]);
        self.dvi_limit = self.size.dvi_buf_size;
        (self.dvi_ptr, self.dvi_offset, self.dvi_gone) = (0, 0, 0);
        dvi
    }

    /// Before a page: bring its colours over from the last.
    pub(crate) fn ltx_begin_page(&mut self, p: i32) {
        if self.looking {
            self.look_at_page(p);
        }
        for (text, place) in self.pdf.colours() {
            self.literal(text, place);
        }
        for (link, level, size) in self.pdf.open_links.clone() {
            self.emit_node(Node::StartLink, [link, 1, size[0], size[1], size[2], level, 0]);
        }
    }

    fn literal(&mut self, text: Vec<u8>, place: Where) {
        let text = self.pdf.keep(text);
        self.emit_node(Node::Literal, [text, place as i32, 0, 0, 0, 0, 0]);
    }

    pub(crate) fn change_colour(&mut self, text: i32, what: i32) {
        let text = self.pdf.text(text).to_vec();
        if let Some((text, place)) = self.pdf.colour(what >> 2, what & 3, text) {
            self.literal(text, place);
        }
    }

    /// A page has been shipped.
    pub(crate) fn ltx_ship_page(&mut self, p: i32) {
        let dvi = self.take_dvi();
        let origin = (self.pdf_dimen("pdfhorigin"), self.pdf_dimen("pdfvorigin"));
        let (mut wide, mut high) = self.page_size();
        let word = |t: &Tex, i: i32| t.mem[(p + i) as usize].int();
        if wide == 0 {
            wide = word(self, WIDTH_OFFSET) + 2 * (origin.0 + self.offset(H_OFFSET_CODE));
        }
        if high == 0 {
            high = word(self, HEIGHT_OFFSET) + word(self, DEPTH_OFFSET) + 2 * (origin.1 + self.offset(V_OFFSET_CODE));
        }
        let object = self.pdf.page_object(self.pdf.pages.len() as i32 + 1);
        let (attr, resources) = (self.pdf_toks(1), self.pdf_toks(2));
        self.pdf.pages.push(Arc::new(Page { dvi, size: (wide, high), origin, attr, resources, object }));
    }

    /// The end: write the PDF and say so.
    pub(crate) fn ltx_finish(&mut self) {
        if self.pdf.pages.is_empty() {
            return self.print_nl_text("No pages of output.");
        }
        let job = self.pool_bytes(self.job_name);
        let name = format!("{}.pdf", String::from_utf8_lossy(&job));
        let (bytes, troubles) = crate::write::pdf(self);
        for trouble in troubles {
            self.print_nl_text(&format!("Warning: {trouble}."));
        }
        self.host.save(&name, &bytes);
        let (pages, s) = (self.pdf.pages.len(), if self.pdf.pages.len() == 1 { "" } else { "s" });
        self.print_nl_text(&format!("Output written on {name} ({pages} page{s}, {} bytes).", bytes.len()));
    }

    pub(crate) fn offset(&self, code: i32) -> i32 {
        self.eqtb[(DIMEN_BASE + code - ACTIVE_BASE) as usize].int()
    }

    /// Typeset a box as a form, to be placed any number of times.
    pub(crate) fn ship_form(&mut self, p: i32, attr: Vec<u8>, resources: Vec<u8>) -> i32 {
        let part = |t: &Tex, i: i32| t.mem[(p + i) as usize].int();
        let size = [part(self, WIDTH_OFFSET), part(self, DEPTH_OFFSET), part(self, HEIGHT_OFFSET)];
        let kept = (self.dvi_h, self.dvi_v, self.cur_h, self.cur_v, self.dvi_f, self.cur_s, self.temp_ptr);
        (self.dvi_h, self.dvi_v, self.cur_h, self.cur_v) = (0, 0, 0, size[2]);
        (self.dvi_f, self.cur_s, self.temp_ptr) = (0, -1, p);
        if self.mem[p as usize].b0() == VLIST_NODE {
            self.vlist_out();
        } else {
            self.hlist_out();
        }
        let dvi = self.take_dvi();
        (self.dvi_h, self.dvi_v, self.cur_h, self.cur_v, self.dvi_f, self.cur_s, self.temp_ptr) = kept;
        self.flush_node_list(p);
        let object = self.pdf.reserve();
        let page = Page { dvi, size: (size[0], size[1] + size[2]), origin: (0, 0), attr, resources, object };
        self.pdf.forms.insert(object, Form { page, size });
        object
    }
}
