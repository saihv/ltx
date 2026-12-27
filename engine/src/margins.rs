//! Letters that stand out into the margins, and fonts that stretch to fill a line.
//!
//! Hàn Thế Thành's two ideas, which most papers now use through `microtype`. The
//! paragraph builder in `tex.rs` asks here how much a line gains from them, and has
//! them done once the breaks are chosen.

use crate::host::scale;
use crate::primitives::{FontExtra, Kept};
use crate::tex::*;
use serde::{Deserialize, Serialize};

const LEFT: usize = 0;
const RIGHT: usize = 1;
const SPREAD: usize = 2;
/// Changes to a space after a letter: its width, stretch and shrink.
const KNBS: usize = 4;
const STBS: usize = 5;
const SHBS: usize = 6;
/// Kerns before and after a letter.
const KNBC: usize = 7;
const KNAC: usize = 8;

/// What `margins.rs` remembers within a paragraph.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Lines {
    /// Protrusion after each break, by its passive node, and before the current one.
    #[serde(skip)]
    left: Kept,
    #[serde(skip)]
    right: Kept,
    step: i32,
    stretch: i32,
    shrink: i32,
    /// The node counted last.
    before: i32,
}

impl Tex {
    fn link(&self, p: i32) -> i32 {
        self.mem[p as usize].rh()
    }
    fn kind(&self, p: i32) -> i32 {
        self.mem[p as usize].b0()
    }
    fn is_char(&self, p: i32) -> bool {
        p >= self.hi_mem_min
    }

    /// The character in a character node or a ligature.
    #[inline]
    fn char_of(&self, p: i32) -> Option<(i32, i32)> {
        let word = if self.is_char(p) {
            self.mem[p as usize]
        } else if p != 0 && self.kind(p) == LIGATURE_NODE {
            self.mem[p as usize + 1]
        } else {
            return None;
        };
        Some((word.b0(), word.b1()))
    }

    pub(crate) fn char_wide(&self, font: i32, char: i32) -> i32 {
        let info = self.font_info[(self.char_base[font as usize] + char) as usize];
        self.font_info[(self.width_base[font as usize] + info.b0()) as usize].int()
    }

    // --- Before a paragraph is broken

    pub(crate) fn ltx_begin_lines(&mut self) {
        self.pause_look();
        self.protruding = self.pdf_int("pdfprotrudechars") > 1;
        self.spreading = self.pdf_int("pdfadjustspacing") > 1 && self.extra.fonts.iter().any(FontExtra::spreads);
        self.background[7 - 1] = 0;
        self.background[8 - 1] = 0;
        self.extra.lines.step = 0;
    }

    pub(crate) fn ltx_begin_pass(&mut self) {
        self.extra.lines.left.clear();
        self.extra.lines.right.clear();
    }

    /// Count what a letter could grow and shrink: into the line (0), into the space
    /// after a break (1), into a discretionary (2), or out of the space after a break (3).
    pub(crate) fn ltx_spread(&mut self, to: i32, p: i32) {
        let before = std::mem::replace(&mut self.extra.lines.before, p);
        let (more, less) = self.give(before, p);
        if (more, less) == (0, 0) {
            return;
        }
        match to {
            0 => {
                self.active_width[7 - 1] += more;
                self.active_width[8 - 1] += less;
            }
            1 => {
                self.break_width[7 - 1] += more;
                self.break_width[8 - 1] += less;
            }
            2 => {
                self.disc_stretch += more;
                self.disc_shrink += less;
            }
            _ => {
                self.break_width[7 - 1] -= more;
                self.break_width[8 - 1] -= less;
            }
        }
    }

