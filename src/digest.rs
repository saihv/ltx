//! From the engine's events to a report.

use crate::explain;
use crate::project::{uncommented, Overlay, Project};
use crate::report::*;
use crate::run::{complaint, Memory, Run, Sources};
use engine::look::{Event, Spill};
use std::collections::BTreeMap;
use std::path::Path;

/// Where TeX was, in terms the author can act on.
fn place(sources: &mut Sources, file: &str, line: i32, said: &str) -> Place {
    let (file, line) = (tidy(file), line.max(0) as usize);
    if Path::new(file).is_absolute() {
        // Inside a package. Its name is useful; its source is not.
        let name = Path::new(file).file_name().unwrap_or_default().to_string_lossy().into_owned();
        return Place { file: name, line, ..Place::default() };
    }
    // TeX notices a missing package a line or two after it was asked for.
    let missing =
        said.split("File `").nth(1).and_then(|s| s.split(['.', '\'']).next()).filter(|_| said.contains("not found"));
    let line = missing
        .filter(|name| !sources.line(file, line).contains(name))
        .and_then(|name| sources.lines(file).iter().take(line).rposition(|l| l.contains(name)))
        .map_or(line, |i| i + 1);
    Place { file: file.into(), line, text: sources.line(file, line), ..Place::default() }
}

pub fn digest(run: &Run, project: &Project, overlay: &Overlay) -> Report {
    let mut sources = Sources::new(project, overlay, &run.memory);
    let mut report = Report { schema: SCHEMA, ..Report::default() };
    let mut elements: BTreeMap<usize, Element> = BTreeMap::new();
    let mut spills: Vec<(usize, Spill)> = Vec::new();
    let mut overfull: Vec<(usize, f64)> = Vec::new();

    for event in &run.events {
        match (**event).clone() {
            Event::Error { file, line, message, context, command, similar } => {
                let said = complaint(&message);
                let at = place(&mut sources, &file, line, &said);
                report.diagnostics.push(explain::error(&said, &context, command, similar, at));
            }
            Event::Warning { file, line, message } => {
                let at = place(&mut sources, &file, line, "");
                report.diagnostics.extend(explain::warning(&message, at));
            }
            Event::Open { id, kind, file, line, level, title } => {
                let (number, title) = split_title(&title);
                let (file, line) = (tidy(&file).to_string(), line.max(0) as usize);
                elements.insert(
                    id,
                    Element { id, kind, level, number, title, file, line, end_line: line, ..Element::default() },
                );
            }
            Event::Close { id, line } => {
                if let Some(e) = elements.get_mut(&id) {
                    e.end_line = e.line.max(line.max(0) as usize);
                }
            }
            Event::Caption { id, title } => {
                if let Some(e) = elements.get_mut(&id) {
                    (e.number, e.title) = split_title(&title);
                }
            }
            Event::Geometry { paper_width, paper_height, top, width, height, column_width, columns, leading } => {
                report.geometry = Geometry {
                    paper_width,
                    paper_height,
                    top,
                    width,
                    height,
                    column_width,
                    columns: columns.max(1) as usize,
                    leading,
                    left: vec![],
                };
            }
            Event::Page { number: page, left, lines, marks, spills: found, extents, .. } => {
                report.pages = page;
                report.geometry.left.push(left);
                for line in lines {
                    if let Some(excess) = line.excess {
                        overfull.push((report.lines.len(), excess));
                    }
                    report.lines.push(Line {
                        text: line.text,
                        rect: Rect { page, x: line.x, y: line.y - line.h, width: line.w, height: line.h + line.d },
                        file: line.tag.and_then(|t| run.files.get(&t)).cloned().unwrap_or_default(),
                        line: line.line.unwrap_or_default().max(0) as usize,
                        fill: line.last.then(|| ((line.reach / line.w.max(1.0)) * 1000.0).round() / 1000.0),
                        element: line.element.filter(|&id| id > 0),
                    });
                }
                for e in extents {
                    if let Some(element) = elements.get_mut(&e.id) {
                        element.rects.push(Rect { page, x: e.x0, y: e.y0, width: e.x1 - e.x0, height: e.y1 - e.y0 });
                    }
                }
                for m in marks {
                    if let Some(element) = elements.get_mut(&m.id) {
                        element.rects.push(Rect { page, x: m.x, y: m.y, ..Rect::default() });
                    }
                }
                spills.extend(found.into_iter().map(|s| (page, s)));
            }
        }
    }

    report.elements = elements.into_values().collect();
    anchor_floats(&mut report);
    attach_labels(&mut report, &run.memory, &mut sources);
    report_overflow(&mut report, &overfull, &spills, &mut sources);
    suggest_keys(&mut report, &run.memory);
    if run.timed_out {
        report.diagnostics.push(Diagnostic {
            severity: Severity::Error,
            code: "timeout",
            message: "typesetting was still running at the time limit and was stopped".into(),
            at: None,
            trace: vec![],
            help: vec!["look for a macro that expands to itself, or a loop with no exit".into()],
            seen: None,
        });
    }

    let made = run.pdf.is_some();
    if !made && !run.timed_out && report.diagnostics.iter().all(|d| d.severity != Severity::Error) {
        report.diagnostics.push(explain::no_pdf(&run.farewell));
    }

    drop_echoes(&mut report.diagnostics);
    report.diagnostics.sort_by_key(|d| d.severity);
    let mut seen = Vec::new();
    report.diagnostics.retain(|d| {
        let key = (d.code, d.message.clone(), d.at.as_ref().map(|p| (p.file.clone(), p.line, p.column)));
        !seen.contains(&key) && {
            seen.push(key);
            true
        }
    });
    report.ok = made && report.diagnostics.iter().all(|d| d.severity != Severity::Error);
    report
}

