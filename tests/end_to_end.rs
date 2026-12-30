//! These need no TeX installation. They download what they use from TeX Live,
//! or from the mirror that LTX_MIRROR names.

use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

fn ltx(args: &[&str], dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ltx")).args(args).current_dir(dir).output().unwrap()
}

fn workspace() -> TempDir {
    tempfile::Builder::new().prefix("ltx-test-").tempdir().unwrap()
}

fn project(files: &[(&str, &str)]) -> TempDir {
    let dir = workspace();
    for (name, text) in files {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    dir
}

fn build(dir: &Path) -> Value {
    read(&ltx(&["--json"], dir))
}

fn read(output: &Output) -> Value {
    let said = String::from_utf8_lossy(&output.stderr);
    serde_json::from_slice(&output.stdout).unwrap_or_else(|e| panic!("{e}: {said}"))
}

fn codes(report: &Value) -> Vec<&str> {
    report["diagnostics"].as_array().unwrap().iter().map(|d| d["code"].as_str().unwrap()).collect()
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().map(Result::unwrap) {
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn paper() -> TempDir {
    let dir = workspace();
    copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/paper"), dir.path());
    dir
}

/// Every stream in a PDF, in order.
fn streams(pdf: &[u8]) -> Vec<&[u8]> {
    let find = |from: usize, what: &[u8]| pdf[from..].windows(what.len()).position(|w| w == what).map(|i| from + i);
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(start) = find(at, b"stream\n") {
        let end = find(start, b"endstream").unwrap();
        found.push(&pdf[start + 7..end]);
        at = end + 9;
    }
    found
}

/// Nobody should have to know which engine a document needs.
#[test]
fn picks_the_engine() {
    let old = project(&[(
        "main.tex",
        "\\documentclass{article}\n\\begin{document}\nHi \\number\\pdftexversion\n\\end{document}\n",
    )]);
    let new = project(&[("main.tex", "\\documentclass{article}\n\\usepackage{fontspec}\n\\begin{document}\nHi \\directlua{tex.print(1)}\n\\end{document}\n")]);
    for dir in [old, new] {
        let report = build(dir.path());
        assert_eq!((&report["ok"], &report["pages"]), (&json!(true), &json!(1)), "{report}");
    }
}

/// What only the final PDF trips over is still explained and located.
#[test]
fn explains_errors_only_the_final_pdf_has() {
    let dir = project(&[
        ("main.tex", "\\documentclass{article}\n\\begin{document}\n\\input{one}\n\\end{document}\n"),
        ("one.tex", "Fine.\n\nFor all: \u{2200}x.\n"),
    ]);
    let report = build(dir.path());
    assert_eq!(report["ok"], false);
    let first = &report["diagnostics"][0];
    assert_eq!(
        (&first["code"], &first["at"]["file"], &first["at"]["line"]),
        (&json!("unknown-character"), &json!("one.tex"), &json!(3)),
        "{first}"
    );
}

const BOX: &str =
    "%!PS-Adobe-2.0\n%%BoundingBox: 100 200 250 300\n1 0 0 setrgbcolor 100 200 150 100 rectfill\nshowpage\n";

/// EPS figures need no converter, are cropped, and may be named either way.
#[test]
fn draws_eps_figures() {
    let dir = project(&[
        ("figs/box.eps", BOX),
        ("main.tex", "\\documentclass{article}\n\\usepackage{graphicx}\n\\begin{document}\n\\begin{figure}\\includegraphics{figs/box.eps}\\end{figure}\n\\begin{figure}\\includegraphics{figs/box}\\end{figure}\nText.\n\\end{document}\n"),
    ]);
    let report = build(dir.path());
    assert_eq!(codes(&report), [""; 0], "{report}");
    for figure in report["elements"].as_array().unwrap() {
        let size = (&figure["rects"][0]["width"], &figure["rects"][0]["height"]);
        assert_eq!((size.0.as_f64().unwrap().round(), size.1.as_f64().unwrap().round()), (150.0, 100.0), "{figure}");
    }

    fs::write(dir.path().join("figs/box.eps"), "this is not PostScript").unwrap();
    let report = build(dir.path());
    assert_eq!((&report["ok"], codes(&report)[0]), (&json!(false), "bad-figure"), "{report}");
}

/// Fonts that are only programs for Metafont are drawn, and can be read.
#[test]
fn draws_fonts_that_have_no_outlines() {
    let dir = project(&[(
        "main.tex",
        "\\documentclass{article}\n\\font\\old=ccr10\n\\begin{document}\n\\old Concrete\n\\end{document}\n",
    )]);
    let report = build(dir.path());
    assert_eq!((&report["ok"], codes(&report)), (&json!(true), vec![]), "{report}");
    let pdf = fs::read(dir.path().join("main.pdf")).unwrap();
    assert!(streams(&pdf).len() >= 9, "one for each letter, and the page");
}

/// What draws a font may be in a package that knows nothing of its metrics.
#[test]
fn no_letter_is_lost() {
    let text = |fonts: &[&str]| {
        let each = fonts.iter().map(|f| format!("{{\\font\\it={f} \\it ab}}\n"));
        format!("\\documentclass{{article}}\n\\begin{{document}}\n{}\\end{{document}}\n", each.collect::<String>())
    };
    let dir = project(&[
        (
            "main.tex",
            &text(&["eufm10", "eurm10", "eurmo10", "fplmr", "pplrc8r", "bchr8r", "putr8r", "ifsym10", "yfrak"]),
        ),
        ("lost.tex", &text(&["frimurer"])),
    ]);
    let report = read(&ltx(&["--json", "main.tex"], dir.path()));
    assert_eq!((&report["ok"], codes(&report)), (&json!(true), vec![]), "{report}");
    let report = read(&ltx(&["--json", "lost.tex"], dir.path()));
    assert_eq!(codes(&report), ["incomplete-pdf"], "TeX Live has no map for this one: {report}");
}

/// Microtype makes a font of every width of every font.
#[test]
fn every_one_of_many_fonts_is_drawn() {
    let dir = project(&[(
        "main.tex",
        "\\documentclass{article}
\\pdfcompresslevel=0 \\newcount\\n \\n=600
\\begin{document}
\\loop{\\font\\it=cmr10 at \\number\\n sp \\it a} \\advance\\n 1000\\ifnum\\n<599000 \\repeat
\\end{document}
",
    )]);
    assert_eq!(codes(&build(dir.path())), [""; 0]);
    let pdf = fs::read(dir.path().join("main.pdf")).unwrap();
    let drawn = String::from_utf8_lossy(&pdf).matches("[(a)]TJ").count();
    assert_eq!(drawn, 600);
}

/// A colour goes on from page to page, and says so before anything else on a page.
#[test]
fn coloured_pages_stay_on_the_paper() {
    let dir = project(&[(
        "main.tex",
        "\\documentclass{article}
\\usepackage{xcolor}
\\pdfcompresslevel=0 \\newcount\\n
\\begin{document}
\\color{red}
\\loop Line \\number\\n\\ of $\\frac{a}{b}$ \\textcolor{blue}{more}.\\par \\advance\\n 1 \\ifnum\\n<300 \\repeat
\\end{document}
",
    )]);
    let report = build(dir.path());
    assert_eq!((report["pages"].as_u64(), codes(&report)), (Some(7), vec![]), "{report}");
    let pdf = fs::read(dir.path().join("main.pdf")).unwrap();
    let mut tops = Vec::new();
    for page in streams(&pdf) {
        let page = String::from_utf8_lossy(page);
        let first = page.lines().find_map(|line| line.strip_suffix(" Td"));
        tops.extend(first.filter(|_| page.contains("(Line)")).map(|at| at.split(' ').nth(1).unwrap().to_string()));
    }
    assert_eq!(tops.len(), 7);
    assert!(tops[1..].iter().all(|top| *top == tops[1]), "{tops:?}");
}

/// Figures are pages of other PDFs, and stay as they were.
#[test]
fn a_figure_loses_nothing() {
    let figure = "%PDF-1.5
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj
2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] /Contents 4 0 R /Group << /S /Transparency /I true >>
/Resources << /ColorSpace << /C [/Indexed /DeviceRGB 1 (\x02ab\x02cd)] >> >> >> endobj
4 0 obj << /Length 28 >> stream
/C cs 1 sc 0 0 200 100 re f
endstream endobj
trailer << /Root 1 0 R >>
";
    let main = "\\documentclass{article}
\\usepackage{graphicx}
\\pdfcompresslevel=0
\\begin{document}
\\includegraphics[width=50bp]{figure}
\\end{document}
";
    let dir = project(&[("main.tex", main), ("figure.pdf", figure)]);
    let report = build(dir.path());
    assert_eq!(codes(&report), [""; 0], "{report}");
    let pdf = fs::read(dir.path().join("main.pdf")).unwrap();
    let pdf = String::from_utf8_lossy(&pdf);
    let form = pdf.split("/Subtype /Form").nth(1).unwrap().split("stream").next().unwrap();
    assert!(form.contains("/Matrix [1 0 0 1 0 0]") && form.contains("(\\002ab\\002cd)"), "{form}");
    assert_eq!(form.matches("/Group").count(), 1, "{form}");
    assert!(pdf.contains("q 1 0 0 1 0 0 cm\n/X"), "Apple's reader loses soft masks in a form of one by one");
}

/// LaTeX believes it may run some programs. It may not.
#[test]
fn documents_cannot_run_programs() {
    let ran = |dir: &Path| dir.join("ran").exists();
    let target = tempfile::Builder::new().prefix("ltx-test-").tempdir().unwrap();
    let mark = target.path().join("ran").display().to_string().replace('\\', "/");
    let shell = if cfg!(windows) { "cmd /c echo x >" } else { "touch" };
    let attempts = format!(
        r"\directlua{{
            pcall(os.execute, '{shell} {mark}')
            pcall(io.popen, '{shell} {mark}')
            pcall(os.spawn, {{'touch', '{mark}'}})
            pcall(os.exec, {{'touch', '{mark}'}})
            local ok, ffi = pcall(require, 'ffi')
            if ok and type(ffi) == 'table' and ffi.cdef then io.open('{mark}', 'w'):close() end
        }}"
    );
    let lua = project(&[(
        "main.tex",
        &format!("\\documentclass{{article}}\n\\begin{{document}}\nHi\n{attempts}\n\\end{{document}}\n"),
    )]);
    let tex = project(&[("main.tex", &format!("\\documentclass{{article}}\n\\begin{{document}}\nHi\n\\immediate\\write18{{{shell} {mark}}}\\input{{|\"{shell} {mark}\"}}\n\\end{{document}}\n"))]);
    for dir in [lua, tex] {
        ltx(&["."], dir.path());
        assert!(!ran(target.path()), "a document ran a program");
    }
}