    /// How much wider and narrower a letter may become, or a kern between two letters.
    fn give(&mut self, before: i32, p: i32) -> (i32, i32) {
        let kern = !self.is_char(p) && self.kind(p) == KERN_NODE;
        let (font, char) = if kern {
            let next = self.link(p);
            let beside = self.mem[p as usize].b1() == NORMAL && before != 0 && self.link(before) == p;
            match (self.char_of(before), self.char_of(next)) {
                (Some(a), Some(b)) if beside && next != 0 && a.0 == b.0 => a,
                _ => return (0, 0),
            }
        } else if let Some(char) = self.char_of(p) {
            char
        } else {
            return (0, 0);
        };
        let Some(extra) = self.extra.fonts.get(font as usize).filter(|f| f.spreads()) else { return (0, 0) };
        let (grows, shrinks) = (extra.stretch, extra.shrink);
        let lines = &mut self.extra.lines;
        (lines.step, lines.stretch, lines.shrink) = (extra.step.max(1), grows, shrinks);
        let part = self.font_code(SPREAD, font, char);
        if part <= 0 {
            return (0, 0);
        }
        let wide = if kern { self.mem[p as usize + 1].int() } else { self.char_wide(font, char) };
        if kern && !self.is_char(self.link(p)) {
            // Before a ligature pdfTeX takes the wider font to have no kern at all.
            return (-scale(wide, part, 1000), scale(wide, part, 1000));
        }
        let more = scale(wide, 1000 + grows, 1000) - wide;
        let less = wide - scale(wide, 1000 - shrinks, 1000);
        if kern {
            (scale(more, part, 1000), scale(less, part, 1000))
        } else {
            (scale(more.max(0), part, 1000), scale(less.max(0), part, 1000))
        }
    }

    // --- While breaks are tried

    /// What a line from break `r` to `cur_p` lacks, once letters help.
    pub(crate) fn ltx_shortfall(&mut self, mut lacks: i32, r: i32) -> i32 {
        let [out, odd] = if self.protruding { self.sticks_out(r) } else { [0; 2] };
        lacks += out;
        if self.spreading {
            let lines = &self.extra.lines;
            let (more, less) = (self.cur_active_width[7 - 1] - odd, self.cur_active_width[8 - 1] + odd);
            // No step is known if no letter of the line can be stretched.
            let steps = |most: i32| most.checked_div(lines.step).unwrap_or(1).max(1);
            if lacks > 0 && more > 0 {
                lacks = if more > lacks { more / steps(lines.stretch) / 2 } else { lacks - more };
            } else if lacks < 0 && less > 0 {
                lacks = if less > -lacks { -(less / steps(lines.shrink) / 2) } else { lacks + less };
            }
        }
        lacks
    }

    /// How far the letters at both ends of the line stand out; and how much of that
    /// pdfTeX counts again, see `edge`.
    fn sticks_out(&mut self, r: i32) -> [i32; 2] {
        let start = self.mem[r as usize + 1].rh(); // break_node(r)
        let left = match self.extra.lines.left.get(start) {
            Some(w) => w,
            None => {
                let w = self.left_of_line(start);
                self.extra.lines.left.put(start, w);
                w
            }
        };
        let end = self.cur_p;
        let right = match self.extra.lines.right.get(end) {
            Some(w) => w,
            None => {
                let first = self.link(self.size.mem_top - 3);
                let before = if end != 0 && self.kind(end) == DISC_NODE && self.mem[end as usize + 1].lh() != 0 {
                    self.last(self.mem[end as usize + 1].lh())
                } else {
                    // `prev_p` may be a few nodes back, across a discretionary.
                    let mut q = self.prev_p;
                    while self.link(q) != end && self.link(q) != 0 {
                        q = self.link(q);
                    }
                    self.last_letter(first, q)
                };
                let w = self.edge(before, RIGHT);
                self.extra.lines.right.put(end, w);
                w
            }
        };
        [left[0] + right[0], left[1] + right[1]]
    }

    fn last(&self, mut p: i32) -> i32 {
        while self.link(p) != 0 {
            p = self.link(p);
        }
        p
    }

    fn left_of_line(&self, start: i32) -> [i32; 2] {
        let mut p = if start == 0 { self.link(self.size.mem_top - 3) } else { self.mem[start as usize + 1].rh() };
        if p != 0 && !self.is_char(p) && self.kind(p) == DISC_NODE {
            let post = self.mem[p as usize + 1].rh();
            if post != 0 {
                return self.edge(post, LEFT);
            }
            let replaced = self.mem[p as usize].b1();
            for _ in 0..=replaced {
                if self.link(p) != 0 {
                    p = self.link(p);
                }
            }
        }
        self.edge(self.first_letter(p, true), LEFT)
    }