/// TeX recovers from a missing `$` by opening maths, then complains again at the
/// end of the paragraph that the maths never closed. Keep the first complaint.
fn drop_echoes(diagnostics: &mut Vec<Diagnostic>) {
    let mut opened: Option<String> = None;
    diagnostics.retain(|d| {
        if d.code != "math-outside-math" {
            return true;
        }
        let Some(at) = &d.at else { return true };
        let echo = at.text.trim().is_empty() && opened.as_ref() == Some(&at.file);
        opened = (!echo).then(|| at.file.clone());
        !echo
    });
}

/// TeX names project files `./chapters/intro.tex`.
fn tidy(file: &str) -> &str {
    file.trim_start_matches("./")
}

/// `\numberline {3.1}Some \emph {title}` is number 3.1, titled "Some title".
fn split_title(raw: &str) -> (String, String) {
    let raw = raw.replace("\\protect ", "").replace("\\ignorespaces ", "");
    match raw.trim().strip_prefix("\\numberline {").and_then(|rest| rest.split_once('}')) {
        Some((number, title)) => (plain(number), plain(title)),
        None => (String::new(), plain(&raw)),
    }
}

/// LaTeX source reduced to something a person would say aloud.
fn plain(tex: &str) -> String {
    let mut out = String::new();
    let mut chars = tex.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let mut command = false;
                while chars.next_if(|c| c.is_ascii_alphabetic()).is_some() {
                    command = true;
                }
                if command {
                    while chars.next_if_eq(&' ').is_some() {}
                } else if let Some(symbol) = chars.next() {
                    out.push(if symbol == '\\' { ' ' } else { symbol });
                }
            }
            '{' | '}' | '$' => {}
            '~' => out.push(' '),
            _ => out.push(c),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A float belongs with the last line of running text that comes before it in
/// the source.
fn anchor_floats(report: &mut Report) {
    let floating: Vec<usize> = report.elements.iter().filter(|e| e.floats()).map(|e| e.id).collect();
    let spans: Vec<(String, usize, usize)> =
        report.elements.iter().filter(|e| e.floats()).map(|e| (e.file.clone(), e.line, e.end_line)).collect();
    for element in report.elements.iter_mut().filter(|e| e.floats()) {
        element.anchor = report
            .lines
            .iter()
            .filter(|l| l.file == element.file && l.line > 0 && l.line <= element.line)
            .filter(|l| !l.element.is_some_and(|id| floating.contains(&id)))
            .filter(|l| !spans.iter().any(|(f, a, b)| *f == l.file && (*a..=*b).contains(&l.line)))
            .max_by_key(|l| (l.line, l.rect.page))
            .map(|l| l.rect.page);
    }
}

/// `\newlabel{key}{{number}{page}...}` as LaTeX recorded it.
pub fn labels(memory: &Memory) -> BTreeMap<String, (String, String)> {
    let mut labels = BTreeMap::new();
    for (path, bytes) in memory {
        if path.extension().is_none_or(|e| e != "aux") {
            continue;
        }
        for line in String::from_utf8_lossy(bytes).lines() {
            let Some((key, rest)) = line.strip_prefix("\\newlabel{").and_then(|l| l.split_once("}{")) else { continue };
            if key.ends_with("@cref") {
                continue;
            }
            let mut groups = groups(rest);
            let (number, page) = (groups.next().unwrap_or_default(), groups.next().unwrap_or_default());
            labels.insert(key.to_string(), (plain(&number), plain(&page)));
        }
    }
    labels
}

/// The brace groups at the top level of a string.
fn groups(text: &str) -> impl Iterator<Item = String> + '_ {
    let mut chars = text.chars();
    std::iter::from_fn(move || {
        chars.by_ref().find(|&c| c == '{')?;
        let mut depth = 1;
        let mut group = String::new();
        for c in chars.by_ref() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                break;
            }
            group.push(c);
        }
        Some(group)
    })
}