/// Languages arrive like packages do.
#[test]
fn hyphenates_other_languages() {
    let paper = |language: &str, sentence: &str| {
        let body = sentence.repeat(6);
        project(&[(
            "main.tex",
            &format!("\\documentclass[twocolumn]{{article}}\n\\usepackage[T1]{{fontenc}}\n\\usepackage[{language}]{{babel}}\n\\begin{{document}}\n{body}\n\\end{{document}}\n"),
        )])
    };
    let french =
        "L'internationalisation progressive des logiciels complique vraisemblablement cette probl\u{e9}matique. ";
    let german = "Die Geschwindigkeitsbegrenzungen beeinflussen Verkehrsteilnehmerinnen selbstverst\u{e4}ndlich. ";
    let [dir, _] = [("french", french), ("ngerman", german)].map(|(language, sentence)| {
        let dir = paper(language, sentence);
        let report = build(dir.path());
        assert_eq!(codes(&report), [""; 0], "{report}");
        assert!(report["lines"].as_array().unwrap().iter().any(|l| l["text"].as_str().unwrap().ends_with('-')));
        dir
    });

    // The lock says so, for this document only: others here are not changed by it.
    let lock = |dir: &TempDir| fs::read_to_string(dir.path().join("ltx.lock")).unwrap();
    assert!(lock(&dir).contains("\"french\"") && lock(&dir).contains("\"hyphen-french\""), "{}", lock(&dir));
    let english = "\\documentclass{article}\n\\begin{document}\nHi\n\\end{document}\n";
    let other = project(&[("main.tex", english)]);
    build(other.path());
    assert!(!lock(&other).contains("french"), "{}", lock(&other));

    // Babel uses French here before it asks whether there is any.
    let old = paper("francais,english", "Hi. ");
    let report = build(old.path());
    assert!(report["ok"] == true && lock(&old).contains("\"french\""), "{report}");

    // An edit that brings a language is still made when LaTeX starts again to learn it.
    let edits = json!([{ "name": "german", "edits": [
        { "old": "\\begin{document}\nHi", "new": "\\usepackage[ngerman]{babel}\\begin{document}\nHi\\newpage Hallo" }
    ] }]);
    fs::write(other.path().join("edits.json"), edits.to_string()).unwrap();
    let trials: Value = read(&ltx(&["try", "-v", "edits.json", "--json"], other.path()));
    assert_eq!((&trials[0]["pages"], &trials[0]["introduced"]), (&json!(2), &Value::Null), "{trials}");
}