    /// The protrusion of a letter, and what pdfTeX takes from a line's stretch and adds
    /// to its shrink besides. That should be how much the protrusion itself changes when
    /// the font does, which is nothing; but if the letter is a ligature it is its whole
    /// protrusion on the left, on whichever side it stands. Measured, and kept, since
    /// line breaks depend on it.
    fn edge(&self, p: i32, side: usize) -> [i32; 2] {
        let ligature = p != 0 && !self.is_char(p) && self.kind(p) == LIGATURE_NODE;
        [self.protrusion(p, side), if ligature { self.protrusion(p, LEFT) } else { 0 }]
    }

    /// How far the letter at `p` stands out: a part of its font's quad.
    fn protrusion(&self, p: i32, side: usize) -> i32 {
        let Some((font, char)) = self.char_of(p) else { return 0 };
        match self.font_code(side, font, char) {
            0 => 0,
            code => {
                let quad = self.font_info[(QUAD_CODE + self.param_base[font as usize]) as usize].int();
                if code < 0 {
                    (i64::from(quad) * i64::from(code) / 1000) as i32 // pdfTeX does not round these
                } else {
                    scale(quad, code, 1000)
                }
            }
        }
    }

    /// Nodes with nothing to see, which a letter at the margin may hide behind.
    fn invisible(&self, p: i32) -> bool {
        if self.is_char(p) {
            return false;
        }
        let word = |i: i32| self.mem[(p + i) as usize];
        match self.kind(p) {
            INS_NODE | MARK_NODE | ADJUST_NODE | PENALTY_NODE => true,
            WHATSIT_NODE => !(LTX_BASE..LTX_BASE + 2).contains(&word(0).b1()),
            DISC_NODE => word(1).lh() == 0 && word(1).rh() == 0 && word(0).b1() == 0,
            MATH_NODE => word(1).int() == 0,
            KERN_NODE => word(1).int() == 0 || word(0).b1() == NORMAL,
            GLUE_NODE => word(1).lh() == self.size.mem_bot,
            HLIST_NODE => [1, 2, 3].iter().all(|&i| word(i).int() == 0) && word(LIST_OFFSET).rh() == 0,
            _ => false,
        }
    }

    /// The first thing to be seen from `p` on, looking inside boxes.
    fn first_letter(&self, mut p: i32, discard: bool) -> i32 {
        if p == 0 {
            return 0;
        }
        let word = |p: i32, i: i32| self.mem[(p + i) as usize];
        let empty = |p: i32| [1, 2, 3].iter().all(|&i| word(p, i).int() == 0) && word(p, LIST_OFFSET).rh() == 0;
        if !self.is_char(p) && self.link(p) != 0 && self.kind(p) == HLIST_NODE && empty(p) {
            p = self.link(p); // the indentation, when there is none
        } else if discard {
            // Boxes and what else survives a break come before MATH_NODE.
            while self.link(p) != 0 && !(self.is_char(p) || self.kind(p) < MATH_NODE) {
                p = self.link(p);
            }
        }
        let mut outside = Vec::new();
        loop {
            let start = p;
            while !self.is_char(p) && self.kind(p) == HLIST_NODE && word(p, LIST_OFFSET).rh() != 0 {
                outside.push(p);
                p = word(p, LIST_OFFSET).rh();
            }
            while self.invisible(p) {
                while self.link(p) == 0 {
                    match outside.pop() {
                        Some(q) => p = q,
                        None => return p,
                    }
                }
                p = self.link(p);
            }
            if p == start {
                return p;
            }
        }
    }

    /// The node before `end` in the list from `start`; 0 if there is none.
    fn before(&self, start: i32, end: i32) -> i32 {
        let mut p = start;
        if p == end {
            return 0;
        }
        while p != 0 && self.link(p) != end {
            p = self.link(p);
        }
        p
    }

