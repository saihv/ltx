//! Page limits. How far over, and where the cheapest lines are.

use crate::report::Report;
use serde::Serialize;

#[derive(Serialize, Debug)]
pub struct Budget {
    /// Pages of body, up to the bibliography.
    pub used: f64,
    pub limit: usize,
    /// Lines to lose, or, when negative, lines to spare.
    pub over: isize,
    /// Paragraphs whose last line is nearly empty, emptiest first. Cutting a
    /// few words from one saves a whole line.
    pub cuts: Vec<Cut>,
}

#[derive(Serialize, Debug)]
pub struct Cut {
    pub file: String,
    pub line: usize,
    pub page: usize,
    /// The words to absorb.
    pub tail: String,
    /// Fraction of the measure they fill.
    pub fill: f64,
}

/// The longest last line still worth pulling back.
const RUNT: f64 = 0.25;

pub fn budget(report: &Report, limit: usize) -> Budget {
    let g = &report.geometry;
    let used = body_end(report);
    let over = ((used - (limit * g.columns) as f64) * g.height / g.leading.max(1.0)).round() as isize;
    let end = used.min((limit * g.columns) as f64 + if over > 0 { f64::MAX } else { 0.0 });
    let mut cuts: Vec<Cut> = report
        .lines
        .iter()
        .enumerate()
        .filter(|(i, l)| {
            let runt = l.fill.is_some_and(|f| f > 0.0 && f <= RUNT);
            // The line above must belong to the same paragraph, or there is nothing to absorb into.
            let continues = i.checked_sub(1).is_some_and(|p| {
                let above = &report.lines[p];
                above.fill.is_none()
                    && above.rect.page == l.rect.page
                    && above.element == l.element
                    && above.file == l.file
            });
            runt && continues && !l.file.is_empty() && !in_bibliography(report, l.element)
        })
        .map(|(_, l)| l)
        .filter(|l| g.progress(l.rect.page, l.rect.x, l.rect.y) <= end)
        .map(|l| Cut {
            file: l.file.clone(),
            line: l.line,
            page: l.rect.page,
            tail: l.text.clone(),
            fill: l.fill.unwrap_or_default(),
        })
        .collect();
    cuts.sort_by(|a, b| a.fill.total_cmp(&b.fill));
    Budget { used: (used / g.columns.max(1) as f64 * 100.0).round() / 100.0, limit, over, cuts }
}

/// The length of the body, in lines.
pub fn extent(report: &Report) -> f64 {
    body_end(report) * report.geometry.height / report.geometry.leading.max(1.0)
}

fn in_bibliography(report: &Report, element: Option<usize>) -> bool {
    element.is_some_and(|id| report.elements.iter().any(|e| e.id == id && e.kind == "thebibliography"))
}

/// Where the body stops, in columns from the start of the document.
fn body_end(report: &Report) -> f64 {
    let g = &report.geometry;
    let stop = report
        .elements
        .iter()
        .find(|e| e.kind == "thebibliography")
        .and_then(|e| e.rects.first())
        .map_or(f64::MAX, |r| g.progress(r.page, r.x, r.y));
    let bottom = g.top + g.height + g.leading; // leave out footers
    let lines = report
        .lines
        .iter()
        .filter(|l| !l.text.is_empty() && !in_bibliography(report, l.element))
        // The bibliography's own heading sits just above its first entry.
        .filter(|l| !["References", "Bibliography", "REFERENCES"].contains(&l.text.as_str()))
        .map(|l| l.rect);
    let elements = report.elements.iter().filter(|e| e.kind != "thebibliography").flat_map(|e| e.rects.iter().copied());
    lines
        .chain(elements)
        .filter(|r| r.bottom() <= bottom && g.progress(r.page, r.x, r.y) < stop)
        .map(|r| g.progress(r.page, r.x, r.bottom()))
        .fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::{Geometry, Line, Rect};

    fn line(page: usize, y: f64, fill: Option<f64>) -> Line {
        let rect = Rect { page, x: 0.0, y, width: 100.0, height: 10.0 };
        Line { text: "words".into(), rect, file: "main.tex".into(), line: 1, fill, element: None }
    }

    #[test]
    fn counts_lines_past_the_limit() {
        let geometry = Geometry {
            width: 100.0,
            height: 100.0,
            column_width: 100.0,
            columns: 1,
            leading: 10.0,
            ..Geometry::default()
        };
        let lines = vec![line(1, 0.0, None), line(2, 0.0, None), line(2, 10.0, Some(0.1))];
        let report = Report { pages: 2, geometry, lines, ..Report::default() };
        let b = budget(&report, 1);
        assert_eq!((b.over, b.used), (2, 1.2));
        assert_eq!(b.cuts.len(), 1);
        assert_eq!(budget(&report, 2).over, -8);
    }
}