/// TeX Live has these fonts only as programs, not even with metrics.
#[test]
fn makes_cyrillic_fonts() {
    let dir = project(&[("main.tex", "\\documentclass{article}\n\\usepackage[T2A]{fontenc}\n\\usepackage[russian]{babel}\n\\begin{document}\n\u{416}\u{438}\u{432}\u{443}\n\\end{document}\n")]);
    let report = build(dir.path());
    assert_eq!(codes(&report), [""; 0], "{report}");
    assert_eq!(report["lines"][0]["text"], "\u{416}\u{438}\u{432}\u{443}");
    let lock = || fs::read_to_string(dir.path().join("ltx.lock")).unwrap();
    let first = lock();
    assert!(first.contains("\"lh\"") && first.contains("\"cm-super\""), "{first}");
    build(dir.path());
    assert_eq!(lock(), first);
}

/// Two-sided documents and line numbers in the margin must not read as overflow.
#[test]
fn margins_are_not_overflow() {
    let body = "\\begin{equation}a=b\\end{equation}\n\\newpage\n".repeat(3);
    let dir = project(&[(
        "main.tex",
        &format!("\\documentclass[twoside]{{article}}\n\\usepackage{{lineno}}\\linenumbers\n\\evensidemargin=0pt \\oddsidemargin=70pt\n\\begin{{document}}\n{body}\\end{{document}}\n"),
    )]);
    assert_eq!(codes(&build(dir.path())), [""; 0]);
}