    /// The last thing to be seen in the list from `first` up to `p`, looking inside boxes.
    fn last_letter(&self, first: i32, mut p: i32) -> i32 {
        if p == 0 {
            return 0;
        }
        let inside = |p: i32| self.mem[(p + LIST_OFFSET) as usize].rh();
        let mut starts = vec![(first, 0)];
        loop {
            let start = p;
            while !self.is_char(p) && self.kind(p) == HLIST_NODE && inside(p) != 0 {
                starts.push((inside(p), p));
                p = self.last(inside(p));
            }
            while self.invisible(p) {
                loop {
                    let (first, outer) = *starts.last().unwrap();
                    let q = self.before(first, p);
                    if q != 0 {
                        p = q;
                        break;
                    }
                    if starts.len() == 1 {
                        return p;
                    }
                    starts.pop();
                    p = outer;
                }
            }
            if p == start {
                return p;
            }
        }
    }

    // --- When a line is made

    fn margin(&mut self, letter: i32, side: usize) -> i32 {
        let out = if self.pdf_int("pdfprotrudechars") > 0 { self.protrusion(letter, side) } else { 0 };
        if out == 0 {
            return 0;
        }
        let kern = self.new_kern(-out);
        self.mem[kern as usize].set_b1(if side == LEFT { LEFT_MARGIN } else { RIGHT_MARGIN });
        kern
    }

    /// Let the last letter out. `q` is the break; a kern goes before it, or after it if
    /// it is itself the hyphen. Gives the node that ends the line.
    pub(crate) fn ltx_right_margin(&mut self, q: i32, hyphen: bool) -> i32 {
        let head = self.size.mem_top - 3;
        let first = self.link(head);
        if first == 0 {
            return q;
        }
        let last = if hyphen && (self.is_char(q) || self.kind(q) != DISC_NODE) { q } else { self.before(first, q) };
        if last == 0 {
            return q;
        }
        let letter = self.last_letter(first, last);
        let kern = self.margin(letter, RIGHT);
        if kern == 0 {
            return q;
        }
        let next = self.link(last);
        self.mem[kern as usize].set_rh(next);
        self.mem[last as usize].set_rh(kern);
        if last == q {
            kern
        } else {
            q
        }
    }

    /// Let the first letter of the line that begins at `q` out. Gives its new beginning.
    pub(crate) fn ltx_left_margin(&mut self, q: i32) -> i32 {
        if q == 0 {
            return q;
        }
        let kern = self.margin(self.first_letter(q, false), LEFT);
        if kern == 0 {
            return q;
        }
        self.mem[kern as usize].set_rh(q);
        kern
    }

    /// Change the fonts of a line from `q` so that its glue has less to do.
    pub(crate) fn ltx_expand(&mut self, q: i32, wide: i32) {
        let (mut natural, mut stretch, mut shrink) = (0, [0; 4], [0; 4]);
        let (mut more, mut less) = (0, 0);
        let (mut before, mut p) = (0, q);
        while p != 0 {
            let (a, b) = self.give(before, p);
            more += a;
            less += b;
            before = p;
            if let Some((font, char)) = self.char_of(p) {
                natural += self.char_wide(font, char);
            } else {
                let word = self.mem[p as usize + 1];
                match self.kind(p) {
                    HLIST_NODE | VLIST_NODE | RULE_NODE | UNSET_NODE | KERN_NODE | MATH_NODE => natural += word.int(),
                    WHATSIT_NODE if (LTX_BASE..LTX_BASE + 2).contains(&self.mem[p as usize].b1()) => {
                        natural += word.int()
                    }
                    GLUE_NODE => {
                        let g = word.lh() as usize;
                        natural += self.mem[g + 1].int();
                        stretch[self.mem[g].b0() as usize] += self.mem[g + 2].int();
                        shrink[self.mem[g].b1() as usize] += self.mem[g + 3].int();
                    }
                    _ => {}
                }
            }
            p = self.link(p);
        }
        let lacks = wide - natural;
        let finite = |glue: [i32; 4]| glue[1..].iter().all(|&g| g == 0);
        let ratio = if lacks > 0 && more > 0 && finite(stretch) {
            scale(1000, lacks, more).min(1000)
        } else if lacks < 0 && less > 0 && finite(shrink) {
            -scale(1000, -lacks, less).min(1000)
        } else {
            return;
        };
        self.respell(q, ratio);
    }

