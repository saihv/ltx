//! The primitives that pdfTeX added and LaTeX relies on.
//!
//! Written from their documented behaviour, not from pdfTeX's source. `ltx.ch` calls
//! in here from each place where Knuth's program must know of them.

use crate::host::*;
use crate::look::LOOK_INTS;
use crate::pdf::{Action, Dest, Fit, Link, Object, Where};
use crate::tex::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

macro_rules! primitives {
    ($($name:ident $text:literal $command:ident,)*) => {
        /// Every primitive of ours that carries a modifier, numbered from `LTX_BASE`.
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[repr(i32)]
        #[allow(clippy::upper_case_acronyms)]
        #[allow(dead_code, clippy::enum_variant_names)] // the first only sets where they begin
        enum P { Before = LTX_BASE - 1, $($name),* }
        const LIST: &[(P, &str, i32)] = &[$((P::$name, $text, $command)),*];
    };
}

primitives! {
    Expanded "expanded" CONVERT,
    Primitive "pdfprimitive" CONVERT,
    Look "ltxlook" CONVERT,
    StrCmp "pdfstrcmp" CONVERT,
    Revision "pdftexrevision" CONVERT,
    Banner "pdftexbanner" CONVERT,
    FontName "pdffontname" CONVERT,
    FontObjNum "pdffontobjnum" CONVERT,
    FontSize "pdffontsize" CONVERT,
    PageRef "pdfpageref" CONVERT,
    XformName "pdfxformname" CONVERT,
    EscapeString "pdfescapestring" CONVERT,
    EscapeName "pdfescapename" CONVERT,
    EscapeHex "pdfescapehex" CONVERT,
    UnescapeHex "pdfunescapehex" CONVERT,
    CreationDate "pdfcreationdate" CONVERT,
    FileModDate "pdffilemoddate" CONVERT,
    FileSize "pdffilesize" CONVERT,
    MdFiveSum "pdfmdfivesum" CONVERT,
    FileDump "pdffiledump" CONVERT,
    Match "pdfmatch" CONVERT,
    LastMatch "pdflastmatch" CONVERT,
    UniformDeviate "pdfuniformdeviate" CONVERT,
    NormalDeviate "pdfnormaldeviate" CONVERT,
    InsertHt "pdfinsertht" CONVERT,
    XimageBbox "pdfximagebbox" CONVERT,
    ColorStackInit "pdfcolorstackinit" CONVERT,
    LeftMarginKern "leftmarginkern" CONVERT,
    RightMarginKern "rightmarginkern" CONVERT,

    Version "pdftexversion" LAST_ITEM,
    LastObj "pdflastobj" LAST_ITEM,
    LastXform "pdflastxform" LAST_ITEM,
    LastXimage "pdflastximage" LAST_ITEM,
    LastXimagePages "pdflastximagepages" LAST_ITEM,
    LastXimageColorDepth "pdflastximagecolordepth" LAST_ITEM,
    LastAnnot "pdflastannot" LAST_ITEM,
    LastLink "pdflastlink" LAST_ITEM,
    LastXpos "pdflastxpos" LAST_ITEM,
    LastYpos "pdflastypos" LAST_ITEM,
    RetVal "pdfretval" LAST_ITEM,
    ElapsedTime "pdfelapsedtime" LAST_ITEM,
    ShellEscape "pdfshellescape" LAST_ITEM,
    RandomSeed "pdfrandomseed" LAST_ITEM,

    LpCode "lpcode" ASSIGN_FONT_INT,
    RpCode "rpcode" ASSIGN_FONT_INT,
    EfCode "efcode" ASSIGN_FONT_INT,
    TagCode "tagcode" ASSIGN_FONT_INT,
    KnbsCode "knbscode" ASSIGN_FONT_INT,
    StbsCode "stbscode" ASSIGN_FONT_INT,
    ShbsCode "shbscode" ASSIGN_FONT_INT,
    KnbcCode "knbccode" ASSIGN_FONT_INT,
    KnacCode "knaccode" ASSIGN_FONT_INT,

    Literal "pdfliteral" EXTENSION,
    ColorStack "pdfcolorstack" EXTENSION,
    SetMatrix "pdfsetmatrix" EXTENSION,
    Save "pdfsave" EXTENSION,
    Restore "pdfrestore" EXTENSION,
    Obj "pdfobj" EXTENSION,
    RefObj "pdfrefobj" EXTENSION,
    Xform "pdfxform" EXTENSION,
    RefXform "pdfrefxform" EXTENSION,
    Ximage "pdfximage" EXTENSION,
    RefXimage "pdfrefximage" EXTENSION,
    Annot "pdfannot" EXTENSION,
    StartLink "pdfstartlink" EXTENSION,
    EndLink "pdfendlink" EXTENSION,
    Outline "pdfoutline" EXTENSION,
    DestP "pdfdest" EXTENSION,
    Thread "pdfthread" EXTENSION,
    StartThread "pdfstartthread" EXTENSION,
    EndThread "pdfendthread" EXTENSION,
    SavePos "pdfsavepos" EXTENSION,
    SnapRefPoint "pdfsnaprefpoint" EXTENSION,
    SnapY "pdfsnapy" EXTENSION,
    SnapYComp "pdfsnapycomp" EXTENSION,
    Info "pdfinfo" EXTENSION,
    Catalog "pdfcatalog" EXTENSION,
    Names "pdfnames" EXTENSION,
    Trailer "pdftrailer" EXTENSION,
    TrailerId "pdftrailerid" EXTENSION,
    FontAttr "pdffontattr" EXTENSION,
    FontExpand "pdffontexpand" EXTENSION,
    MapFile "pdfmapfile" EXTENSION,
    MapLine "pdfmapline" EXTENSION,
    IncludeChars "pdfincludechars" EXTENSION,
    GlyphToUnicode "pdfglyphtounicode" EXTENSION,
    NoBuiltinToUnicode "pdfnobuiltintounicode" EXTENSION,
    NoLigatures "pdfnoligatures" EXTENSION,
    CopyFont "pdfcopyfont" DEF_FONT,
    LetterspaceFont "letterspacefont" DEF_FONT,
    ResetTimer "pdfresettimer" EXTENSION,
    SetRandomSeed "pdfsetrandomseed" EXTENSION,
    InterwordSpaceOn "pdfinterwordspaceon" EXTENSION,
    InterwordSpaceOff "pdfinterwordspaceoff" EXTENSION,
    FakeSpace "pdffakespace" EXTENSION,
    SpaceFont "pdfspacefont" EXTENSION,
    RunningLinkOff "pdfrunninglinkoff" EXTENSION,
    RunningLinkOn "pdfrunninglinkon" EXTENSION,
}