/// The promise the whole design rests on: looking at a document does not
/// change it. Every drawing operator must be identical with and without us.
#[test]
fn the_probe_never_disturbs_the_layout() {
    let body = r"\begin{document}
\section{One}\label{a} See~\ref{a}, \ref{f} and \ref{t}. Some text that is long enough to wrap onto a
second line, with difficult words like supercalifragilistic and official affluence, and $a^2+b^2$.
\begin{figure}[t]\centering\fbox{A picture}\caption{A caption with $x$}\label{f}\end{figure}
\begin{equation} E = mc^2 \end{equation}
\begin{itemize}\item One\item Two\end{itemize}
\section*{Unnumbered}\section{Two \label{b}}
\begin{table}\caption{Before\index{x}\label{t}}\begin{tabular}{ll}a&b\\c&d\end{tabular}\end{table}
\begin{center}Centred\end{center}\subsection{Deeper} More text\footnote{A note.} here.\par\addvspace{12pt}
\tableofcontents\listoffigures
\end{document}
";
    for preamble in [
        r"\documentclass{article}",
        r"\documentclass[twocolumn]{article}\usepackage{amsmath,microtype,hyperref,cleveref}",
        r"\documentclass{IEEEtran}\usepackage{caption}",
        r"\documentclass{book}\usepackage{fontspec}",
        r"\documentclass{scrartcl}",
    ] {
        let plainly = if preamble.contains("fontspec") {
            r"\pdfvariable compresslevel=0 \pdfvariable objcompresslevel=0"
        } else {
            r"\pdfcompresslevel=0 \pdfobjcompresslevel=0"
        };
        let source = format!("{preamble}\n{plainly}\n{body}");
        let pages = |blindfold: bool| {
            let dir = project(&[("main.tex", &source)]);
            let mut command = Command::new(env!("CARGO_BIN_EXE_ltx"));
            if blindfold {
                command.env("LTX_BLINDFOLD", "1");
            }
            let output = command.arg(dir.path()).output().unwrap();
            fs::read(dir.path().join("main.pdf")).unwrap_or_else(|_| panic!("{preamble}: {output:?}"))
        };
        let (seen, unseen) = (pages(false), pages(true));
        assert!(streams(&seen).len() > 2);
        assert!(streams(&seen) == streams(&unseen), "{preamble}: the page streams differ");
    }
}

/// What we ask of LaTeX must not trip over what a paper does quietly.
#[test]
fn the_probe_brings_no_errors() {
    for package in ["", r"\usepackage{fontspec}"] {
        let dir = project(&[(
            "main.tex",
            &format!(
                r"\documentclass{{article}}{package}
\makeatletter
\def\author@{{\@latex@warning@no@line{{No author}}}}\xdef\kept{{\author@}}
\long\def\footnote#1{{\@ifnextchar[{{\@gobble}}{{\stepcounter{{footnote}}\footnotemark}}}}
\def\addcontentsline#1#2#3{{}}
\makeatother
\begin{{document}}
\section{{One\footnote{{A note.}} \label{{one}}}}
Text in \ref{{one}}.
\end{{document}}
"
            ),
        )]);
        let report = build(dir.path());
        assert_eq!(codes(&report), [""; 0], "{report}");
    }
}

/// A bibliography may be made from what is here, what TeX wrote and what TeX Live has.
#[test]
fn finds_every_bibliography() {
    let entry = "@article{k, author={Ann Author}, title={A Title}, year={2001}, journal=IEEE_J_AC}\n";
    let paper = |databases: &str| {
        format!("\\documentclass{{article}}\n\\begin{{document}}\nSee \\cite{{k}}.\n\\bibliographystyle{{plain}}\n\\bibliography{{{databases}}}\n\\end{{document}}\n")
    };
    let own = format!("\\begin{{filecontents}}{{own.bib}}\n{entry}\\end{{filecontents}}\n{}", paper("IEEEabrv,own"));
    let finished = "\\begin{thebibliography}{1}\n\\bibitem{k} Ann Author, finished.\n\\end{thebibliography}\n";
    for (files, expected) in [
        (vec![("main.tex", paper("IEEEabrv,./refs.bib")), ("refs.bib", entry.into())], "{IEEE} Trans"),
        (vec![("main.tex", own.clone())], "{IEEE} Trans"),
        (
            vec![("main.tex", own.replace("{article}\n\\begin", "{article}\\usepackage{fontspec}\n\\begin"))],
            "{IEEE} Trans",
        ),
        (vec![("main.tex", paper("IEEEabrv,lost")), ("main.bbl", finished.into())], "finished"),
    ] {
        let files: Vec<_> = files.iter().map(|(name, text)| (*name, text.as_str())).collect();
        let dir = project(&files);
        let report = build(dir.path());
        let lines = report["lines"].as_array().unwrap();
        let expected = expected.replace(['{', '}'], "");
        assert!(lines.iter().any(|l| l["text"].as_str().unwrap().contains(&expected)), "{report}");
        assert_eq!(report["ok"], true, "{report}");
    }
}