    fn respell(&mut self, mut p: i32, ratio: i32) {
        while p != 0 {
            if let Some((font, char)) = self.char_of(p) {
                let new = self.at_ratio(font, char, ratio);
                if new != font {
                    let at = if self.is_char(p) { p } else { p + 1 };
                    self.mem[at as usize].set_b0(new);
                    if at != p {
                        let mut q = self.mem[at as usize].rh(); // what the ligature was made of
                        while q != 0 {
                            self.mem[q as usize].set_b0(new);
                            q = self.link(q);
                        }
                    }
                }
            } else if self.kind(p) == DISC_NODE {
                let word = self.mem[p as usize + 1];
                self.respell(word.lh(), ratio);
                self.respell(word.rh(), ratio);
            }
            p = self.link(p);
        }
    }

    /// The font for this character when the line needs `ratio` thousandths of all it can give.
    fn at_ratio(&mut self, font: i32, char: i32, ratio: i32) -> i32 {
        let Some(extra) = self.extra.fonts.get(font as usize).filter(|f| f.spreads()) else { return font };
        let (limit, step) = (if ratio > 0 { extra.stretch } else { extra.shrink }, extra.step.max(1));
        let part = i64::from(ratio) * i64::from(self.font_code(SPREAD, font, char)) * i64::from(limit);
        let by = ((part.abs() + 500_000) / 1_000_000) as i32;
        let by = (by + step / 2) / step * step * ratio.signum();
        if by == 0 {
            font
        } else {
            self.expanded(font, by)
        }
    }

    /// `font` with every character `by` thousandths wider.
    fn expanded(&mut self, font: i32, by: i32) -> i32 {
        if let Some(&(_, f)) = self.extra.fonts[font as usize].made.iter().find(|m| m.0 == by) {
            return f;
        }
        let i = font as usize;
        let new = self.font_ptr + 1;
        let n = (self.height_base[i] - self.width_base[i]) as usize;
        if new >= self.size.font_max || self.fmem_ptr as usize + n >= self.size.font_mem_size as usize {
            return font;
        }
        self.font_ptr = new;
        let k = new as usize;
        macro_rules! copy {
            ($($table:ident)*) => { $(self.$table[k] = self.$table[i].clone();)* };
        }
        copy!(font_check font_size font_dsize font_params font_name font_area font_bc font_ec font_glue hyphen_char
              skew_char bchar_label font_bchar font_false_bchar char_base height_base depth_base italic_base
              lig_kern_base kern_base exten_base param_base);
        self.font_glue[k] = 0;
        let to = self.fmem_ptr as usize;
        for j in 0..n {
            let wide = self.font_info[self.width_base[i] as usize + j].int();
            self.font_info[to + j].set_int(scale(wide, 1000 + by, 1000));
        }
        self.width_base[k] = to as i32;
        self.fmem_ptr += n as i32;
        self.hash[(FONT_ID_BASE + new - HASH_BASE) as usize] = self.hash[(FONT_ID_BASE + font - HASH_BASE) as usize];
        let old = self.extra.font(font);
        old.made.push((by, new));
        let (codes, spaced) = (old.codes.clone(), old.spaced);
        let extra = self.extra.font(new);
        (extra.codes, extra.from, extra.by, extra.spaced) = (codes, font, by, spaced);
        new
    }

    pub(crate) fn ltx_print_spread(&mut self, font: i32) {
        if let Some(by) = self.extra.fonts.get(font as usize).map(|f| f.by).filter(|&b| b != 0) {
            self.print_text(&format!(" ({by:+})"));
        }
    }

