//! Going on from a checkpoint must give just what starting again gives.

use engine::{File, Host, Kind, Now, Session, Tex, World};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Memory {
    files: Mutex<HashMap<String, Arc<[u8]>>>,
}

impl World for Memory {
    fn read(&self, name: &str, _: Kind) -> Option<File> {
        self.files.lock().unwrap().get(name).cloned().map(|bytes| File { name: name.into(), bytes })
    }
    fn write(&self, name: &str, bytes: &[u8]) -> bool {
        self.files.lock().unwrap().insert(name.into(), bytes.into());
        true
    }
    fn now(&self) -> Now {
        Now::utc(std::time::UNIX_EPOCH)
    }
    fn ask(&self) -> Option<Vec<u8>> {
        None
    }
    fn say(&self, _: &[u8]) {}
}

/// Just enough of a format to have documents and a file that is read back.
const FORMAT: &str = r"\catcode`\{=1 \catcode`\}=2 \catcode`\#=6 \let\stop=\end \pdfoutput=1 \batchmode
\countdef\page=0 \def\begin#1{\openin1=\jobname.aux \ifeof1 \else \closein1 \input \jobname.aux \fi \immediate\openout2=\jobname.aux }
\def\end#1{\immediate\write2{\def\noexpand\total{\number\page}}\immediate\closeout2 \stop}
\def\total{0}\def\p#1{\global\advance\page1 \shipout\vbox{\hrule height#1pt width\total pt}}
\dump
";

fn world() -> Arc<Memory> {
    world_with("")
}

fn world_with(more: &str) -> Arc<Memory> {
    let world = Arc::new(Memory::default());
    world.write("small.tex", FORMAT.replace("\\dump", &format!("{more}\\dump")).as_bytes());
    let mut tex = Tex::latex(world.clone());
    tex.host.typed = VecDeque::from([b"*\\input small".to_vec()]);
    tex.go();
    assert!(world.read("small.fmt", Kind::Format).is_some());
    world
}

fn document(pages: impl Iterator<Item = u32>) -> String {
    let body: String = pages.map(|p| format!("\\p{{{p}}}\n")).collect();
    format!("\\def\\preamble{{}}\n\\begin{{document}}\n{body}\\end{{document}}\n")
}

#[test]
fn a_checkpoint_is_as_good_as_a_start() {
    let kept = world();
    let mut session = Session::new(kept.clone(), "&small paper");
    for (n, pages) in [vec![1, 2, 3], vec![1, 2, 4], vec![5, 2, 4, 6], vec![5], vec![]].into_iter().enumerate() {
        let text = document(pages.iter().copied());
        kept.write("paper.tex", text.as_bytes());
        let outcome = session.typeset();
        assert_eq!((outcome.pages, outcome.unsettled), (pages.len(), false), "run {n}: {outcome:?}");
        if pages.is_empty() {
            continue;
        }
        let fresh = world();
        fresh.write("paper.tex", text.as_bytes());
        Session::new(fresh.clone(), "&small paper").typeset();
        let pdf = |w: &Memory| w.read("paper.pdf", Kind::Tex).unwrap().bytes;
        assert!(pdf(&kept) == pdf(&fresh), "run {n} is not what a fresh one gives");
    }
}

#[test]
fn a_change_in_the_preamble_is_noticed() {
    let world = world();
    let text = document(1..3);
    world.write("paper.tex", text.as_bytes());
    let mut session = Session::new(world.clone(), "&small paper");
    session.typeset();
    world.write("paper.tex", text.replace("\\def\\preamble{}", "\\def\\p#1{}").as_bytes());
    assert_eq!(session.typeset().pages, 0);
}

#[test]
fn a_host_can_be_made_without_a_session() {
    let mut tex = Tex::new(Host::new(world()), engine::Sizes::latex());
    tex.host.typed.push_back(b"\\end".to_vec());
    assert!(tex.go() <= 3);
}