/// Without the database, an old bibliography is all there is. Biblatex cannot read it.
#[test]
fn says_when_a_bibliography_is_too_old() {
    let main = "\\documentclass{article}
\\usepackage[backend=bibtex]{biblatex}
\\addbibresource{lost.bib}
\\begin{document}
See \\cite{k}.
\\printbibliography
\\end{document}
";
    let old = "% $ biblatex auxiliary file $\n% $ biblatex bbl format version 3.0 $\n\\endinput\n";
    let report = build(project(&[("main.tex", main), ("main.bbl", old)]).path());
    assert!(codes(&report).contains(&"stale-bibliography"), "{report}");
}

/// Lists of all kinds are written in one pass and read in the next.
#[test]
fn makes_lists_of_listings() {
    for package in ["", r"\usepackage{fontspec}"] {
        let source = format!("\\documentclass{{article}}{package}\\usepackage{{listings}}\n\\begin{{document}}\n\\lstlistoflistings\n\\begin{{lstlisting}}[caption=Greeting]\nhello\n\\end{{lstlisting}}\n\\end{{document}}\n");
        let dir = project(&[("main.tex", &source)]);
        let report = build(dir.path());
        let lines = report["lines"].as_array().unwrap();
        assert!(lines.iter().any(|l| l["text"] == "1 Greeting 1"), "{report}");
    }
}

/// Apple's PDF reader is strict about fonts, and draws Helvetica for those it refuses.
#[cfg(target_os = "macos")]
#[test]
fn a_mac_can_show_the_fonts() {
    let draw = |pdf: &Path| {
        let picture = pdf.with_extension("bmp");
        let sips = Command::new("sips").args(["-s", "format", "bmp"]).arg(pdf).arg("--out").arg(&picture).output();
        assert!(sips.unwrap().status.success());
        fs::read(picture).unwrap()
    };
    for preamble in
        ["", r"\usepackage[T1]{fontenc}", r"\usepackage[T1]{fontenc}\usepackage{lmodern}", r"\usepackage{mathptmx}"]
    {
        let source = format!("\\documentclass{{article}}\\pdfobjcompresslevel=0\n{preamble}\n\\pagestyle{{empty}}\\begin{{document}}\nOffice affluence\n\\end{{document}}\n");
        let dir = project(&[("main.tex", &source)]);
        assert!(ltx(&["."], dir.path()).status.success(), "{preamble}");
        let pdf = dir.path().join("main.pdf");
        let right = draw(&pdf);
        // The same file with its fonts out of reach.
        let mut bytes = fs::read(&pdf).unwrap();
        let fonts: Vec<_> = (0..bytes.len()).filter(|&i| bytes[i..].starts_with(b"/FontFile")).collect();
        assert!(!fonts.is_empty(), "{preamble}");
        fonts.iter().for_each(|i| bytes[i + 1] = b'X');
        fs::write(&pdf, bytes).unwrap();
        assert!(draw(&pdf) != right, "{preamble}: the fonts are refused");
    }
}

#[test]
fn leaves_only_the_pdf_and_the_lock() {
    let dir = project(&[("main.tex", "\\documentclass{article}\n\\begin{document}\nHi\n\\end{document}\n")]);
    assert!(ltx(&["."], dir.path()).status.success());
    let mut names: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
    names.sort();
    assert_eq!(names, ["ltx.lock", "main.pdf", "main.tex"]);
}

/// What Windows does to files and folders must work everywhere.
#[test]
#[cfg(target_os = "macos")]
fn biber_starts_wherever_temporary_files_go() {
    let dir = project(&[
        (
            "main.tex",
            r"\documentclass{article}\usepackage[backend=biber]{biblatex}\addbibresource{refs.bib}
\begin{document}\cite{one}\printbibliography\end{document}",
        ),
        ("refs.bib", "@book{one, author={Ann Author}, title={A Title}, publisher={P}, year=2020}"),
    ]);
    let temporary = workspace();
    let mut command = Command::new(env!("CARGO_BIN_EXE_ltx"));
    let output = command.arg("--json").current_dir(dir.path()).env("TMPDIR", temporary.path()).output().unwrap();
    let report: Value = serde_json::from_slice(&output.stdout).expect("a report");
    assert_eq!(report["ok"], true, "{report}");
    assert!(report["lines"].to_string().contains("Ann Author"), "{report}");
}

