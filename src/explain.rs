//! TeX says what it tripped over. This says what is wrong and what to do.

use crate::report::{Diagnostic, Place, Rect, Severity};

/// Commands people use before loading the package that defines them.
const HOMES: &[(&str, &str)] = &[
    ("includegraphics", "graphicx"),
    ("resizebox", "graphicx"),
    ("scalebox", "graphicx"),
    ("rotatebox", "graphicx"),
    ("toprule", "booktabs"),
    ("midrule", "booktabs"),
    ("bottomrule", "booktabs"),
    ("cmidrule", "booktabs"),
    ("href", "hyperref"),
    ("url", "url"),
    ("autoref", "hyperref"),
    ("texorpdfstring", "hyperref"),
    ("cref", "cleveref"),
    ("Cref", "cleveref"),
    ("crefname", "cleveref"),
    ("citep", "natbib"),
    ("citet", "natbib"),
    ("citeauthor", "natbib"),
    ("citeyear", "natbib"),
    ("textcite", "biblatex"),
    ("parencite", "biblatex"),
    ("printbibliography", "biblatex"),
    ("addbibresource", "biblatex"),
    ("text", "amsmath"),
    ("eqref", "amsmath"),
    ("dfrac", "amsmath"),
    ("tfrac", "amsmath"),
    ("binom", "amsmath"),
    ("DeclareMathOperator", "amsmath"),
    ("operatorname", "amsmath"),
    ("intertext", "amsmath"),
    ("boldsymbol", "amsmath"),
    ("mathbb", "amssymb"),
    ("mathfrak", "amssymb"),
    ("lesssim", "amssymb"),
    ("gtrsim", "amssymb"),
    ("triangleq", "amssymb"),
    ("blacksquare", "amssymb"),
    ("checkmark", "amssymb"),
    ("varnothing", "amssymb"),
    ("nexists", "amssymb"),
    ("bm", "bm"),
    ("coloneqq", "mathtools"),
    ("DeclarePairedDelimiter", "mathtools"),
    ("mathclap", "mathtools"),
    ("textcolor", "xcolor"),
    ("color", "xcolor"),
    ("definecolor", "xcolor"),
    ("colorbox", "xcolor"),
    ("rowcolor", "colortbl"),
    ("multirow", "multirow"),
    ("makecell", "makecell"),
    ("subcaption", "subcaption"),
    ("captionof", "caption"),
    ("captionsetup", "caption"),
    ("SI", "siunitx"),
    ("si", "siunitx"),
    ("qty", "siunitx"),
    ("unit", "siunitx"),
    ("num", "siunitx"),
    ("tikz", "tikz"),
    ("usetikzlibrary", "tikz"),
    ("lstinputlisting", "listings"),
    ("lstset", "listings"),
    ("sout", "ulem"),
    ("uline", "ulem"),
    ("enquote", "csquotes"),
    ("lipsum", "lipsum"),
    ("blindtext", "blindtext"),
    ("algorithmic", "algpseudocode"),
    ("State", "algpseudocode"),
    ("Require", "algpseudocode"),
    ("xspace", "xspace"),
    ("setlist", "enumitem"),
    ("newlist", "enumitem"),
    ("geometry", "geometry"),
    ("ce", "mhchem"),
    ("todo", "todonotes"),
    ("FloatBarrier", "placeins"),
    ("cancel", "cancel"),
    ("slashed", "slashed"),
    ("theoremstyle", "amsthm"),
];

const ENVIRONMENTS: &[(&str, &str)] = &[
    ("align", "amsmath"),
    ("align*", "amsmath"),
    ("equation*", "amsmath"),
    ("gather", "amsmath"),
    ("gather*", "amsmath"),
    ("multline", "amsmath"),
    ("cases", "amsmath"),
    ("pmatrix", "amsmath"),
    ("bmatrix", "amsmath"),
    ("split", "amsmath"),
    ("proof", "amsthm"),
    ("tikzpicture", "tikz"),
    ("tabularx", "tabularx"),
    ("longtable", "longtable"),
    ("subfigure", "subcaption"),
    ("subtable", "subcaption"),
    ("wrapfigure", "wrapfig"),
    ("lstlisting", "listings"),
    ("minted", "minted"),
    ("algorithm", "algorithm"),
    ("algorithmic", "algpseudocode"),
    ("algorithm2e", "algorithm2e"),
    ("multicols", "multicol"),
    ("comment", "comment"),
    ("adjustbox", "adjustbox"),
    ("threeparttable", "threeparttable"),
];