    /// The kern that lets a letter out of a line kept in box `n`.
    pub(crate) fn margin_kern(&self, n: i32, left: bool) -> i32 {
        let b = if n < 256 { self.eqtb[(BOX_BASE + n - ACTIVE_BASE) as usize].rh() } else { 0 };
        if b == 0 || self.kind(b) != HLIST_NODE {
            return 0;
        }
        let wanted = if left { LEFT_MARGIN } else { RIGHT_MARGIN };
        let mut p = self.mem[(b + LIST_OFFSET) as usize].rh();
        while p != 0 {
            if !self.is_char(p) && self.kind(p) == KERN_NODE && self.mem[p as usize].b1() == wanted {
                return self.mem[p as usize + 1].int();
            }
            p = self.link(p);
        }
        0
    }

    // --- Letters with spaces of their own

    fn part_of_quad(&self, font: i32, thousandths: i32) -> i32 {
        scale(self.font_info[(QUAD_CODE + self.param_base[font as usize]) as usize].int(), thousandths, 1000)
    }

    /// Whether spaces depend on the letter before them. Then they do not depend on `\sfcode`.
    pub(crate) fn ltx_spacing(&self) -> bool {
        self.pdf_int("pdfadjustinterwordglue") > 0
    }

    /// `temp_ptr` is a space about to follow `tail`.
    pub(crate) fn ltx_adjust_space(&mut self) {
        if !self.ltx_spacing() || self.cur_list.tail_field == self.cur_list.head_field {
            return;
        }
        let Some((font, char)) = self.char_of(self.cur_list.tail_field) else { return };
        let by = [KNBS, STBS, SHBS].map(|which| self.font_code(which, font, char));
        if by == [0; 3] {
            return;
        }
        let old = self.mem[self.temp_ptr as usize + 1].lh();
        let new = self.new_spec(old);
        for (i, by) in by.into_iter().enumerate() {
            let more = self.part_of_quad(font, by);
            let word = &mut self.mem[new as usize + 1 + i];
            word.set_int(word.int() + more);
        }
        self.delete_glue_ref(old);
        self.mem[self.temp_ptr as usize + 1].set_lh(new);
    }

    /// A word begins with this letter. Whether to kern between its letters, and if so do
    /// it before this one.
    pub(crate) fn ltx_kerning(&mut self, first: i32) -> bool {
        if self.pdf_int("pdfprependkern") <= 0 && self.pdf_int("pdfappendkern") <= 0 {
            return false;
        }
        let font = self.main_f;
        let codes = self.extra.fonts.get(font as usize).map(|f| &f.codes);
        if codes.is_none_or(|c| c[KNBC].is_empty() && c[KNAC].is_empty()) {
            return false;
        }
        self.cur_list.tail_field = self.kern_before(self.cur_list.tail_field, first);
        true
    }

    fn kern_before(&mut self, after: i32, char: i32) -> i32 {
        let by = if self.pdf_int("pdfprependkern") > 0 { self.font_code(KNBC, self.main_f, char) } else { 0 };
        if by == 0 {
            return after;
        }
        let wide = self.part_of_quad(self.main_f, by);
        let kern = self.new_kern(wide);
        self.mem[kern as usize].set_b1(AUTO_KERN);
        self.mem[after as usize].set_rh(kern);
        kern
    }

    /// A ligature is about to be put after `q`.
    pub(crate) fn ltx_kern_ligature(&mut self, q: i32) -> i32 {
        self.kern_before(q, self.cur_l)
    }

    /// The kern between two letters, or after the last one of a word.
    pub(crate) fn ltx_kern_between(&mut self, left: i32, right: i32) -> i32 {
        let after = if self.pdf_int("pdfappendkern") > 0 { self.font_code(KNAC, self.main_f, left) } else { 0 };
        let before = if self.pdf_int("pdfprependkern") > 0 { self.font_code(KNBC, self.main_f, right) } else { 0 };
        self.part_of_quad(self.main_f, after) + self.part_of_quad(self.main_f, before)
    }
}