#[test]
fn a_name_may_have_dots() {
    for package in ["times", "fontspec"] {
        let text = format!(
            "\\documentclass{{article}}\\usepackage{{{package}}}\\begin{{document}}
See \\cite{{one}}.\\bibliographystyle{{plain}}\\bibliography{{refs}}\\end{{document}}"
        );
        let entry = "@article{one, author={Ann Author}, title={A Title}, journal={J}, year=2020}";
        let dir = project(&[("draft.v2.tex", &text), ("refs.bib", entry)]);
        let report = build(dir.path());
        assert_eq!(report["ok"], true, "{report}");
        assert!(report["lines"].to_string().contains("Ann Author"), "{report}");
        assert!(dir.path().join("draft.v2.pdf").exists() && !dir.path().join("draft.pdf").exists());
    }
}

#[test]
fn letters_may_stand_out_where_none_can_stretch() {
    let dir = project(&[(
        "main.tex",
        r"\documentclass{article}\pdfprotrudechars=2 \pdfadjustspacing=2
\font\wide=cmr12 \pdffontexpand\wide 20 20 5
\font\plain=cmr10 \lpcode\plain`\^^L=-900 \rpcode\plain`\^^L=-900
\begin{document}{\wide Wide.}\par
\plain\hsize=60pt \tolerance=9999 The fi of fi and fi, so fi ofi fi bafi wafi fi of rafi tafi hi fi fi dafi fi fi.
\end{document}",
    )]);
    assert_eq!(build(dir.path())["pages"], 1);
}

#[test]
fn takes_the_lines_of_old_macs() {
    let dir = project(&[
        ("main.tex", "% A comment\r\\documentclass{old}\r\\begin{document}\rFine.\r\r\\oops\r\\end{document}\r"),
        ("old.cls", "% A class\r\\LoadClass{article}\r"),
    ]);
    let report = build(dir.path());
    assert_eq!(codes(&report), ["undefined-command"], "{report}");
    assert_eq!((&report["diagnostics"][0]["at"]["line"], &report["lines"][0]["text"]), (&json!(6), &json!("Fine.")));
}

#[test]
fn takes_crlf_and_awkward_paths() {
    let dir = project(&[
        (
            "My Papers/the paper.tex",
            "\\documentclass{article}\r\n\r\n\\begin{document}\r\n\\input{parts/one}\r\n\\end{document}\r\n",
        ),
        ("My Papers/parts/one.tex", "Fine.\r\n\r\n\\oops\r\n"),
    ]);
    let papers = dir.path().join("My Papers");
    let report: Value = serde_json::from_slice(&ltx(&["the paper.tex", "--json"], &papers).stdout).unwrap();
    assert_eq!(codes(&report), ["undefined-command"]);
    assert_eq!(report["diagnostics"][0]["at"]["file"], "parts/one.tex");
    assert_eq!(report["diagnostics"][0]["at"]["line"], 3);
    assert_eq!(report["lines"][0]["file"], "parts/one.tex");
    assert!(papers.join("the paper.pdf").exists());
}

#[test]
fn explains_what_is_wrong() {
    let source = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/broken/main.tex")).unwrap();
    let dir = project(&[("main.tex", &source)]);
    let report = build(dir.path());
    assert_eq!(report["ok"], false);
    assert_eq!(
        codes(&report),
        [
            "undefined-command",
            "undefined-command",
            "math-outside-math",
            "undefined-command",
            "undefined-command",
            "undefined-reference",
            "undefined-citation",
            "overfull-line",
        ]
    );
    let first = &report["diagnostics"][0];
    assert_eq!(first["at"]["line"], 9);
    assert_eq!(first["trace"], json!(["\\loss"]));
    assert_eq!(first["help"], json!(["did you mean `\\norm`?"]));
}

/// TeX also reads what is in no file. Then the place is where a file asked for it.
#[test]
fn errors_are_in_the_file_that_made_them() {
    let text = |packages: &str, body: &str| {
        format!(
            "\\documentclass{{article}}\n\\usepackage{{{packages}}}\n\\begin{{document}}\n{body}\n\\end{{document}}\n"
        )
    };
    let wide = "a".repeat(200);
    let dir = project(&[
        ("main.tex", &text("float", &format!("\\scantokens{{\\first}}\n\n\\scantokens{{{wide}}}\n\n\\second"))),
        ("missing.tex", &text("float,no-such-package", "Hi")),
    ]);
    let places = |file: &str| {
        let report = read(&ltx(&["--json", file], dir.path()));
        let all = report["diagnostics"].as_array().unwrap().iter();
        all.map(|d| (d["at"]["file"].to_string(), d["at"]["line"].as_u64().unwrap())).collect::<Vec<_>>()
    };
    let at = |file: &str, line| (format!("\"{file}\""), line);
    assert_eq!(places("main.tex"), [at("main.tex", 4), at("main.tex", 8), at("main.tex", 6)]);
    assert_eq!(places("missing.tex"), [at("missing.tex", 2)]);
}