fn home(table: &[(&str, &'static str)], name: &str) -> Option<&'static str> {
    table.iter().find(|(command, _)| *command == name).map(|(_, package)| *package)
}

pub fn error(said: &str, context: &str, command: Option<String>, similar: Vec<String>, mut at: Place) -> Diagnostic {
    let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    let trace = trace(context);
    let quoted = said.split(['`', '\'']).nth(1).unwrap_or_default().to_string();
    let mut help = Vec::new();

    let (code, message) = if let Some(name) = &command {
        if let Some(package) = home(HOMES, name) {
            help.push(format!("add \\usepackage{{{package}}} to the preamble"));
        } else if !similar.is_empty() {
            let names: Vec<_> = similar.iter().map(|s| format!("`\\{s}`")).collect();
            help.push(format!("did you mean {}?", names.join(", ")));
        }
        ("undefined-command", format!("`\\{name}` is not defined"))
    } else if said.contains("Environment ") && said.ends_with("undefined") {
        let name = said.split("Environment ").nth(1).and_then(|s| s.split(' ').next()).unwrap_or_default().to_string();
        help.extend(home(ENVIRONMENTS, &name).map(|p| format!("add \\usepackage{{{p}}} to the preamble")));
        ("undefined-environment", format!("there is no environment called `{name}`"))
    } else if said.contains("ended by \\end{") {
        ("mismatched-environment", said.trim_start_matches("LaTeX Error: ").to_string())
    } else if said.contains("not found") && said.contains("File `") {
        if let Some((stem, _)) = quoted.split_once("-eps-converted-to") {
            help.push("the file is damaged, or is not really EPS; export it again, or as PDF".into());
            locate(&mut at, Some(stem), context);
            let message = format!("cannot draw `{stem}.eps`");
            return Diagnostic {
                severity: Severity::Error,
                code: "bad-figure",
                message,
                at: Some(at),
                trace,
                help,
                seen: None,
            };
        }
        let package = quoted.strip_suffix(".sty").or(quoted.strip_suffix(".cls"));
        help.push(match package {
            Some(_) => "nobody publishes it; put the file beside your document".into(),
            None => "paths are relative to the main file".into(),
        });
        (if package.is_some() { "missing-package" } else { "missing-file" }, format!("cannot find `{quoted}`"))
    } else if said.starts_with("Missing $ inserted") {
        help.push("wrap the maths in $...$, or write a literal underscore as \\_".into());
        ("math-outside-math", "this only works in math mode".into())
    } else if said.starts_with("Double s") {
        help.push("group with braces: a_{b_c}, not a_b_c".into());
        ("double-script", said.replace("Double", "two").replace("script", "scripts on one symbol"))
    } else if said.starts_with("Runaway")
        || said.starts_with("File ended while scanning")
        || said.starts_with("Paragraph ended before")
    {
        help.push("an argument was never closed; look for a missing }".into());
        ("unclosed-argument", said.clone())
    } else if said.starts_with("Too many }") || said.starts_with("Extra }") {
        ("unbalanced-brace", "a } here closes nothing".into())
    } else if said.starts_with("Missing } inserted") || said.starts_with("Missing { inserted") {
        ("unbalanced-brace", said.clone())
    } else if let Some(c) = said.split("Unicode character ").nth(1).and_then(|s| s.split(' ').next()) {
        help.push(format!(
            "write it as a command, or give it one with \\DeclareUnicodeCharacter; {c} is not in the usual fonts"
        ));
        ("unknown-character", format!("no way to print `{c}`"))
    } else if said.starts_with("Misplaced alignment tab") {
        help.push("write a literal ampersand as \\&".into());
        ("misplaced-ampersand", "& outside a table or alignment".into())
    } else if said.starts_with("Extra alignment tab") {
        help.push("this row has more cells than the table has columns".into());
        ("too-many-cells", "more & than columns".into())
    } else if said.starts_with("You can't use `macro parameter character #'") {
        help.push("write a literal hash as \\#".into());
        ("stray-hash", "# outside a macro definition".into())
    } else if said.starts_with("Undefined control sequence") {
        ("undefined-command", "an undefined command".into())
    } else if said.starts_with("Emergency stop") || said.contains("Fatal error") {
        ("fatal", "TeX gave up here".into())
    } else if said.is_empty() {
        ("tex", "TeX reported an error without a message".into())
    } else if said.starts_with("LaTeX Error: ") {
        ("latex", said.trim_start_matches("LaTeX Error: ").to_string())
    } else if said.contains("fontspec Error: The font") {
        help.push("name the font's file, such as texgyretermes-regular.otf; family names are not supported yet".into());
        ("missing-font", said.split("Error: ").nth(1).unwrap_or(&said).to_string())
    } else if said.starts_with("Package ") || said.starts_with("Class ") {
        ("package", said.clone())
    } else {
        ("tex", said.clone())
    };

    let needle = match (&command, code) {
        (Some(name), _) => Some(format!("\\{name}")),
        (_, "undefined-environment" | "missing-file" | "unknown-character") => {
            message.split('`').nth(1).map(String::from)
        }
        (_, "missing-package") => message.split(['`', '.']).nth(1).map(String::from),
        _ => None,
    };
    // A mistake inside a macro is seen at the call.
    let call = trace.iter().find(|name| at.text.contains(name.as_str())).cloned();
    let needle = needle.filter(|n| at.text.contains(n.as_str())).or(call);
    locate(&mut at, needle.as_deref(), context);
    Diagnostic {
        severity: Severity::Error,
        code,
        message,
        at: Some(at).filter(|p| p.line > 0),
        trace,
        help,
        seen: None,
    }
}

/// The engine stopped without raising an error, usually while writing the PDF.
pub fn no_pdf(farewell: &[String]) -> Diagnostic {
    let reason = farewell.iter().rev().find(|l| l.contains("error") && !l.contains("==>")).or(farewell.last());
    let reason = reason.map_or("it gave no reason", |l| l.trim_start_matches(['!', ' ']));
    Diagnostic {
        severity: Severity::Error,
        code: "no-pdf",
        message: format!("typesetting stopped before the PDF was finished: {reason}"),
        at: None,
        trace: vec![],
        help: vec![],
        seen: None,
    }
}

/// Warnings worth passing on. Reminders to rerun are ours to act on, and
/// summaries repeat what was already said.
pub fn warning(raw: &str, mut at: Place) -> Option<Diagnostic> {
    let raw = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let message = match raw.rfind(" on input line ") {
        Some(end) => &raw[..end],
        None => &raw,
    };
    const NOISE: &[&str] =
        &["Rerun", "rerun", "There were undefined", "There were multiply", "Label(s) may have changed", "has changed"];
    if NOISE.iter().any(|n| message.contains(n)) {
        return None;
    }
    let body = message.split_once("Warning: ").map_or(message, |(_, body)| body).trim_end_matches('.');
    let key = body.split(['`', '\'']).nth(1).unwrap_or_default().to_string();
    let mut help = Vec::new();
    let (code, text) = if body.starts_with("Reference `") {
        ("undefined-reference", format!("no label called `{key}`"))
    } else if body.starts_with("Citation `") {
        help.push("check the key against your .bib file".into());
        ("undefined-citation", format!("no bibliography entry called `{key}`"))
    } else if body.starts_with("Label `") {
        ("duplicate-label", format!("the label `{key}` is defined more than once"))
    } else if body.starts_with("Float too large") {
        help.push("a float taller than the page is held back, along with every float after it".into());
        ("float-too-large", body.to_string())
    } else if body.contains("is wrong format version") {
        help.push("it was made for another version of biblatex: put the .bib file beside the document".into());
        ("stale-bibliography", body.to_string())
    } else if message.starts_with("PDF Warning") {
        ("incomplete-pdf", body.to_string())
    } else if message.contains("Font Warning") {
        ("font", body.to_string())
    } else {
        ("package-warning", message.replace("Package ", "").replace(" Warning:", ":"))
    };
    let severity = match code {
        "font" | "package-warning" => Severity::Note,
        _ => Severity::Warning,
    };
    let needle = (!key.is_empty() && code != "package-warning").then_some(key);
    locate(&mut at, needle.as_deref(), "");
    let at = (!at.file.is_empty() && at.line > 0).then_some(at);
    Some(Diagnostic { severity, code, message: text, at, trace: vec![], help, seen: None })
}

pub fn too_wide(name: &str, excess: f64, width: f64, measure: f64, at: Place, seen: Rect) -> Diagnostic {
    let scale = (measure / width * 100.0).floor() / 100.0;
    let help = match name.split(' ').next().unwrap_or_default() {
        "equation" | "align" | "gather" | "multline" => "break it with split or multline".to_string(),
        "tabular" | "Table" => "drop a column, tighten \\tabcolsep, or use tabularx".to_string(),
        _ => format!("scale it by {scale:.2} to fit"),
    };
    Diagnostic {
        severity: Severity::Warning,
        code: "too-wide",
        message: format!("{name} sticks out {excess:.1}pt"),
        at: Some(at),
        trace: vec![],
        help: vec![help],
        seen: Some(seen),
    }
}

pub fn overfull_line(text: &str, excess: f64, at: Place, seen: Rect) -> Diagnostic {
    let tail: String = {
        let words: Vec<&str> = text.split(' ').collect();
        words[words.len().saturating_sub(4)..].join(" ")
    };
    Diagnostic {
        severity: Severity::Warning,
        code: "overfull-line",
        message: format!("a line sticks out {excess:.1}pt, ending \"{tail}\""),
        at: (!at.file.is_empty()).then_some(at),
        trace: vec![],
        help: vec!["reword it, or allow a break with \\- or \\allowbreak".into()],
        seen: Some(seen),
    }
}

pub fn overfull_box(excess: f64, at: Option<Place>, seen: Rect) -> Diagnostic {
    Diagnostic {
        severity: Severity::Warning,
        code: "overfull-box",
        message: format!("a box sticks out {excess:.1}pt"),
        at,
        trace: vec![],
        help: vec![],
        seen: Some(seen),
    }
}

/// Find the column. Prefer the offending token itself; otherwise use the point
/// where TeX stopped reading, which its context shows by breaking the line.
fn locate(at: &mut Place, needle: Option<&str>, context: &str) {
    if let Some(needle) = needle {
        if let Some(byte) = at.text.find(needle) {
            at.column = Some(at.text[..byte].chars().count() + 1);
            at.width = Some(needle.chars().count());
            return;
        }
    }
    let marker = format!("l.{} ", at.line);
    let Some(read) = context.lines().rev().find_map(|l| l.strip_prefix(&marker)) else { return };
    let read = read.trim_start_matches("...");
    if let Some(byte) = at.text.find(read).filter(|_| !read.trim().is_empty()) {
        let end = at.text[..byte + read.len()].trim_end();
        let last = end.char_indices().last().map_or(0, |(i, _)| i);
        let start = end.rfind([' ', '\\', '{', '}', '$']).filter(|&i| i + 1 < end.len()).unwrap_or(last);
        let start = start + usize::from(end[start..].starts_with(' '));
        at.column = Some(end[..start].chars().count() + 1);
        at.width = Some(end[start..].chars().count().max(1));
    }
}

/// The user's own macros on TeX's expansion stack, outermost first.
fn trace(context: &str) -> Vec<String> {
    let mut frames: Vec<String> = context
        .lines()
        .filter_map(|line| {
            let name = line.strip_prefix('\\')?.split(|c: char| !c.is_alphabetic() && c != '@' && c != '_').next()?;
            let internal =
                name.is_empty() || name.contains(['@', '_']) || ["GenericError", "begin", "end"].contains(&name);
            let expanding = line.contains("->") || line.contains(" ...");
            (!internal && expanding).then(|| format!("\\{name}"))
        })
        .collect();
    frames.reverse();
    frames
}

/// Levenshtein distance, for keys a person typed.
pub fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (above + 1).min(row[j] + 1).min(diagonal + usize::from(x != *y));
            diagonal = above;
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(text: &str) -> Place {
        Place { file: "main.tex".into(), line: 6, text: text.into(), ..Place::default() }
    }

    #[test]
    fn points_at_the_misspelt_command() {
        let d =
            error("Undefined control sequence", "", Some("alhpa".into()), vec!["alpha".into()], place(r"$x + \alhpa$"));
        let at = d.at.unwrap();
        assert_eq!((d.code, at.column, at.width), ("undefined-command", Some(6), Some(6)));
        assert_eq!(d.help, [r"did you mean `\alpha`?"]);
    }

    #[test]
    fn knows_which_package_is_missing() {
        let d = error(
            "Undefined control sequence",
            "",
            Some("toprule".into()),
            vec!["bigtriangleup".into()],
            place(r"\toprule"),
        );
        assert_eq!(d.help, [r"add \usepackage{booktabs} to the preamble"]);
    }

    #[test]
    fn falls_back_to_where_tex_stopped() {
        let d = error("Double subscript", "\nl.6 so $a_b_\n             c$", None, vec![], place("so $a_b_c$"));
        assert_eq!(d.at.unwrap().column, Some(4));
        let d = error("Missing character", "\nl.6 \u{416}\n    \u{416}", None, vec![], place("\u{416}\u{416}"));
        assert_eq!(d.at.unwrap().column, Some(1));
    }

    #[test]
    fn traces_user_macros_only() {
        let context = "\n\\inner #1->\\fooo \n   {#1}\n\\outer #1->\\inner {#1}\n   \nl.6 \\outer{x}";
        assert_eq!(trace(context), ["\\outer", "\\inner"]);
    }

    #[test]
    fn reruns_are_not_news() {
        assert!(warning("LaTeX Warning: Label(s) may have changed. Rerun to get cross-references right.", place(""))
            .is_none());
    }
}