/// Integer parameters, in `eqtb` from `INT_BASE + LTX_INT_PARS`, with their first values.
pub const INTS: &[(&str, i32)] = &[
    ("pdfoutput", 0),
    ("pdfcompresslevel", 9),
    ("pdfobjcompresslevel", 0),
    ("pdfdecimaldigits", 4),
    ("pdfmovechars", 0),
    ("pdfimageresolution", 72),
    ("pdfpkresolution", 0),
    ("pdfuniqueresname", 0),
    ("pdfoptionalwaysusepdfpagebox", 0),
    ("pdfoptionpdfinclusionerrorlevel", 0),
    ("pdfmajorversion", 1),
    ("pdfminorversion", 5),
    ("pdfforcepagebox", 0),
    ("pdfpagebox", 0),
    ("pdfinclusionerrorlevel", 0),
    ("pdfgamma", 1000),
    ("pdfimagegamma", 2200),
    ("pdfimagehicolor", 1),
    ("pdfimageapplygamma", 0),
    ("pdfadjustspacing", 0),
    ("pdfprotrudechars", 0),
    ("pdftracingfonts", 0),
    ("pdfadjustinterwordglue", 0),
    ("pdfprependkern", 0),
    ("pdfappendkern", 0),
    ("pdfgentounicode", 0),
    ("pdfdraftmode", 0),
    ("pdfinclusioncopyfonts", 0),
    ("pdfsuppresswarningdupdest", 0),
    ("pdfsuppresswarningdupmap", 0),
    ("pdfsuppresswarningpagegroup", 0),
    ("pdfinfoomitdate", 0),
    ("pdfsuppressptexinfo", 0),
    ("pdfomitcharset", 0),
    ("pdfomitinfodict", 0),
    ("pdfomitprocset", 0),
    ("pdfptexuseunderscore", 0),
    ("synctex", 0),
    ("tracingstacklevels", 0),
    ("showstream", -1),
    ("partokencontext", 0),
    ("ignoreprimitiveerror", 0),
    (LOOK_INTS[0], 0),
    (LOOK_INTS[1], 0),
];

/// Dimension parameters, in `eqtb` from `DIMEN_BASE + LTX_DIMEN_PARS`.
pub const DIMENS: &[(&str, i32)] = &[
    ("pdfhorigin", INCH),
    ("pdfvorigin", INCH),
    ("pdfpagewidth", 0),
    ("pdfpageheight", 0),
    ("pdflinkmargin", 65536),
    ("pdfdestmargin", 0),
    ("pdfthreadmargin", 0),
    ("pdffirstlineheight", IGNORED),
    ("pdflastlinedepth", IGNORED),
    ("pdfeachlineheight", IGNORED),
    ("pdfeachlinedepth", IGNORED),
    ("pdfignoreddimen", IGNORED),
    ("pdfpxdimen", 65782),
];
pub const INCH: i32 = 4736286;
const IGNORED: i32 = -65536000;

const TOKS: &[&str] = &["pdfpagesattr", "pdfpageattr", "pdfpageresources", "pdfpkmode"];
const IFS: &[(i32, &str)] = &[(21, "ifincsname"), (22, "ifpdfabsnum"), (23, "ifpdfabsdim"), (24, "ifpdfprimitive")];

/// What a whatsit of ours is. The first two take room on the page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum Node {
    RefXform = LTX_BASE,
    RefXimage,
    Literal,
    ColorStack,
    SetMatrix,
    Save,
    Restore,
    RefObj,
    Annot,
    StartLink,
    EndLink,
    Dest,
    SavePos,
    Line,
    Nothing,
}

impl Node {
    pub fn from(subtype: i32) -> Node {
        use Node::*;
        [
            RefXform, RefXimage, Literal, ColorStack, SetMatrix, Save, Restore, RefObj, Annot, StartLink, EndLink,
            Dest, SavePos, Line, Nothing,
        ]
        .into_iter()
        .find(|n| *n as i32 == subtype)
        .unwrap_or(Nothing)
    }
}

/// The opcode, free in DVI, that brings one of our whatsits to the page.
pub const DVI_NODE: i32 = 250;

/// What a font has beyond Knuth's tables.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct FontExtra {
    /// Codes for each character: protrusion left and right, expansion, tags, kerns.
    pub codes: [Vec<i32>; 9],
    pub stretch: i32,
    pub shrink: i32,
    pub step: i32,
    pub auto: bool,
    pub attr: Vec<u8>,
    /// Wider and narrower versions made of this font: by how much, and which font.
    pub made: Vec<(i32, i32)>,
    /// If this is one of those, of which font, and by how much.
    pub from: i32,
    pub by: i32,
    /// The space around each letter, in thousandths of a quad.
    pub spaced: i32,
}

/// The place of `\tagcode` among them. It is kept in the metrics.
const TAGS: usize = 3;

impl FontExtra {
    #[inline]
    pub fn spreads(&self) -> bool {
        self.stretch > 0 || self.shrink > 0
    }
}

/// A few values kept by key; the last put in a place wins.
#[derive(Clone)]
pub struct Kept([(i32, [i32; 2]); 64]);

impl Default for Kept {
    fn default() -> Self {
        Kept([(-1, [0; 2]); 64])
    }
}