#[test]
fn reports_even_when_tex_gives_up() {
    // A missing file and a fatal error must still produce a report.
    let dir = project(&[(
        "main.tex",
        "\\documentclass{article}\n\\usepackage{no-such-package}\n\\begin{document}\nHi\n\\end{document}\n",
    )]);
    let report = build(dir.path());
    assert_eq!(report["ok"], false);
    assert!(codes(&report).contains(&"missing-package"), "{report}");
}

#[test]
fn measures_a_paper_against_its_limit() {
    let dir = paper();
    let over: Value = serde_json::from_slice(&ltx(&["look", "--limit", "1", "--json"], dir.path()).stdout).unwrap();
    let under: Value = serde_json::from_slice(&ltx(&["look", "--limit", "2", "--json"], dir.path()).stdout).unwrap();
    assert!(over["over"].as_i64().unwrap() > 0);
    assert!(under["over"].as_i64().unwrap() < 0);
    assert!(over["cuts"].as_array().unwrap().iter().any(|c| c["tail"] == "his."));
}

struct Agent {
    child: std::process::Child,
    replies: BufReader<std::process::ChildStdout>,
    id: u64,
}

impl Agent {
    fn connect() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ltx"))
            .args(["mcp", "--warm", "1"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let replies = BufReader::new(child.stdout.take().unwrap());
        Self { child, replies, id: 0 }
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        let message = json!({ "jsonrpc": "2.0", "id": self.id, "method": method, "params": params });
        writeln!(self.child.stdin.as_mut().unwrap(), "{message}").unwrap();
        let mut line = String::new();
        self.replies.read_line(&mut line).unwrap();
        let reply: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["id"], self.id);
        reply["result"].clone()
    }

    fn call(&mut self, tool: &str, arguments: Value) -> Value {
        let result = self.ask("tools/call", json!({ "name": tool, "arguments": arguments }));
        let text = result["content"][0]["text"].as_str().unwrap();
        assert_eq!(result["isError"], false, "{text}");
        serde_json::from_str(text).unwrap()
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        self.child.wait().unwrap();
    }
}

#[test]
fn an_agent_can_try_edits_and_then_make_them() {
    let dir = paper();
    let path = dir.path().to_str().unwrap();
    let results = dir.path().join("sections/results.tex");
    let before = fs::read_to_string(&results).unwrap();

    let mut agent = Agent::connect();
    let hello = agent.ask("initialize", json!({ "protocolVersion": "2025-06-18", "capabilities": {} }));
    assert_eq!(hello["protocolVersion"], "2025-06-18");
    assert_eq!(agent.ask("tools/list", json!({}))["tools"].as_array().unwrap().len(), 5);
    assert_eq!(agent.call("build", json!({ "path": path }))["ok"], true);

    let edit = |old: &str, new: &str| json!([{ "file": "sections/results.tex", "old": old, "new": new }]);
    let trials = agent.call(
        "try",
        json!({ "path": path, "variants": [
            { "name": "shorten", "edits": edit("as part of his.", "in his.") },
            { "name": "break", "edits": edit("The pattern", "The \\nonsense{pattern}") },
            { "name": "miss", "edits": edit("not in the file", "") },
            { "name": "same", "edits": edit("The pattern", "The pattern") },
        ]}),
    );
    let trials = trials["trials"].as_array().unwrap();
    assert_eq!((&trials[0]["ok"], &trials[0]["lines"]), (&json!(true), &json!(-1)));
    assert_eq!(trials[1]["ok"], false);
    assert!(trials[2]["error"].as_str().unwrap().contains("does not occur"));
    assert_eq!(trials[3], json!({ "name": "same", "ok": true, "pages": 2, "lines": 0 }));
    assert_eq!(fs::read_to_string(&results).unwrap(), before, "a trial must not write");

    // An edit on disk reaches an engine that parked before it was made.
    fs::write(&results, before.replace("The pattern is", "The \\nonsense pattern is")).unwrap();
    let broken = agent.call("build", json!({ "path": path }));
    assert_eq!(broken["diagnostics"][0]["at"]["file"], "sections/results.tex");
}

