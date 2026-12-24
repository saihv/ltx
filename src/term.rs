//! Reports, for people.

use crate::budget::Budget;
use crate::report::{Diagnostic, Report, Severity};
use crate::studio::{Outcome, Trial};
use std::fmt::Write;
use std::io::IsTerminal;

/// Colour when someone is watching, plain text otherwise.
#[derive(Clone, Copy)]
pub struct Ink(bool);

impl Ink {
    pub fn detect() -> Self {
        let forced = std::env::var_os("CLICOLOR_FORCE").is_some_and(|v| v != "0");
        Self(forced || (std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none()))
    }

    fn paint(self, code: &str, text: impl std::fmt::Display) -> String {
        if self.0 {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    fn bold(self, t: impl std::fmt::Display) -> String {
        self.paint("1", t)
    }
    fn dim(self, t: impl std::fmt::Display) -> String {
        self.paint("2", t)
    }
    fn red(self, t: impl std::fmt::Display) -> String {
        self.paint("1;31", t)
    }
    fn yellow(self, t: impl std::fmt::Display) -> String {
        self.paint("33", t)
    }
    fn green(self, t: impl std::fmt::Display) -> String {
        self.paint("32", t)
    }
    fn blue(self, t: impl std::fmt::Display) -> String {
        self.paint("34", t)
    }

    fn severity(self, severity: Severity, t: impl std::fmt::Display) -> String {
        match severity {
            Severity::Error => self.red(t),
            Severity::Warning => self.yellow(t),
            Severity::Note => self.blue(t),
        }
    }
}

const WIDTH: usize = 88;

pub fn build(report: &Report, name: &str, all: bool, ink: Ink) -> String {
    let mut out = String::new();
    for d in report.diagnostics.iter().filter(|d| all || d.severity != Severity::Note) {
        out += &diagnostic(d, ink);
        out.push('\n');
    }
    let count = |s| report.diagnostics.iter().filter(|d| d.severity == s).count();
    let mut facts = vec![plural(report.pages, "page")];
    for (severity, noun) in [(Severity::Error, "error"), (Severity::Warning, "warning"), (Severity::Note, "note")] {
        if count(severity) > 0 {
            facts.push(plural(count(severity), noun));
        }
    }
    facts.push(format!("{:.2}s", report.millis as f64 / 1000.0));
    let sign = if report.ok { ink.green("✓") } else { ink.red("✗") };
    let _ = writeln!(out, "{sign} {}  {}", ink.bold(name), ink.dim(facts.join(" · ")));
    out
}

fn diagnostic(d: &Diagnostic, ink: Ink) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{} {}", ink.severity(d.severity, d.code), ink.bold(&d.message));
    let page = d.seen.map(|r| format!("page {}", r.page));
    let Some(at) = &d.at else {
        if let Some(page) = page {
            let _ = writeln!(out, "  {} {page}", ink.dim("╰"));
        }
        return out;
    };

    let gutter = at.line.to_string().len();
    let pad = " ".repeat(gutter);
    let mut place = format!("{}:{}", at.file, at.line);
    if let Some(column) = at.column {
        let _ = write!(place, ":{column}");
    }
    if let Some(page) = page {
        let _ = write!(place, "  {page}");
    }
    let _ = writeln!(out, "{pad} {} {}", ink.dim("╭"), ink.dim(place));

    if !at.text.trim().is_empty() {
        let (text, column) = window(&at.text, at.column);
        let _ = writeln!(out, "{} {} {text}", ink.dim(at.line), ink.dim("│"));
        if let (Some(column), Some(width)) = (column, at.width) {
            let room = text.chars().count().saturating_sub(column).max(1);
            let rule = "━".repeat(width.min(room));
            let _ = writeln!(out, "{pad} {} {}{}", ink.dim("│"), " ".repeat(column), ink.severity(d.severity, rule));
        }
    }
    if !d.trace.is_empty() {
        let _ = writeln!(out, "{pad} {} inside {}", ink.dim("│"), d.trace.join(" → "));
    }
    for help in &d.help {
        let _ = writeln!(out, "{pad} {} {}", ink.dim("│"), ink.green(help));
    }
    // Close the box on whatever came last.
    if let Some(i) = out.rfind('│') {
        out.replace_range(i..i + '│'.len_utf8(), "╰");
    }
    out
}

/// The part of a long line around a column, and the column's place within it.
fn window(text: &str, column: Option<usize>) -> (String, Option<usize>) {
    let chars: Vec<char> = text.trim_end().chars().collect();
    let indent = chars.iter().take_while(|c| c.is_whitespace()).count();
    let target = column.map_or(indent, |c| c - 1);
    let start = if chars.len() - indent.min(chars.len()) > WIDTH && target - indent.min(target) > WIDTH * 2 / 3 {
        target - WIDTH / 3
    } else {
        indent
    };
    let end = chars.len().min(start + WIDTH);
    let mut shown: String = chars[start..end].iter().collect();
    let mut shift = 0;
    if start > indent {
        shown.insert_str(0, "… ");
        shift = 2;
    }
    if end < chars.len() {
        shown.push('…');
    }
    (shown, column.map(|c| c - 1 - start + shift))
}

pub fn outline(report: &Report, ink: Ink) -> String {
    let mut out = String::new();
    let mut elements: Vec<_> = report
        .elements
        .iter()
        .filter(|e| e.kind == "heading" || e.floats())
        .filter_map(|e| e.rects.first().map(|r| (e, r)))
        .collect();
    let g = &report.geometry;
    elements.sort_by(|(_, a), (_, b)| g.progress(a.page, a.x, a.y).total_cmp(&g.progress(b.page, b.x, b.y)));
    let mut page = 0;
    for (e, rect) in elements {
        let margin = if rect.page == page { String::new() } else { rect.page.to_string() };
        page = rect.page;
        let depth = match e.level.as_str() {
            "subsection" => 1,
            "subsubsection" | "paragraph" => 2,
            _ => 0,
        };
        let name = if e.kind == "heading" {
            format!("{}{}", "  ".repeat(depth), if depth == 0 { ink.bold(e.name()) } else { e.name() })
        } else {
            let title: String = e.title.chars().take(56).collect();
            format!("    {} {}", ink.blue(e.name()), ink.dim(title))
        };
        let drift = match e.drift() {
            n if n > 0 => ink.yellow(format!("  {} after its text", plural(n as usize, "page"))),
            _ => String::new(),
        };
        let _ = writeln!(out, "{} {} {name}{drift}", ink.dim(format!("{margin:>4}")), ink.dim("│"));
    }
    out
}

pub fn budget(b: &Budget, ink: Ink) -> String {
    let mut out = String::new();
    let cells = 24;
    let scale = b.used.max(b.limit as f64);
    let bar: String = (0..cells)
        .map(|i| {
            let at = (i as f64 + 0.5) / cells as f64 * scale;
            match (at <= b.used, at <= b.limit as f64) {
                (true, true) => ink.green("█"),
                (true, false) => ink.red("█"),
                _ => ink.dim("░"),
            }
        })
        .collect();
    let verdict = match b.over {
        n if n > 0 => ink.red(format!("{} over", plural(n as usize, "line"))),
        n => ink.green(format!("{} to spare", plural(n.unsigned_abs(), "line"))),
    };
    let _ = writeln!(out, "{bar}  {} of {} · {verdict}", ink.bold(format!("{:.2}", b.used)), plural(b.limit, "page"));
    if b.over > 0 && !b.cuts.is_empty() {
        let _ =
            writeln!(out, "\n{}", ink.dim("Each of these paragraphs gives back a line if you absorb its last words:"));
        for cut in b.cuts.iter().take(b.over as usize + 4) {
            let _ = writeln!(out, "  {:<24} {}", ink.dim(format!("{}:{}", cut.file, cut.line)), cut.tail);
        }
    }
    out
}

pub fn trials(trials: &[Trial], ink: Ink) -> String {
    let mut out = String::new();
    let width = trials.iter().map(|t| t.name.chars().count()).max().unwrap_or(0);
    for t in trials {
        let name = format!("{:width$}", t.name);
        match &t.outcome {
            Outcome::Failed { error } => {
                let _ = writeln!(out, "{} {}  {error}", ink.red("✗"), ink.bold(name));
            }
            Outcome::Typeset(c) => {
                let sign = if c.ok { ink.green("✓") } else { ink.red("✗") };
                let _ = writeln!(out, "{sign} {}  {} · {:+} lines", ink.bold(name), plural(c.pages, "page"), c.lines);
                for (mark, items) in [
                    (ink.green("fixed  "), &c.fixed),
                    (ink.yellow("changed"), &c.changed),
                    (ink.red("new    "), &c.introduced),
                    (ink.blue("moved  "), &c.moved),
                ] {
                    for item in items {
                        let _ = writeln!(out, "    {mark} {item}");
                    }
                }
            }
        }
    }
    out
}

pub fn plural(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lines_scroll_to_the_problem() {
        let text = format!("{}\\oops", "x".repeat(200));
        let (shown, column) = window(&text, Some(201));
        let at: String = shown.chars().skip(column.unwrap()).collect();
        assert_eq!(at, "\\oops");
    }
}