/// Give each label to the element whose source surrounds it, or else to the
/// heading above it.
fn attach_labels(report: &mut Report, memory: &Memory, sources: &mut Sources) {
    let known = labels(memory);
    let mut files: Vec<String> = report.elements.iter().map(|e| e.file.clone()).collect();
    files.sort();
    files.dedup();
    for file in files {
        for (i, text) in sources.lines(&file).iter().enumerate() {
            let line = i + 1;
            for part in uncommented(text).split("\\label{").skip(1) {
                let Some((key, _)) = part.split_once('}') else { continue };
                let Some((number, _)) = known.get(key) else { continue };
                let around = report
                    .elements
                    .iter_mut()
                    .filter(|e| e.file == file && !e.kind.starts_with("tabular") && e.kind != "tikzpicture")
                    .filter(|e| e.line <= line && (e.kind == "heading" || line <= e.end_line))
                    .max_by_key(|e| (e.kind != "heading", e.line));
                if let Some(element) = around {
                    if element.number.is_empty() {
                        element.number = number.clone();
                    }
                    if !element.labels.iter().any(|l| l == key) {
                        element.labels.push(key.to_string());
                    }
                }
            }
        }
    }
}

/// Everything that sticks out, reported once, by the largest thing it is part of.
fn report_overflow(report: &mut Report, overfull: &[(usize, f64)], spills: &[(usize, Spill)], sources: &mut Sources) {
    let g = report.geometry.clone();
    let mut found = Vec::new();
    let mut covered: Vec<Rect> = Vec::new();

    for e in &report.elements {
        let wide = e.floats()
            || ["equation", "align", "gather", "multline", "tabular", "tikzpicture"]
                .iter()
                .any(|k| e.kind.starts_with(k));
        if !wide {
            continue;
        }
        for r in &e.rects {
            let spans = e.kind.ends_with('*') && e.floats();
            let measure = if spans { g.width } else { g.column_width };
            let column = if spans { 0 } else { g.column_at(r.page, r.x + r.width / 2.0) };
            let left = g.left_of(r.page) + column as f64 * (g.width - g.column_width);
            let excess = r.right() - left - measure;
            // A point or so is optical: slanted glyphs and protruding punctuation.
            if excess < 2.0 || covered.iter().any(|c| c.page == r.page && c.y <= r.bottom() && r.y <= c.bottom()) {
                continue;
            }
            covered.push(*r);
            let text = sources.line(&e.file, e.line);
            found.push(explain::too_wide(
                &e.name(),
                excess,
                r.width,
                measure,
                Place { file: e.file.clone(), line: e.line, text, ..Place::default() },
                *r,
            ));
        }
    }
    for &(i, excess) in overfull {
        let line = &report.lines[i];
        if covered.iter().any(|c| c.page == line.rect.page && c.y <= line.rect.bottom() && line.rect.y <= c.bottom()) {
            continue;
        }
        let text = sources.line(&line.file, line.line);
        let at = Place { file: line.file.clone(), line: line.line, text, ..Place::default() };
        found.push(explain::overfull_line(&line.text, excess, at, line.rect));
    }
    for (page, spill) in spills.iter().filter(|(_, s)| s.excess >= 1.0) {
        if covered.iter().any(|c| c.page == *page && c.y - 1.0 <= spill.y && spill.y <= c.bottom() + 1.0) {
            continue;
        }
        let owner = spill.element.and_then(|id| report.elements.iter().find(|e| e.id == id));
        let at = owner.map(|e| Place {
            file: e.file.clone(),
            line: e.line,
            text: sources.line(&e.file, e.line),
            ..Place::default()
        });
        let seen = Rect { page: *page, x: spill.x, y: spill.y, width: spill.excess, height: 0.0 };
        found.push(explain::overfull_box(spill.excess, at, seen));
    }
    report.diagnostics.extend(found);
}

/// Point a dangling `\ref` at the label it most resembles.
fn suggest_keys(report: &mut Report, memory: &Memory) {
    let known = labels(memory);
    for d in report.diagnostics.iter_mut().filter(|d| d.code == "undefined-reference") {
        let Some(key) = d.message.split('`').nth(1) else { continue };
        let best = known.keys().map(|k| (explain::distance(key, k), k)).min();
        if let Some((_, k)) = best.filter(|(n, _)| *n <= (key.len() / 3).max(1)) {
            d.help = vec![format!("did you mean `{k}`?")];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_lose_their_markup() {
        let raw = r"\protect \numberline {2.1}{\ignorespaces Loss $x^2$ \textbf  {now} 5\%}";
        assert_eq!(split_title(raw), ("2.1".into(), "Loss x^2 now 5%".into()));
    }

    #[test]
    fn labels_come_from_the_aux_file() {
        let aux = br"\newlabel{eq:a}{{(3)}{7}{Title}{equation.3}{}}".to_vec();
        let memory = [("main.aux".into(), aux)].into();
        assert_eq!(labels(&memory)["eq:a"], ("(3)".to_string(), "7".to_string()));
    }
}