impl Kept {
    pub fn clear(&mut self) {
        *self = Kept::default();
    }
    #[inline]
    pub fn get(&self, key: i32) -> Option<[i32; 2]> {
        let (k, value) = self.0[key as usize % 64];
        (k == key).then_some(value)
    }
    pub fn put(&mut self, key: i32, value: [i32; 2]) {
        self.0[key as usize % 64] = (key, value);
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
struct Meaning {
    command: i32,
    modifier: i32,
    /// A control sequence that keeps this meaning whatever happens to the name.
    fixed: i32,
}

/// State of these primitives that is not in Knuth's tables.
#[derive(Clone, Serialize, Deserialize)]
pub struct Extra {
    meanings: HashMap<Vec<u8>, Meaning>,
    pub fonts: Vec<FontExtra>,
    matched: Vec<Option<(usize, Vec<u8>)>>,
    seed: i32,
    random: u64,
    #[serde(skip, default = "std::time::Instant::now")]
    timer: std::time::Instant,
    pub last_x: i32,
    pub last_y: i32,
    last_obj: i32,
    last_xform: i32,
    last_ximage: i32,
    last_annot: i32,
    last_link: i32,
    ret_val: i32,
    pub lines: crate::margins::Lines,
}

impl Default for Extra {
    fn default() -> Self {
        Extra {
            meanings: HashMap::new(),
            fonts: Vec::new(),
            matched: Vec::new(),
            seed: 0,
            random: 0x2545_F491_4F6C_DD1D,
            timer: std::time::Instant::now(),
            last_x: 0,
            last_y: 0,
            last_obj: 0,
            last_xform: 0,
            last_ximage: 0,
            last_annot: 0,
            last_link: 0,
            ret_val: 0,
            lines: Default::default(),
        }
    }
}

impl Extra {
    pub fn font(&mut self, font: i32) -> &mut FontExtra {
        let font = font as usize;
        if self.fonts.len() <= font {
            self.fonts.resize(font + 1, FontExtra::default());
        }
        &mut self.fonts[font]
    }

    fn default_code(which: usize) -> i32 {
        if which == 2 {
            1000
        } else {
            0
        }
    }
}

impl Tex {
    // --- Setting up

    pub(crate) fn ltx_primitives(&mut self) {
        for &(modifier, name, command) in LIST {
            self.define(name, command, modifier as i32);
        }
        for (i, &(name, value)) in INTS.iter().enumerate() {
            let at = INT_BASE + LTX_INT_PARS + i as i32;
            self.define(name, ASSIGN_INT, at);
            if name == "pdfminorversion" {
                self.define("pdfoptionpdfminorversion", ASSIGN_INT, at); // its old name
            }
            self.eqtb[(at - ACTIVE_BASE) as usize].set_int(value);
        }
        for (i, &(name, value)) in DIMENS.iter().enumerate() {
            let at = DIMEN_BASE + LTX_DIMEN_PARS + i as i32;
            self.define(name, ASSIGN_DIMEN, at);
            self.eqtb[(at - ACTIVE_BASE) as usize].set_int(value);
        }
        for (i, name) in TOKS.iter().enumerate() {
            self.define(name, ASSIGN_TOKS, LTX_TOKS_BASE + i as i32);
        }
        for &(code, name) in IFS {
            self.define(name, IF_TEST, code);
        }
        self.define("quitvmode", START_PAR, 2);

        for cs in HASH_BASE..UNDEFINED_CONTROL_SEQUENCE {
            let text = self.hash[(cs - HASH_BASE) as usize].rh();
            let meaning = self.eqtb[(cs - ACTIVE_BASE) as usize];
            if text > 0 && meaning.b0() != UNDEFINED_CS {
                let name = self.pool_bytes(text);
                self.extra.meanings.insert(name, Meaning { command: meaning.b0(), modifier: meaning.rh(), fixed: 0 });
            }
        }
    }

    fn define(&mut self, name: &str, command: i32, modifier: i32) {
        let name = self.intern(name.as_bytes());
        self.primitive(name, command, modifier);
    }

    // --- Strings and tokens

    /// Bytes as a new string in TeX's pool.
    pub(crate) fn intern(&mut self, bytes: &[u8]) -> i32 {
        for &b in bytes {
            self.str_pool[self.pool_ptr as usize] = b;
            self.pool_ptr += 1;
        }
        self.make_string()
    }

    pub(crate) fn pool_bytes(&self, s: i32) -> Vec<u8> {
        let (from, to) = (self.str_start[s as usize] as usize, self.str_start[s as usize + 1] as usize);
        self.str_pool[from..to].to_vec()
    }

    fn append(&mut self, tail: &mut i32, token: i32) {
        let q = self.get_avail();
        self.mem[*tail as usize].set_rh(q);
        self.mem[q as usize].set_lh(token);
        *tail = q;
    }

    /// Put text into the input, as the result of an expansion.
    fn insert_text(&mut self, text: &[u8]) {
        let head = self.size.mem_top - 3;
        self.mem[head as usize].set_rh(0);
        let mut tail = head;
        for &b in text {
            self.append(&mut tail, if b == b' ' { SPACE_TOKEN } else { OTHER_TOKEN + i32::from(b) });
        }
        let list = self.mem[head as usize].rh();
        self.begin_token_list(list, INSERTED);
    }

    /// `{...}` as a token list with a reference count, leaving no trace on the scanner.
    fn scan_list(&mut self, expand: bool) -> i32 {
        let kept = (self.scanner_status, self.warning_index, self.def_ref);
        self.warning_index = self.cur_cs;
        self.scan_toks(false, expand);
        let list = self.def_ref;
        (self.scanner_status, self.warning_index, self.def_ref) = kept;
        list
    }

    /// Run something that prints, and keep what it prints.
    pub(crate) fn printed(&mut self, print: impl FnOnce(&mut Self)) -> Vec<u8> {
        let (selector, start) = (self.selector, self.pool_ptr);
        self.selector = NEW_STRING;
        print(self);
        self.selector = selector;
        let text = self.str_pool[start as usize..self.pool_ptr as usize].to_vec();
        self.pool_ptr = start;
        text
    }

    pub(crate) fn list_text(&mut self, list: i32) -> Vec<u8> {
        // Most lists are plain characters, and need not go through the printer.
        let mut text = Vec::new();
        let mut p = if list == 0 { 0 } else { self.mem[list as usize].rh() };
        while p != 0 {
            let token = self.mem[p as usize].lh();
            let (command, char) = (token / 256, token % 256);
            if token >= CS_TOKEN_FLAG || command == MAC_PARAM || command == OUT_PARAM || command == MATCH {
                return self.printed(|t| t.token_show(list));
            }
            text.push(char as u8);
            p = self.mem[p as usize].rh();
        }
        text
    }

    /// `{...}`, expanded, as bytes.
    fn scan_text(&mut self) -> Vec<u8> {
        let list = self.scan_list(true);
        let text = self.list_text(list);
        self.flush_list(list);
        text
    }

    fn scan_name(&mut self) -> String {
        let name = String::from_utf8_lossy(&self.scan_text()).into_owned();
        name.trim_matches('"').to_string()
    }

    fn keyword(&mut self, word: &str) -> bool {
        let head = self.size.mem_top - 13;
        self.mem[head as usize].set_rh(0);
        let mut tail = head;
        let mut rest = word.bytes().peekable();
        while let Some(&b) = rest.peek() {
            self.get_x_token();
            let b = i32::from(b);
            if self.cur_cs == 0 && (self.cur_chr == b || self.cur_chr == b - 32) {
                let token = self.cur_tok;
                self.append(&mut tail, token);
                rest.next();
            } else if self.cur_cmd != SPACER || tail != head {
                self.back_input();
                if tail != head {
                    let list = self.mem[head as usize].rh();
                    self.begin_token_list(list, BACKED_UP);
                }
                return false;
            }
        }
        let list = self.mem[head as usize].rh();
        self.flush_list(list);
        true
    }

    fn int(&mut self) -> i32 {
        self.scan_int();
        self.cur_val
    }

    fn font(&mut self) -> i32 {
        self.scan_font_ident();
        self.cur_val
    }

    /// `width ... height ... depth ...`, each optional, in the order of a box node.
    fn rule(&mut self) -> [i32; 3] {
        let mut size = [NULL_FLAG; 3];
        loop {
            let which = if self.keyword("width") {
                0
            } else if self.keyword("height") {
                2
            } else if self.keyword("depth") {
                1
            } else {
                return size;
            };
            self.scan_dimen(false, false, false);
            size[which] = self.cur_val;
        }
    }

    fn any_token(&mut self) {
        let status = std::mem::replace(&mut self.scanner_status, NORMAL);
        self.get_token();
        self.scanner_status = status;
    }

    fn complain(&mut self, message: &str) {
        self.print_nl_text("! ");
        self.print_text(message);
        self.help_ptr = 0;
        self.error();
    }

    pub(crate) fn print_text(&mut self, text: &str) {
        text.bytes().for_each(|b| self.print(b.into()));
    }

    pub(crate) fn print_nl_text(&mut self, text: &str) {
        let empty = self.empty();
        self.print_nl(empty);
        self.print_text(text);
    }

    /// The number of the empty string.
    fn empty(&self) -> i32 {
        256 + POOL.iter().position(|s| s.is_empty()).unwrap() as i32
    }

    // --- Printing their names

    pub(crate) fn ltx_print(&mut self, command: i32, modifier: i32) {
        let from = |list: &'static [(&'static str, i32)], base: i32| list.get((modifier - base) as usize).map(|x| x.0);
        let name = match command {
            ASSIGN_INT => from(INTS, INT_BASE + LTX_INT_PARS),
            ASSIGN_DIMEN => from(DIMENS, DIMEN_BASE + LTX_DIMEN_PARS),
            ASSIGN_TOKS => TOKS.get((modifier - LTX_TOKS_BASE) as usize).copied(),
            IF_TEST => IFS.iter().find(|x| x.0 == modifier).map(|x| x.1),
            _ => LIST.get((modifier - LTX_BASE) as usize).map(|x| x.1),
        };
        let empty = self.empty();
        self.print_esc(empty);
        self.print_text(name.unwrap_or("unknown"));
    }

