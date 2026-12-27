//! EPS figures.
//!
//! Neither engine can draw PostScript. LaTeX's own answer is to run a converter
//! and include the PDF it leaves behind, under a name of its choosing. We leave
//! the PDF there first.

use crate::texlive::{cache_dir, write_whole};
use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

/// PostScript is a programming language, and a figure may never finish.
const LIMIT: Duration = Duration::from_secs(60);

/// Large enough that rounding to whole units cannot be seen.
const UNITS_PER_INCH: f64 = 7200.0;

/// Where LaTeX looks for the converted form of a figure, if it needs one.
pub fn converted_name(path: &Path) -> Option<PathBuf> {
    let extension = path.extension()?.to_str()?;
    if !extension.eq_ignore_ascii_case("eps") {
        return None;
    }
    let stem = path.file_stem()?.to_str()?;
    Some(path.with_file_name(format!("{stem}-{extension}-converted-to.pdf")))
}

/// The figure that a name like that is the converted form of, if it is there.
pub fn original(converted: &Path) -> Option<PathBuf> {
    let stem = converted.file_name()?.to_str()?.strip_suffix("-converted-to.pdf")?;
    let (name, extension) = stem.rsplit_once('-')?;
    let figure = converted.with_file_name(format!("{name}.{extension}"));
    (extension.eq_ignore_ascii_case("eps") && figure.is_file()).then_some(figure)
}

/// The PDF of an EPS figure, made once for each figure there is.
pub fn convert(eps: &[u8]) -> Result<Vec<u8>> {
    let digest = Sha256::digest(eps).iter().take(16).map(|b| format!("{b:02x}")).collect::<String>();
    let cached = cache_dir().join("ltx").join("figures").join(digest).with_extension("pdf");
    if let Ok(pdf) = fs::read(&cached) {
        return Ok(pdf);
    }
    let program = tidy(eps);
    let (sender, receiver) = channel();
    // On its own thread, so that a figure that crashes or hangs is only that.
    thread::Builder::new().stack_size(64 << 20).spawn(move || {
        let mut interpreter = stet::Interpreter::builder().no_icc().suppress_output().build();
        let _ = sender.send(interpreter.render_to_pdf(&program, UNITS_PER_INCH).map_err(|e| e.to_string()));
    })?;
    let pdf = match receiver.recv_timeout(LIMIT).context("the figure could not be drawn")? {
        Ok(mut pdf) if !pdf.is_empty() => {
            // It uses nothing newer than 1.5, which is all that TeX expects.
            if let Some(version) = pdf.get_mut(..8).filter(|v| *v == b"%PDF-1.7") {
                version.copy_from_slice(b"%PDF-1.5");
            }
            pdf
        }
        Ok(_) => bail!("the figure is empty"),
        Err(e) => bail!(e),
    };
    write_whole(&cached, &pdf)?;
    Ok(pdf)
}

/// Undo what stops a figure from being read as one: a preview wrapped around it,
/// a header that forgets to say it is EPS, a size given only at the end.
fn tidy(eps: &[u8]) -> Vec<u8> {
    let number = |at: usize| eps.get(at..at + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize);
    let body = match (eps.starts_with(&[0xC5, 0xD0, 0xD3, 0xC6]), number(4), number(8)) {
        (true, Some(start), Some(length)) => eps.get(start..start.saturating_add(length)).unwrap_or(eps),
        _ => eps,
    };
    let end =
        |from: usize| body[from..].iter().position(|b| matches!(b, b'\n' | b'\r')).map_or(body.len(), |i| from + i);
    let find = |what: &[u8], from: usize| body[from..].windows(what.len()).position(|w| w == what).map(|i| from + i);

    let first = if body.starts_with(b"%!") { end(0) } else { 0 };
    let mut out = b"%!PS-Adobe-3.0 EPSF-3.0".to_vec();
    if first == 0 {
        out.push(b'\n');
    }
    const KEY: &[u8] = b"%%BoundingBox:";
    if let Some(at) = find(KEY, first).filter(|&at| body[at..end(at)].ends_with(b"(atend)")) {
        if let Some(real) = find(KEY, end(at)) {
            out.extend_from_slice(&body[first..at]);
            out.extend_from_slice(&body[real..end(real)]);
            out.extend_from_slice(&body[end(at)..]);
            return out;
        }
    }
    out.extend_from_slice(&body[first..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_figures_as_latex_does() {
        assert_eq!(converted_name(Path::new("a/b.c.eps")), Some("a/b.c-eps-converted-to.pdf".into()));
        assert_eq!(converted_name(Path::new("a/B.EPS")), Some("a/B-EPS-converted-to.pdf".into()));
        assert_eq!(converted_name(Path::new("a/b.pdf")), None);
    }

    #[test]
    fn finds_the_figure_in_what_surrounds_it() {
        let plain = b"%!PS-Adobe-2.0\n%%BoundingBox: 0 0 9 9\nshowpage\n";
        let tidied = b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 9 9\nshowpage\n";
        assert_eq!(tidy(plain), tidied);

        let mut wrapped = vec![0xC5, 0xD0, 0xD3, 0xC6, 30, 0, 0, 0, plain.len() as u8, 0, 0, 0];
        wrapped.resize(30, 0);
        wrapped.extend(plain);
        wrapped.extend(b"preview");
        assert_eq!(tidy(&wrapped), tidied);

        let late = b"%!PS\n%%BoundingBox: (atend)\nx\n%%BoundingBox: 0 0 9 9\n";
        assert_eq!(tidy(late), b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 9 9\nx\n%%BoundingBox: 0 0 9 9\n");
    }
}
