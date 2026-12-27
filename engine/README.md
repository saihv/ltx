# The engine

The typesetting engine inside `ltx`, in Rust. `ltx` uses it for every document written for
pdfLaTeX.

It is not a rewrite from memory. `knuth/translate.py` reads `knuth/tex.web`, the
program as Knuth published it, applies `knuth/ltx.ch`, and writes `src/tex.rs`.
`src/host.rs` adds what his source leaves to each machine: memory words, files, the
terminal. All state is in one struct, so a running TeX can be copied and resumed.

    python3 knuth/translate.py src/tex.rs knuth/tex.web knuth/etex.ch knuth/ltx.ch
    python3 knuth/translate.py src/mf.rs knuth/mf.web knuth/mf.ch
    cargo test                      # his torture test, and e-TeX's
    cargo test --features single    # the same, to the last digit

**Works:** TeX, e-TeX, and the pdfTeX primitives LaTeX needs. Unmodified LaTeX loads and
runs. Letter protrusion and font expansion (`microtype`) break lines as pdfTeX does.
PDFs with Type 1 and virtual fonts, links, bookmarks, and figures from PDF, PNG and JPEG.
`tests/compare.py` checks pages against pdfTeX's, dot by dot.

Fonts that have no outlines are drawn by `mf.rs`, Knuth's Metafont, translated in the same
way, at 1200 dots to the inch. Of 28 fonts compared with the original's output, 24 are the
same to the byte. The other four, all of the `cmsy` family, differ by a few dots.

A `Session` keeps TeX between runs, with checkpoints at `\begin{document}` and through
the body, and resumes from the last one that no change has touched. The first can be kept on disk.

**Not yet:** article threads, snapping, SyncTeX, OpenType and Lua.

pdfTeX's source was not opened for any of this. `primitives.rs` follows its documented
behaviour. `margins.rs` follows Hàn Thế Thành's published method and general knowledge of
how pdfTeX applies it, corrected by measuring what the program does. The oddities of pdfTeX that are reproduced on purpose are noted there.

`tex.web`, `etex.ch` and `mf.web` are unmodified and carry their own terms: copy them freely, but
change them only through change files. Nothing here is taken from pdfTeX, which is GPL.
The files in `tests/trip` are Knuth's too, and the e-TRIP input is Breitenlohner's. Everything else is MIT.
