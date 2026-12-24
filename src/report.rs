//! What a build tells you. This is the whole public vocabulary of ltx:
//! every command prints it, every tool returns part of it.
//!
//! Lengths are PDF points (1/72 inch). The origin is the page's top left corner.

use crate::project::Dialect;
use serde::Serialize;

pub const SCHEMA: &str = "ltx/1";

#[derive(Serialize, Clone, Debug, Default)]
pub struct Report {
    pub schema: &'static str,
    /// A PDF exists and nothing in it is known to be broken.
    pub ok: bool,
    pub pages: usize,
    /// The LaTeX this document was written for, whose layout this is.
    pub dialect: Option<Dialect>,
    pub passes: usize,
    pub millis: u128,
    pub diagnostics: Vec<Diagnostic>,
    pub geometry: Geometry,
    pub elements: Vec<Element>,
    pub lines: Vec<Line>,
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Note,
}

#[derive(Serialize, Clone, Debug)]
pub struct Diagnostic {
    pub severity: Severity,
    /// Stable and machine-readable, such as `undefined-command`.
    pub code: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<Place>,
    /// The macros being expanded when it happened, outermost first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub trace: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub help: Vec<String>,
    /// Where to look in the PDF, for problems you can see.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seen: Option<Rect>,
}

/// A place in the source. Lines and columns count from 1.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Place {
    pub file: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<usize>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
}

/// A rectangle on a page.
#[derive(Serialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub page: usize,
    #[serde(serialize_with = "tenths")]
    pub x: f64,
    #[serde(serialize_with = "tenths")]
    pub y: f64,
    #[serde(serialize_with = "tenths")]
    pub width: f64,
    #[serde(serialize_with = "tenths")]
    pub height: f64,
}

impl Rect {
    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }
}

/// The text block: where the body of the document is allowed to go.
#[derive(Serialize, Clone, Debug, Default)]
pub struct Geometry {
    pub paper_width: f64,
    pub paper_height: f64,
    /// The left edge on each page. Two-sided documents alternate.
    pub left: Vec<f64>,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    pub column_width: f64,
    pub columns: usize,
    /// Distance between baselines.
    pub leading: f64,
}

impl Geometry {
    pub fn left_of(&self, page: usize) -> f64 {
        self.left.get(page - 1).copied().unwrap_or_default()
    }

    /// Which column a horizontal position falls in, from 0.
    pub fn column_at(&self, page: usize, x: f64) -> usize {
        usize::from(self.columns > 1 && x > self.left_of(page) + self.width / 2.0)
    }

    /// How far into the document a point is, in columns.
    pub fn progress(&self, page: usize, x: f64, y: f64) -> f64 {
        let down = ((y - self.top) / self.height.max(1.0)).clamp(0.0, 1.0);
        ((page - 1) * self.columns + self.column_at(page, x)) as f64 + down
    }
}

/// A heading, float, equation or other named part of the document.
#[derive(Serialize, Clone, Debug, Default)]
pub struct Element {
    #[serde(skip)]
    pub id: usize,
    pub kind: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub level: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub number: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<String>,
    pub file: String,
    pub line: usize,
    pub end_line: usize,
    /// Everywhere it landed; more than one entry when it breaks across pages.
    pub rects: Vec<Rect>,
    /// For floats: the page holding the text around the source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<usize>,
}

impl Element {
    pub fn page(&self) -> Option<usize> {
        self.rects.first().map(|r| r.page)
    }

    pub fn floats(&self) -> bool {
        ["figure", "table", "algorithm"].iter().any(|k| self.kind.trim_end_matches('*') == *k)
    }

    /// Pages between a float and the text it belongs to.
    pub fn drift(&self) -> isize {
        match (self.page(), self.anchor) {
            (Some(page), Some(anchor)) => page as isize - anchor as isize,
            _ => 0,
        }
    }

    /// "Figure 3", "2.1 Method", "equation".
    pub fn name(&self) -> String {
        if self.kind == "heading" {
            return format!("{} {}", self.number, self.title).trim().to_string();
        }
        let kind = self.kind.trim_end_matches('*');
        let mut name = kind.to_string();
        if self.floats() {
            name = kind[..1].to_uppercase() + &kind[1..];
        }
        format!("{name} {}", self.number).trim().to_string()
    }
}

/// One typeset line of a paragraph.
#[derive(Serialize, Clone, Debug, Default)]
pub struct Line {
    pub text: String,
    #[serde(flatten)]
    pub rect: Rect,
    pub file: String,
    pub line: usize,
    /// How much of the measure the text fills, for the last line of a paragraph.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<f64>,
    /// The innermost element holding this line.
    #[serde(skip)]
    pub element: Option<usize>,
}

fn tenths<S: serde::Serializer>(value: &f64, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_f64((value * 10.0).round() / 10.0)
}
