# The engine

A typesetting engine in Rust, on its way to replacing the ones `ltx` fetches today.
`ltx` does not use it yet.

It is not a rewrite from memory. `knuth/translate.py` reads `knuth/tex.web`, the
program as Knuth published it, applies `knuth/ltx.ch`, and writes `src/tex.rs`.
`src/host.rs` adds what his source leaves to each machine: memory words, files, the
terminal. All state is in one struct, so a running TeX can be copied and resumed.

    python3 knuth/translate.py src/tex.rs knuth/tex.web knuth/etex.ch knuth/ltx.ch
    cargo test                      # his torture test
    cargo test --features single    # the same, to the last digit

**Works:** Knuth's TeX, complete. It passes TRIP.
**Not yet:** the e-TeX and pdfTeX additions that LaTeX needs, PDF output, the clock
(every day is 4 July 1776).

`tex.web` and `etex.ch` are unmodified and carry their own terms: copy them freely, but
change them only through change files. Nothing here is taken from pdfTeX, which is GPL.
The files in `tests/trip` are Knuth's too. Everything else is MIT.