/// A document written for pdfLaTeX must keep pdfLaTeX's lines. Checked where
/// pdfLaTeX and pdftotext happen to be installed.
#[test]
fn pdflatex_agrees() {
    let dir = paper();
    let theirs = workspace();
    copy(dir.path(), theirs.path());
    for program in ["pdflatex", "bibtex", "pdflatex", "pdflatex"] {
        let args: &[&str] = if program == "bibtex" { &["main"] } else { &["--interaction=nonstopmode", "main"] };
        if Command::new(program).args(args).current_dir(theirs.path()).output().is_err() {
            return;
        }
    }
    ltx(&["."], dir.path());
    let text = |dir: &Path| {
        let output = Command::new("pdftotext").args(["-layout", "main.pdf", "-"]).current_dir(dir).output().ok()?;
        let text = String::from_utf8(output.stdout).unwrap();
        Some(text.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>())
    };
    if let (Some(ours), Some(theirs)) = (text(dir.path()), text(theirs.path())) {
        assert_eq!(ours, theirs);
    }
}

/// The lock names what the document uses, and building again does not touch it.
#[test]
fn the_lock_is_stable() {
    let dir = paper();
    ltx(&["."], dir.path());
    let lock = fs::read_to_string(dir.path().join("ltx.lock")).unwrap();
    for package in ["booktabs", "natbib", "pgf"] {
        assert!(lock.contains(&format!("\"{package}\"")), "{lock}");
    }
    ltx(&["."], dir.path());
    assert_eq!(fs::read_to_string(dir.path().join("ltx.lock")).unwrap(), lock);
    assert!(ltx(&["sync"], dir.path()).status.success());

    // A lock made from another TeX Live is refused, not quietly rewritten.
    let index = lock.lines().find(|l| l.starts_with("index")).unwrap();
    fs::write(dir.path().join("ltx.lock"), lock.replace(index, "index = \"0000\"")).unwrap();
    let refused = ltx(&["."], dir.path());
    assert_eq!(refused.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("not the ones in ltx.lock"));
}

struct Watch(std::process::Child);
impl Drop for Watch {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn watch_project(dir: &TempDir) -> (Watch, std::sync::mpsc::Receiver<Value>) {
    let mut watch = Watch(
        Command::new(env!("CARGO_BIN_EXE_ltx"))
            .args(["--watch", "--json", "main.tex"])
            .current_dir(dir.path())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let stdout = watch.0.stdout.take().unwrap();
    let (send, recv) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for report in serde_json::Deserializer::from_reader(BufReader::new(stdout)).into_iter::<Value>() {
            if send.send(report.unwrap()).is_err() {
                break;
            }
        }
    });
    (watch, recv)
}

#[test]
fn watch_skips_unused_files_and_rechecks_added_and_removed_inputs() {
    let dir = project(&[
        ("unused.tex", "notes"),
        ("chapter.tex", "Chapter."),
        (
            "main.tex",
            r"\documentclass{article}
\begin{document}
\input{chapter}
\IfFileExists{bonus.tex}{\newpage\input{bonus}}{}
\end{document}",
        ),
    ]);
    let (_watch, recv) = watch_project(&dir);
    let next = || recv.recv_timeout(std::time::Duration::from_secs(90)).unwrap();
    let report = next();
    assert_eq!(report["ok"], true, "{report}");
    assert_eq!(report["pages"], 1);
    fs::write(dir.path().join("unused.tex"), "more notes").unwrap();
    assert!(matches!(
        recv.recv_timeout(std::time::Duration::from_millis(1300)),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout)
    ));
    fs::write(dir.path().join("chapter.tex"), r"Chapter.\newpage More.").unwrap();
    assert_eq!(next()["pages"], 2);
    fs::write(dir.path().join("bonus.tex"), "Bonus.").unwrap();
    assert_eq!(next()["pages"], 3);
    fs::remove_file(dir.path().join("bonus.tex")).unwrap();
    assert_eq!(next()["pages"], 2);
}

#[test]
fn watch_reloads_replaced_eps_and_recovers_from_bad_figure() {
    let dir = project(&[
        ("box.eps", BOX),
        (
            "main.tex",
            r"\documentclass{article}
\usepackage{graphicx}
\begin{document}
\includegraphics{box.eps}
\end{document}",
        ),
    ]);
    let (_watch, recv) = watch_project(&dir);
    let next = || recv.recv_timeout(std::time::Duration::from_secs(90)).unwrap();
    let replace = |contents: &str| {
        let tmp = dir.path().join("box.tmp");
        fs::write(&tmp, contents).unwrap();
        fs::rename(tmp, dir.path().join("box.eps")).unwrap();
    };
    assert_eq!(next()["ok"], true);
    let pdf = dir.path().join("main.pdf");
    let original = fs::read(&pdf).unwrap();
    replace("broken");
    assert!(codes(&next()).contains(&"bad-figure"));
    replace(&BOX.replace("1 0 0", "0 1 0"));
    assert_eq!(next()["ok"], true);
    assert_ne!(original, fs::read(pdf).unwrap());
}