    // --- Expandable commands

    pub(crate) fn ltx_convert(&mut self, code: i32) {
        let Some(&(which, ..)) = LIST.get((code - LTX_BASE) as usize) else { return };
        let text: Vec<u8> = match which {
            P::Expanded => {
                let list = self.scan_list(true);
                let body = self.mem[list as usize].rh();
                self.free_avail_node(list);
                return self.begin_token_list(body, INSERTED);
            }
            P::Primitive => return self.fixed_meaning(),
            P::Look => {
                let (what, detail) = (self.scan_text(), self.scan_text());
                return self.hear(&String::from_utf8_lossy(&what), &String::from_utf8_lossy(&detail));
            }
            P::StrCmp => {
                let (a, b) = (self.scan_text(), self.scan_text());
                (a.cmp(&b) as i32).to_string().into()
            }
            P::Revision => "27".into(),
            P::Banner => "This is pdfTeX, Version 3.141592653-2.6-1.40.27 (ltx)".into(),
            P::FontName | P::FontObjNum => {
                let f = self.font();
                self.pdf.font_object(f).to_string().into()
            }
            P::FontSize => {
                let f = self.font();
                let size = self.font_size[f as usize];
                self.printed(|t| {
                    t.print_scaled(size);
                    t.print_text("pt");
                })
            }
            P::PageRef => {
                let n = self.int();
                self.pdf.page_object(n).to_string().into()
            }
            P::XformName => self.int().to_string().into(),
            P::EscapeString => {
                let text = self.scan_text();
                escape(
                    &text,
                    |b| !(33..=126).contains(&b),
                    |b| matches!(b, b'(' | b')' | b'\\').then(|| vec![b'\\', b]),
                    |b| format!("\\{b:03o}"),
                )
            }
            P::EscapeName => {
                let text = self.scan_text();
                let odd = |b: u8| !(33..=126).contains(&b) || b"#%()/<>[]{}".contains(&b);
                escape(&text, odd, |_| None, |b| format!("#{b:02X}"))
            }
            P::EscapeHex => self.scan_text().iter().flat_map(|b| format!("{b:02X}").into_bytes()).collect(),
            P::UnescapeHex => {
                let digits: Vec<u8> =
                    self.scan_text().iter().filter_map(|&b| (b as char).to_digit(16)).map(|d| d as u8).collect();
                digits.chunks(2).map(|d| d[0] << 4 | d.get(1).unwrap_or(&0)).collect()
            }
            P::CreationDate => self.host.date(None).into(),
            P::FileModDate => {
                let name = self.scan_name();
                self.host.modified(&name).into()
            }
            P::FileSize => {
                let name = self.scan_name();
                self.host.bytes_of(&name).map_or(Vec::new(), |b| b.len().to_string().into())
            }
            P::MdFiveSum => {
                let bytes = if self.keyword("file") {
                    let name = self.scan_name();
                    self.host.bytes_of(&name).map(|b| b.to_vec())
                } else {
                    Some(self.scan_text())
                };
                bytes.map_or(Vec::new(), |b| crate::md5::hex(&b).into())
            }
            P::FileDump => {
                let offset = if self.keyword("offset") { self.int().max(0) as usize } else { 0 };
                let length = if self.keyword("length") { self.int().max(0) as usize } else { 0 };
                let name = self.scan_name();
                let bytes = self.host.bytes_of(&name).unwrap_or_default();
                bytes.iter().skip(offset).take(length).flat_map(|b| format!("{b:02X}").into_bytes()).collect()
            }
            P::Match => self.find_match(),
            P::LastMatch => {
                let n = self.int().max(0) as usize;
                match self.extra.matched.get(n) {
                    Some(Some((at, text))) => [at.to_string().as_bytes(), b"->", text].concat(),
                    _ => "-1->".into(),
                }
            }
            P::UniformDeviate => {
                let n = self.int();
                self.uniform(n).to_string().into()
            }
            P::NormalDeviate => {
                let (u, v) = (self.fraction().max(1e-12), self.fraction());
                (((-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos() * 65536.0) as i32).to_string().into()
            }
            P::InsertHt => {
                let class = self.int();
                let height = self.insert_height(class);
                self.printed(|t| {
                    t.print_scaled(height);
                    t.print_text("pt");
                })
            }
            P::XimageBbox => {
                let (image, side) = (self.int(), self.int());
                let value = self.pdf.image_box(image).map_or(0, |b| b[(side - 1).clamp(0, 3) as usize]);
                self.printed(|t| {
                    t.print_scaled(value);
                    t.print_text("pt");
                })
            }
            P::ColorStackInit => {
                let page = self.keyword("page");
                let mode = self.literal_place();
                let text = self.scan_text();
                self.pdf.new_stack(page, mode, text).to_string().into()
            }
            P::LeftMarginKern | P::RightMarginKern => {
                let n = self.int();
                let kern = self.margin_kern(n, which == P::LeftMarginKern);
                self.printed(|t| {
                    t.print_scaled(kern);
                    t.print_text("pt");
                })
            }
            _ => return,
        };
        self.insert_text(&text);
    }

    fn free_avail_node(&mut self, p: i32) {
        self.mem[p as usize].set_rh(0);
        self.flush_list(p);
    }

    /// `\pdfprimitive\name`: what the name meant at the beginning.
    fn fixed_meaning(&mut self) {
        self.any_token();
        let Some(name) = self.name_of(self.cur_cs) else { return self.back_input() };
        let Some(&meaning) = self.extra.meanings.get(&name) else { return self.back_input() };
        let mut cs = meaning.fixed;
        if cs == 0 {
            let hidden = [b"\x01", &name[..]].concat();
            let first = self.first as usize;
            for (to, &from) in self.buffer[first..].iter_mut().zip(&hidden) {
                *to = from;
            }
            let new = std::mem::replace(&mut self.no_new_control_sequence, false);
            cs = self.id_lookup(first as i32, hidden.len() as i32);
            self.no_new_control_sequence = new;
            let word = &mut self.eqtb[(cs - ACTIVE_BASE) as usize];
            word.set_b0(meaning.command);
            word.set_b1(LEVEL_ONE);
            word.set_rh(meaning.modifier);
            let text = self.intern(&name); // so that it prints as itself
            self.hash[(cs - HASH_BASE) as usize].set_rh(text);
            self.extra.meanings.get_mut(&name).unwrap().fixed = cs;
        }
        self.cur_tok = CS_TOKEN_FLAG + cs;
        self.back_input();
    }

    fn name_of(&self, cs: i32) -> Option<Vec<u8>> {
        (cs >= HASH_BASE).then(|| self.pool_bytes(self.hash[(cs - HASH_BASE) as usize].rh()))
    }

    fn find_match(&mut self) -> Vec<u8> {
        let fold = self.keyword("icase");
        if self.keyword("subcount") {
            self.int();
        }
        let widen = |b: Vec<u8>| b.into_iter().map(char::from).collect::<String>();
        let (pattern, text) = (widen(self.scan_text()), widen(self.scan_text()));
        let narrow = |s: &str| s.chars().map(|c| c as u8).collect::<Vec<_>>();
        let Ok(pattern) = regex_lite::RegexBuilder::new(&pattern).case_insensitive(fold).build() else {
            return "-1".into();
        };
        let Some(found) = pattern.captures(&text) else {
            self.extra.matched.clear();
            return "0".into();
        };
        let place = |m: regex_lite::Match| (text[..m.start()].chars().count(), narrow(m.as_str()));
        self.extra.matched = found.iter().map(|m| m.map(place)).collect();
        "1".into()
    }

    fn fraction(&mut self) -> f64 {
        // xorshift64*
        let x = &mut self.extra.random;
        *x ^= *x >> 12;
        *x ^= *x << 25;
        *x ^= *x >> 27;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn uniform(&mut self, n: i32) -> i32 {
        (self.fraction() * f64::from(n)) as i32
    }

    fn insert_height(&self, class: i32) -> i32 {
        let head = self.size.mem_top;
        let mut p = self.mem[head as usize].rh();
        while p != head {
            if self.mem[p as usize].b1() == class {
                return self.mem[p as usize + 3].int();
            }
            p = self.mem[p as usize].rh();
        }
        0
    }

    // --- Quantities

    pub(crate) fn ltx_last_item(&mut self, code: i32) {
        let x = &self.extra;
        self.cur_val = match LIST[(code - LTX_BASE) as usize].0 {
            P::Version => 140,
            P::LastObj => x.last_obj,
            P::LastXform => x.last_xform,
            P::LastXimage => x.last_ximage,
            P::LastXimagePages => self.pdf.image_pages(x.last_ximage),
            P::LastXimageColorDepth => 8,
            P::LastAnnot => x.last_annot,
            P::LastLink => x.last_link,
            P::LastXpos => x.last_x,
            P::LastYpos => x.last_y,
            P::RetVal => x.ret_val,
            P::ElapsedTime => (x.timer.elapsed().as_secs_f64() * 65536.0).min(f64::from(INFINITY)) as i32,
            P::RandomSeed => x.seed,
            // Restricted, and the list of what may run is empty. LaTeX then still uses
            // figures that were converted for it.
            P::ShellEscape => 2,
            _ => 0, // no commands can be run from here, ever
        };
        self.cur_val_level = INT_VAL;
    }

    fn code_place(&mut self) -> (i32, i32) {
        let font = self.font();
        self.scan_char_num();
        (font, self.cur_val)
    }

    pub(crate) fn ltx_font_int(&mut self, code: i32) {
        // The caller has read the font already.
        let font = self.cur_val;
        self.scan_char_num();
        let which = (code - P::LpCode as i32) as usize;
        self.cur_val = self.font_code(which, font, self.cur_val);
        self.cur_val_level = INT_VAL;
    }

    #[inline]
    pub(crate) fn font_code(&self, which: usize, font: i32, char: i32) -> i32 {
        if which == TAGS {
            // Ligatures and kerns, a larger version, or one built from pieces.
            let word = |c: i32| self.font_info[(self.char_base[font as usize] + c) as usize];
            let there = (self.font_bc[font as usize].into()..=self.font_ec[font as usize].into()).contains(&char);
            return if there && word(char).b0() > 0 { [0, 1, 2, 4][word(char).b2() as usize % 4] } else { -1 };
        }
        let codes = self.extra.fonts.get(font as usize).map(|f| &f.codes[which]);
        codes.and_then(|c| c.get(char as usize)).copied().unwrap_or(Extra::default_code(which))
    }

    pub(crate) fn ltx_set_font_int(&mut self, code: i32) {
        let (font, char) = self.code_place();
        self.scan_optional_equals();
        let value = self.int();
        let which = (code - P::LpCode as i32) as usize;
        if which == TAGS {
            // They can only be taken away: -1, -2 and -4, or sums of those.
            let tag = self.font_code(TAGS, font, char);
            if value < 0 && tag > 0 && -value & tag != 0 {
                let word = &mut self.font_info[(self.char_base[font as usize] + char) as usize];
                word.set_b2(word.b2() / 4 * 4);
            }
            return;
        }
        let codes = &mut self.extra.font(font).codes[which];
        if codes.is_empty() {
            *codes = vec![Extra::default_code(which); 256];
        }
        codes[char as usize] = value.clamp(-1000, 1000);
    }

    pub(crate) fn ltx_if(&mut self, code: i32) -> bool {
        match code {
            21 => self.in_csname > 0,
            24 => {
                self.any_token();
                let known = self.name_of(self.cur_cs).and_then(|n| self.extra.meanings.get(&n).copied());
                known.is_some_and(|m| (m.command, m.modifier) == (self.cur_cmd, self.cur_chr))
            }
            _ => {
                let scan = |t: &mut Self| {
                    if code == 22 {
                        t.scan_int();
                    } else {
                        t.scan_dimen(false, false, false);
                    }
                    t.cur_val.abs()
                };
                let left = scan(self);
                loop {
                    self.get_x_token();
                    if self.cur_cmd != SPACER {
                        break;
                    }
                }
                let relation = self.cur_tok - OTHER_TOKEN;
                if ![60, 61, 62].contains(&relation) {
                    self.complain("Missing = inserted");
                    self.back_input();
                }
                let right = scan(self);
                match relation {
                    60 => left < right,
                    62 => left > right,
                    _ => left == right,
                }
            }
        }
    }

    // --- Extensions

    fn literal_place(&mut self) -> Where {
        if self.keyword("direct") {
            Where::Direct
        } else if self.keyword("page") {
            Where::Page
        } else {
            Where::Origin
        }
    }

    fn node(&mut self, kind: Node, a: i32, b: i32, size: [i32; 3]) {
        self.new_whatsit(kind as i32, LTX_NODE_SIZE);
        let p = self.cur_list.tail_field as usize;
        for (i, value) in size.into_iter().enumerate() {
            self.mem[p + 1 + i].set_int(value);
        }
        self.mem[p + 4].set_lh(a);
        self.mem[p + 4].set_rh(b);
    }

    fn keep(&mut self, text: Vec<u8>) -> i32 {
        self.pdf.keep(text)
    }

    /// Say no to boxes that take room where a paragraph has not begun: go on as TeX does.
    pub(crate) fn ltx_extension(&mut self, code: i32) {
        const NO_SIZE: [i32; 3] = [0; 3];
        match LIST[(code - LTX_BASE) as usize].0 {
            P::Literal => {
                self.keyword("shipout");
                let place = self.literal_place();
                let text = self.scan_text();
                let text = self.keep(text);
                self.node(Node::Literal, text, place as i32, NO_SIZE);
            }
            P::ColorStack => {
                let stack = self.int();
                let (action, takes) = if self.keyword("set") {
                    (0, true)
                } else if self.keyword("push") {
                    (1, true)
                } else if self.keyword("pop") {
                    (2, false)
                } else {
                    self.keyword("current");
                    (3, false)
                };
                let text = if takes { self.scan_text() } else { Vec::new() };
                let text = self.keep(text);
                self.node(Node::ColorStack, text, stack << 2 | action, NO_SIZE);
            }
            P::SetMatrix => {
                let text = self.scan_text();
                let text = self.keep(text);
                self.node(Node::SetMatrix, text, 0, NO_SIZE);
            }
            P::Save => self.node(Node::Save, 0, 0, NO_SIZE),
            P::Restore => self.node(Node::Restore, 0, 0, NO_SIZE),
            P::Obj => self.object(),
            P::RefObj => {
                let n = self.int();
                self.node(Node::RefObj, n, 0, NO_SIZE);
            }
            P::Xform => self.form(),
            P::RefXform => {
                let n = self.int();
                let size = self.pdf.form_size(n);
                self.node(Node::RefXform, n, 0, size);
            }
            P::Ximage => self.image(),
            P::RefXimage => {
                let n = self.int();
                let size = self.pdf.image_size(n);
                self.node(Node::RefXimage, n, 0, size);
            }
            P::Annot => {
                if self.keyword("reserveobjnum") {
                    self.extra.last_annot = self.pdf.reserve();
                    return;
                }
                let n = if self.keyword("useobjnum") { self.int() } else { self.pdf.reserve() };
                let size = self.rule();
                let text = self.scan_text();
                self.extra.last_annot = n;
                let text = self.keep(text);
                self.node(Node::Annot, text, n, size);
            }
            P::StartLink => {
                let size = self.rule();
                let attr = if self.keyword("attr") { self.scan_text() } else { Vec::new() };
                let action = self.action();
                let object = self.pdf.reserve();
                self.extra.last_link = object;
                let link = self.pdf.new_link(Link { attr, action, object });
                self.node(Node::StartLink, link, 0, size);
            }
            P::EndLink => self.node(Node::EndLink, 0, 0, NO_SIZE),
            P::Outline => {
                let attr = if self.keyword("attr") { self.scan_text() } else { Vec::new() };
                let action = self.action();
                let count = if self.keyword("count") { self.int() } else { 0 };
                let title = self.scan_text();
                self.pdf.outline(attr, action, count, title);
            }
            P::DestP => {
                let name = self.dest_name();
                let fit = if self.keyword("xyz") {
                    Fit::Xyz(if self.keyword("zoom") { self.int() } else { 0 })
                } else if self.keyword("fitr") {
                    let size = self.rule();
                    Fit::R(size)
                } else if self.keyword("fitbh") {
                    Fit::Bh
                } else if self.keyword("fitbv") {
                    Fit::Bv
                } else if self.keyword("fitb") {
                    Fit::B
                } else if self.keyword("fith") {
                    Fit::H
                } else if self.keyword("fitv") {
                    Fit::V
                } else {
                    self.keyword("fit");
                    Fit::Page
                };
                let dest = self.pdf.new_dest(name, fit);
                self.node(Node::Dest, dest, 0, NO_SIZE);
            }
            P::Thread | P::StartThread => {
                self.rule();
                if self.keyword("attr") {
                    self.scan_text();
                }
                self.dest_name();
            }
            P::SavePos => self.node(Node::SavePos, 0, 0, NO_SIZE),
            P::SnapY => {
                self.scan_glue(GLUE_VAL);
                let glue = self.cur_val;
                self.delete_glue_ref(glue);
            }
            P::SnapYComp => {
                self.int();
            }
            P::Info => {
                let text = self.scan_text();
                self.pdf.add_info(&text);
            }
            P::Catalog => {
                let text = self.scan_text();
                self.pdf.add_catalog(&text);
                if self.keyword("openaction") {
                    let action = self.action();
                    self.pdf.open_action(action);
                }
            }
            P::Names => {
                let text = self.scan_text();
                self.pdf.add_names(&text);
            }
            P::Trailer => {
                let text = self.scan_text();
                self.pdf.add_trailer(&text);
            }
            P::TrailerId => {
                self.scan_text();
            }
            P::FontAttr => {
                let f = self.font();
                let text = self.scan_text();
                self.extra.font(f).attr = text;
            }
            P::FontExpand => {
                let f = self.font();
                self.scan_optional_equals();
                let (stretch, shrink, step) = (self.int(), self.int(), self.int());
                let auto = self.keyword("autoexpand");
                let font = self.extra.font(f);
                (font.stretch, font.shrink, font.step, font.auto) = (stretch, shrink, step, auto);
            }
            P::MapFile => {
                let text = self.scan_text();
                self.pdf.map_file(text);
            }
            P::MapLine => {
                let text = self.scan_text();
                self.pdf.map_line(text);
            }
            P::IncludeChars => {
                let f = self.font();
                let text = self.scan_text();
                self.pdf.include_chars(f, &text);
            }
            P::GlyphToUnicode => {
                let (glyph, code) = (self.scan_text(), self.scan_text());
                self.pdf.glyph_to_unicode(glyph, code);
            }
            P::NoBuiltinToUnicode => {
                self.font();
            }
            P::NoLigatures => {
                let f = self.font();
                self.no_ligatures(f);
            }
            P::ResetTimer => self.extra.timer = std::time::Instant::now(),
            P::SetRandomSeed => {
                let seed = self.int();
                self.extra.seed = seed;
                self.extra.random = (u64::from(seed.unsigned_abs()) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            }
            P::SpaceFont => {
                self.scan_text();
            }
            _ => self.node(Node::Nothing, 0, 0, NO_SIZE),
        }
    }

    pub(crate) fn ltx_immediate(&mut self) {
        match LIST[(self.cur_chr - LTX_BASE) as usize].0 {
            P::Obj | P::Xform | P::Ximage => self.do_extension(),
            _ => self.back_input(),
        }
    }

    fn object(&mut self) {
        if self.keyword("reserveobjnum") {
            self.extra.last_obj = self.pdf.reserve();
            return;
        }
        let n = if self.keyword("useobjnum") { self.int() } else { self.pdf.reserve() };
        let stream = self.keyword("stream");
        let attr = if stream && self.keyword("attr") { self.scan_text() } else { Vec::new() };
        let data = if self.keyword("file") {
            let name = self.scan_name();
            self.host.bytes_of(&name).map_or(Vec::new(), |b| b.to_vec())
        } else {
            self.scan_text()
        };
        self.extra.last_obj = n;
        self.pdf.set(n, if stream { Object::Stream { attr, data } } else { Object::Plain(data) });
    }

    fn form(&mut self) {
        let attr = if self.keyword("attr") { self.scan_text() } else { Vec::new() };
        let resources = if self.keyword("resources") { self.scan_text() } else { Vec::new() };
        self.scan_register_num();
        let n = self.cur_val;
        let p = if n < 256 {
            let at = (BOX_BASE + n - ACTIVE_BASE) as usize;
            let p = self.eqtb[at].rh();
            self.eqtb[at].set_rh(0);
            p
        } else {
            self.find_sa_element(BOX_VAL, n, false);
            let q = self.cur_ptr;
            if q == 0 {
                0
            } else {
                let p = self.mem[q as usize + 1].rh();
                self.mem[q as usize + 1].set_rh(0);
                p
            }
        };
        if p == 0 {
            return self.complain("pdfTeX error (ext1): \\pdfxform cannot be used with a void box");
        }
        self.extra.last_xform = self.ship_form(p, attr, resources);
    }

    fn image(&mut self) {
        let size = self.rule();
        let attr = if self.keyword("attr") { self.scan_text() } else { Vec::new() };
        let mut page = 1;
        if self.keyword("named") {
            self.scan_text();
        } else if self.keyword("page") {
            page = self.int();
        }
        if self.keyword("colorspace") {
            self.int();
        }
        for word in ["mediabox", "cropbox", "bleedbox", "trimbox", "artbox"] {
            if self.keyword(word) {
                break;
            }
        }
        let name = self.scan_name();
        let resolution = self.pdf_int("pdfimageresolution");
        let found = self.host.bytes_of(&name);
        match found
            .ok_or("it cannot be found".to_string())
            .and_then(|b| self.pdf.new_image(b, size, attr, page, resolution))
        {
            Ok(n) => self.extra.last_ximage = n,
            Err(why) => {
                self.extra.last_ximage = 0;
                self.complain(&format!("LaTeX cannot use the image {name}: {why}"));
            }
        }
    }

    pub fn pdf_int(&self, name: &str) -> i32 {
        let i = INTS.iter().position(|x| x.0 == name).expect("a known parameter") as i32;
        self.eqtb[(INT_BASE + LTX_INT_PARS + i - ACTIVE_BASE) as usize].int()
    }

    pub fn pdf_dimen(&self, name: &str) -> i32 {
        let i = DIMENS.iter().position(|x| x.0 == name).expect("a known parameter") as i32;
        self.eqtb[(DIMEN_BASE + LTX_DIMEN_PARS + i - ACTIVE_BASE) as usize].int()
    }

    pub(crate) fn pdf_toks(&mut self, i: i32) -> Vec<u8> {
        let list = self.eqtb[(LTX_TOKS_BASE + i - ACTIVE_BASE) as usize].rh();
        self.list_text(list)
    }

    fn dest_name(&mut self) -> Dest {
        if self.keyword("name") {
            Dest::Name(self.scan_text())
        } else {
            self.keyword("num");
            Dest::Number(self.int())
        }
    }

    fn action(&mut self) -> Action {
        if self.keyword("user") {
            return Action::User(self.scan_text());
        }
        let thread = !self.keyword("goto") && self.keyword("thread");
        let file = self.keyword("file").then(|| self.scan_text());
        let action = if self.keyword("page") {
            let page = self.int();
            let view = self.scan_text();
            Action::Page { file: file.clone(), page, view }
        } else {
            let dest = self.dest_name();
            Action::GoTo { file: file.clone(), dest, new_window: None }
        };
        let window = if self.keyword("newwindow") {
            Some(true)
        } else if self.keyword("nonewwindow") {
            Some(false)
        } else {
            None
        };
        match action {
            _ if thread => Action::User(Vec::new()),
            Action::GoTo { file, dest, .. } => Action::GoTo { file, dest, new_window: window },
            other => other,
        }
    }

    /// No character is 256, so no ligature program ever matches again.
    fn no_ligatures(&mut self, f: i32) {
        let f = f as usize;
        for k in self.lig_kern_base[f]..self.kern_base[f] + 256 * 128 {
            let Some(word) = self.font_info.get_mut(k as usize) else { break };
            if k >= self.exten_base[f].min(self.kern_base[f] + 256 * 128) {
                break;
            }
            if word.b0() <= 128 && word.b2() < 128 {
                word.set_b1(256);
            }
        }
    }

    /// `\pdfcopyfont\new\old`, and with letters spaced out, `\letterspacefont\new\old 50`.
    pub(crate) fn ltx_copy_font(&mut self, prefixes: i32) {
        let spaced = self.cur_chr == P::LetterspaceFont as i32;
        self.get_r_token();
        let cs = self.cur_cs;
        let old = self.font();
        let by = if spaced { self.int() } else { 0 };
        let (name, area, size) =
            (self.font_name[old as usize], self.font_area[old as usize], self.font_size[old as usize]);
        if prefixes >= 4 {
            self.geq_define(cs, SET_FONT, 0);
        } else {
            self.eq_define(cs, SET_FONT, 0);
        }
        let new = self.read_font_info(cs, name, area, size);
        if spaced && new != 0 {
            self.space_letters(new, by);
        }
        let at = (cs - ACTIVE_BASE) as usize;
        self.eqtb[at].set_rh(new);
        self.eqtb[(FONT_ID_BASE + new - ACTIVE_BASE) as usize] = self.eqtb[at];
        let text = match cs {
            HASH_BASE.. => self.hash[(cs - HASH_BASE) as usize].rh(),
            SINGLE_BASE.. if cs != NULL_CS => cs - SINGLE_BASE,
            _ => self.intern(b"FONT"),
        };
        self.hash[(FONT_ID_BASE + new - HASH_BASE) as usize].set_rh(text);
        *self.extra.font(new) = FontExtra { spaced: by, ..FontExtra::default() };
        // A plain copy is the same font with other codes.
        if !spaced {
            for k in 1..=self.font_params[old as usize].min(self.font_params[new as usize]) {
                let word = self.font_info[(self.param_base[old as usize] + k) as usize];
                self.font_info[(self.param_base[new as usize] + k) as usize] = word;
            }
            self.hyphen_char[new as usize] = self.hyphen_char[old as usize];
            self.skew_char[new as usize] = self.skew_char[old as usize];
        }
    }

    fn space_letters(&mut self, f: i32, by: i32) {
        let i = f as usize;
        let quad = self.font_info[(QUAD_CODE + self.param_base[i]) as usize].int();
        let extra = (i64::from(quad) * i64::from(by) / 1000) as i32;
        // A width index of zero means no character, so the first entry stays.
        for k in self.width_base[i] + 1..self.height_base[i] {
            let word = &mut self.font_info[k as usize];
            word.set_int(word.int() + extra);
        }
    }

    // --- Whatsits

    pub(crate) fn ltx_show_node(&mut self, p: i32) {
        let kind = Node::from(self.mem[p as usize].b1());
        self.print_text("\\pdf");
        self.print_text(&format!("{kind:?}").to_lowercase());
        if matches!(kind, Node::Literal | Node::ColorStack | Node::SetMatrix) {
            let text = self.pdf.text(self.mem[p as usize + 4].lh()).to_vec();
            self.print_text("{");
            text.iter().take(60).for_each(|&b| self.print(if b == b'\n' { 32 } else { b.into() }));
            self.print_text(if text.len() > 60 { "...}" } else { "}" });
        }
    }

    /// A whatsit of ours has come to the page: pass it on, where it stands.
    pub(crate) fn ltx_out_node(&mut self, p: i32) {
        let p = p as usize;
        let kind = Node::from(self.mem[p].b1());
        if kind == Node::SavePos {
            self.save_position();
            return;
        }
        if kind == Node::Nothing || kind == Node::RefObj {
            return;
        }
        let word = self.mem[p + 4];
        match kind {
            Node::ColorStack => return self.change_colour(word.lh(), word.rh()),
            Node::StartLink => {
                let size = [1, 2, 3].map(|i| self.mem[p + i].int());
                self.pdf.open_links.push((word.lh(), self.cur_s, size));
                self.open_links += 1;
            }
            Node::EndLink => {
                self.pdf.open_links.pop();
                self.open_links = self.pdf.open_links.len() as i32;
            }
            _ => {}
        }
        let size = |i: usize| self.mem[p + i].int();
        let parent = self.temp_ptr as usize;
        let values =
            [word.lh(), word.rh(), size(1), size(2), size(3), self.mem[parent + 3].int(), self.mem[parent + 2].int()];
        self.emit_node(kind, values);
    }

    /// A line begins while a link is open: the link goes on, as high as this line.
    pub(crate) fn ltx_line(&mut self, p: i32) {
        let p = p as usize;
        self.emit_node(Node::Line, [0, 0, 0, 0, 0, self.mem[p + 3].int(), self.mem[p + 2].int()]);
    }

    pub(crate) fn emit_node(&mut self, kind: Node, values: [i32; 7]) {
        if self.cur_h != self.dvi_h {
            self.movement(self.cur_h - self.dvi_h, RIGHT1);
            self.dvi_h = self.cur_h;
        }
        if self.cur_v != self.dvi_v {
            self.movement(self.cur_v - self.dvi_v, DOWN1);
            self.dvi_v = self.cur_v;
        }
        self.dvi_byte(DVI_NODE);
        self.dvi_byte(kind as i32);
        values.into_iter().for_each(|v| self.dvi_four(v));
    }

    fn dvi_byte(&mut self, byte: i32) {
        self.dvi_buf[self.dvi_ptr as usize] = byte as u8;
        self.dvi_ptr += 1;
        if self.dvi_ptr == self.dvi_limit {
            self.dvi_swap();
        }
    }

    fn save_position(&mut self) {
        let (_, height) = self.page_size();
        self.extra.last_x = self.cur_h + self.pdf_dimen("pdfhorigin");
        self.extra.last_y = height - self.cur_v - self.pdf_dimen("pdfvorigin");
    }

    /// The paper: as set, or an inch around the text.
    pub(crate) fn page_size(&self) -> (i32, i32) {
        (self.pdf_dimen("pdfpagewidth"), self.pdf_dimen("pdfpageheight"))
    }

    // --- File names and the clock

    /// A name in braces, in quotes, or up to a space.
    pub(crate) fn ltx_scan_file_name(&mut self) {
        loop {
            self.get_x_token();
            if self.cur_cmd != SPACER && self.cur_cmd != RELAX {
                break;
            }
        }
        let name = if self.cur_cmd == LEFT_BRACE {
            self.back_input();
            let mut name = self.scan_text();
            name.retain(|&b| b != b'"');
            name
        } else {
            let (mut name, mut quoted) = (Vec::new(), false);
            self.name_in_progress = true;
            loop {
                if self.cur_cmd > OTHER_CHAR || self.cur_chr > 255 {
                    self.back_input();
                    break;
                }
                match self.cur_chr as u8 {
                    b'"' => quoted = !quoted,
                    b' ' if !quoted => break,
                    b => name.push(b),
                }
                self.get_x_token();
            }
            self.name_in_progress = false;
            name
        };
        let (area, file) = name.split_at(name.iter().rposition(|&b| b == b'/').map_or(0, |i| i + 1));
        let (stem, extension) = file.split_at(file.iter().rposition(|&b| b == b'.').unwrap_or(file.len()));
        self.cur_area = self.intern_part(area);
        self.cur_name = self.intern_part(stem);
        self.cur_ext = self.intern_part(extension);
    }

    fn intern_part(&mut self, part: &[u8]) -> i32 {
        if part.is_empty() {
            self.empty()
        } else {
            self.intern(part)
        }
    }

    pub(crate) fn ltx_found_name(&mut self) -> i32 {
        // The transcript is asked about too, once, just before TeX says it is open.
        if self.host.is_writing(Stream::LogFile) && !self.log_opened {
            return self.make_name_string();
        }
        let name = self.host.found.clone();
        if self.looking {
            self.look.opened(self.in_open as usize, &name);
        }
        self.intern(name.as_bytes())
    }

    pub(crate) fn ltx_name_job(&mut self) {
        if let Some(job) = self.host.job.clone() {
            self.job_name = self.intern(job.as_bytes());
        }
    }

    pub(crate) fn ltx_print_job(&mut self) {
        let quote = self.pool_bytes(self.job_name).contains(&b' ');
        for part in [quote.then_some(b'"'.into()), Some(self.job_name), quote.then_some(b'"'.into())] {
            part.into_iter().for_each(|s| self.print(s));
        }
    }

    /// Now and then, see whether time is up.
    pub(crate) fn ltx_look_at_clock(&mut self) {
        self.fuel = 1 << 14;
        if self.host.deadline.is_some_and(|d| std::time::Instant::now() > d) {
            self.host.timed_out = true;
            self.history = FATAL_ERROR_STOP;
            self.leave();
        }
    }

    pub(crate) fn ltx_pixel(&mut self) -> i32 {
        self.pdf_dimen("pdfpxdimen")
    }

    /// Whether to go on quietly after infinite shrinkage in a `\vsplit`.
    pub(crate) fn ltx_forgives(&mut self) -> bool {
        if self.pdf_int("ignoreprimitiveerror") & 1 == 0 {
            return false;
        }
        self.begin_diagnostic();
        self.print_nl_text("ignored error: Infinite glue shrinkage found in box being split");
        self.end_diagnostic(false);
        true
    }

    pub(crate) fn element_place(&self) -> i32 {
        INT_BASE + LTX_INT_PARS + INTS.len() as i32 - 2
    }

    pub(crate) fn ltx_date(&mut self) {
        let now = self.host.now();
        (self.sys_time, self.sys_day, self.sys_month, self.sys_year) =
            (now.hour * 60 + now.minute, now.day, now.month, now.year);
    }
}

fn escape(
    text: &[u8],
    odd: impl Fn(u8) -> bool,
    special: impl Fn(u8) -> Option<Vec<u8>>,
    code: impl Fn(u8) -> String,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for &b in text {
        if odd(b) {
            out.extend(code(b).into_bytes());
        } else if let Some(s) = special(b) {
            out.extend(s);
        } else {
            out.push(b);
        }
    }
    out
}