/// Knuth's TeX has room for 255 kinds of hyphenation pattern in a language. German has more.
#[test]
fn a_language_may_have_many_patterns() {
    let letter = |n: u8| char::from(b'a' + n);
    let patterns: Vec<_> =
        (1..512).map(|n| [n / 64, n / 8 % 8, n % 8].map(|d| format!("{d}{}", letter(d as u8))).concat()).collect();
    let world = world_with(&format!("\\patterns{{{}}}\n", patterns.join("\n")));
    world.write("paper.tex", document(1..3).as_bytes());
    assert_eq!(Session::new(world, "&small paper").typeset().pages, 2);
}

/// Stretching the letters of a paper makes many fonts out of few.
#[test]
fn a_document_may_have_many_fonts() {
    let world = world();
    world.write("trip.tfm", include_bytes!("trip/trip.tfm"));
    let font =
        r"\global\advance\count1 1 \expandafter\font\csname f\number\count1\endcsname=trip at \number\count1 pt ";
    let fonts = format!(r"\def\more{{{font}\ifnum\count1<400 \expandafter\more\fi}}\more ");
    world.write("paper.tex", document(1..3).replacen('\n', &fonts, 1).as_bytes());
    assert_eq!(Session::new(world, "&small paper").typeset().pages, 2);
}

/// Papers may say how to hyphenate a whole dictionary.
#[test]
fn a_document_may_have_many_hyphenation_exceptions() {
    let world = world();
    let letters = || (b'a'..=b'z').map(char::from);
    let words: String = letters().flat_map(|a| letters().map(move |b| format!("{a}{b}-xyz "))).collect();
    let text = document(1..3).replacen('\n', &format!("\\hyphenation{{{words}}}\n"), 1);
    world.write("paper.tex", text.as_bytes());
    assert_eq!(Session::new(world, "&small paper").typeset().pages, 2);
}

#[test]
fn knows_what_pdftex_knows() {
    for text in [
        r"\pdfpxdimen=2pt \ifdim1.5px=3pt \else\wrong\fi",
        r"\pdfoptionpdfminorversion=7 \ifnum\pdfminorversion=7 \else\wrong\fi",
    ] {
        let world = world();
        world.write("paper.tex", document(1..3).replacen('\n', text, 1).as_bytes());
        assert_eq!(Session::new(world, "&small paper").typeset().history, 0, "{text}");
    }
}

/// LaTeX sets this parameter where it splits a page to see its marks.
#[test]
fn infinite_shrinkage_can_be_forgiven() {
    for (parameter, history) in [(0, 2), (1, 0)] {
        let world = world();
        let split = format!(
            r"\ignoreprimitiveerror={parameter} \setbox1=\vbox{{\hrule\vskip 0pt minus 1fil\hrule}}\setbox2=\vsplit1 to 9pt "
        );
        world.write("paper.tex", document(1..3).replacen('\n', &split, 1).as_bytes());
        assert_eq!(Session::new(world, "&small paper").typeset().history, history);
    }
}

#[test]
fn changes_in_nested_inputs_and_missing_files_match_fresh_runs() {
    let kept = world();
    let mut session = Session::new(kept.clone(), "&small paper");
    let main = document(1..4).replace("\\p{2}", "\\input chapter");
    let mut previous = None;
    for (height, extra) in [(2, false), (4, false), (4, true), (4, false)] {
        let fresh = world();
        for w in [&kept, &fresh] {
            w.write("paper.tex", main.as_bytes());
            w.write(
                "chapter.tex",
                b"\\input detail\n\\openin3=extra.tex \\ifeof3 \\else \\closein3 \\input extra \\fi\n",
            );
            w.write("detail.tex", format!("\\p{{{height}}}\n").as_bytes());
            if extra {
                w.write("extra.tex", b"\\p{5}\n");
            } else {
                w.files.lock().unwrap().remove("extra.tex");
            }
        }
        let result = session.typeset();
        assert_eq!(result.pages, if extra { 4 } else { 3 });
        Session::new(fresh.clone(), "&small paper").typeset();
        let pdf = |w: &Memory| w.read("paper.pdf", Kind::Tex).unwrap().bytes;
        let actual = pdf(&kept);
        assert!(actual == pdf(&fresh));
        assert!(previous.as_ref() != Some(&actual));
        previous = Some(actual);
    }
}
