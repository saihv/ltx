# ltx

[![ci](https://github.com/saihv/ltx/actions/workflows/ci.yml/badge.svg)](https://github.com/saihv/ltx/actions/workflows/ci.yml)

**Stop waiting for LaTeX.** Rebuilds in as little as 0.02 seconds, in a 12 MB download
instead of TeX Live.
[See it in pictures](https://saihv.github.io/ltx/).

```sh
ltx paper.tex
```

`ltx` fetches the packages, fonts and languages your paper uses, and picks the engine. If
something is wrong, it shows the line and, where it can, the fix.

![A broken document, explained](https://raw.githubusercontent.com/saihv/ltx/main/docs/build.svg)

## Install

On macOS or Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/saihv/ltx/main/install.sh | sh
```

On Windows, or anywhere with Python:

```sh
pip install ltx
```

Without Python, unzip
[ltx for Windows](https://github.com/saihv/ltx/releases/latest/download/ltx-x86_64-pc-windows-msvc.zip).

To build it yourself you need [Rust](https://rustup.rs) and a C compiler:
`cargo install --git https://github.com/saihv/ltx ltx`

## Use

| | |
| --- | --- |
| `ltx paper.tex` | Make the PDF. |
| `ltx --watch` | Stay running, and make it again every time you save. |
| `ltx look` | Where did every heading and figure land? |
| `ltx look --limit 8` | How far over the page limit am I, and what is cheapest to cut? |
| `ltx try -v edits.json` | What would these edits do? Your files are not touched. |
| `ltx sync` | Download everything this paper needs, for the plane. |
| `ltx mcp` | All of this, for [your agent](#agents). |

Add `--json` to a build, `look` or `try` for something a program can read.

![Lines over the limit, and where to find them](https://raw.githubusercontent.com/saihv/ltx/main/docs/look.svg)

![Four edits compared](https://raw.githubusercontent.com/saihv/ltx/main/docs/try.svg)

`ltx` writes one small file beside your paper, `ltx.lock`, which pins every package it
used. Commit it, and your coauthors build with the same ones.

## Agents

`ltx mcp` is an MCP server that runs on your computer. In Claude Code, add it with:

```sh
claude mcp add ltx -- ltx mcp
```

In other agents, set `ltx mcp` as the command of an MCP server. The agent starts it, and
gets five tools:

| | |
| --- | --- |
| `build` | Make the PDF, and list what is wrong. |
| `try` | Compare several edits at once. |
| `budget` | Count the lines over a page limit, and find what is cheapest to cut. |
| `outline` | Say where every heading, figure and equation landed. |
| `page` | Read one page of the PDF: its text, and where each line came from. |

None of them edits your `.tex` files. Errors come back as data, not as a log. This is one,
shortened:

```json
{
  "message": "`\\nrom` is not defined",
  "at": { "file": "main.tex", "line": 9, "column": 14 },
  "trace": ["\\loss"],
  "help": ["did you mean `\\norm`?"]
}
```

## Speed

[See the latest development benchmarks](benchmarks/optimization.md) for clean builds and edits on five arXiv papers.
In pdfLaTeX watch mode, ltx uses faster lossless compression for PNGs that need decoding.
The PDF can be larger. Run `ltx` once for the usual compression.

Seconds to a finished PDF after an edit, on two cloud cores under Linux. With `--watch`,
`ltx` stays running and rebuilds every time you save, so it has less to do:

| | pdfTeX, one pass | `ltx` | `ltx --watch` |
| --- | --- | --- | --- |
| [Two-page example](https://github.com/saihv/ltx/tree/main/examples/paper) | 0.55 | **0.13** | **0.02** |
| 11-page paper, ACM template | 0.83 | **0.41** | **0.12** |

On an Apple M4 under macOS the two-page example takes **0.06** and **0.02**.

A new paper needs about three passes of pdfTeX, and BibTeX. `ltx` does all of that in its
first build, which took 0.8 s and 1.6 s for these two. The first paper you ever build also
waits for its packages: the example took 8 s on that Mac, from nothing to a PDF.

### Five arXiv papers

We built these with the command line and through Codex over MCP, without changing their
sources. All five have as many pages as the published PDFs.

| | Pages | Cached | After an edit |
| --- | --- | --- | --- |
| [Attention Is All You Need](https://arxiv.org/abs/1706.03762v7) | 15 | 219 ms | 393 ms |
| [Vision Transformer](https://arxiv.org/abs/2010.11929v2) | 22 | 157 ms | 556 ms |
| [QLoRA](https://arxiv.org/abs/2305.14314v1) | 26 | 217 ms | 551 ms |
| [DeepSeek-V2](https://arxiv.org/abs/2405.04434v5) | 52 | 380 ms | 1,374 ms |
| [3D Gaussian Splatting](https://arxiv.org/abs/2308.04079v1) | 14 | 479 ms | 1,416 ms |

This was `ltx` 0.1.0 on an Apple silicon Mac, without `--watch`. Cached is one repeat run
with `--json`. After an edit is the median of five one-word changes to the title. Both
include starting the program. First builds took 1 to 12 seconds with a shared package cache.
The same page count does not mean the same layout: some text in 3D Gaussian Splatting breaks
differently.

### Compared with Tectonic

Both fetch packages by themselves. [Tectonic](https://tectonic-typesetting.github.io/en-US/)
uses XeTeX. `ltx` can go on from a saved state, and gives agents tools to measure pages and
test edits.

After a one-word edit to the title of Attention Is All You Need, `ltx` 0.1.0 took 321 ms and
Tectonic 0.17.0 took 765 ms. That is one paper, in a separate test on the same Mac: the median
of three warm runs each of `ltx ms.tex` and `tectonic --untrusted ms.tex`.

## Limits

This is version 0.1. Its tests pass on macOS, Linux and Windows. Of 1,000 random papers
from arXiv, 896 came with LaTeX, and 851 of those (95%) built in full. We compared 39 of them, 918 pages, with the PDFs on arXiv: 814 pages (89%) look the same.

- OpenType fonts load by file name, such as `texgyretermes-regular.otf`. Family names do
  not work yet.
- Packages that run other programs, such as `minted`, do not work.
- Files must sit beside or below the main file. `../figures` is out of reach.
- `ltx` is not a sandbox. A document for pdfLaTeX can write no files and start no programs,
  but one can read files, and documents that use Lua can do more.
- Linux needs glibc for documents that use Lua, and for bibliographies. A Mac needs Apple's
  Command Line Tools for bibliographies made with `biber`.

## How it works

**TeX is inside.** Most papers are written for pdfLaTeX. `ltx` typesets them itself, with
[Knuth's own TeX](https://github.com/saihv/ltx/tree/main/engine), translated to Rust by a program and extended to run
today's LaTeX. On our test documents its pages match pdfTeX's, but for a few stray dots
in two of them.

**TeX asks, ltx answers.** `ltx` keeps an index of a frozen year of
[TeX Live](https://tug.org/texlive/), which says which package holds every file. When TeX
wants a file, `ltx` looks in your project, then fetches the package that has it.

**It goes on from where it was.** A running TeX is a value, so `ltx` puts copies aside: at
`\begin{document}`, and as the paper goes on. After an edit it starts from the last one
that the edit cannot have touched. The first is kept on disk for next time.

**Documents that use OpenType fonts or Lua** still go to LuaTeX, which arrives like a
package does.

**Figures are drawn first.** TeX does not read EPS, so
[`figures.rs`](https://github.com/saihv/ltx/blob/main/src/figures.rs) turns it into PDF with
[stet](https://github.com/AndyCappDev/stet), a PostScript interpreter built into
`ltx`. There is no Ghostscript to install.

**Old fonts too.** Some fonts, such as `bbm`, are programs for Metafont. That is inside
as well, translated the same way.

**Looking changes nothing.** `ltx` hears TeX's errors and reads its finished pages, in
[`look.rs`](https://github.com/saihv/ltx/blob/main/engine/src/look.rs) and [`look.lua`](https://github.com/saihv/ltx/blob/main/src/look.lua). The tests compare raw page streams with and without it,
byte for byte.

**Two lines pin everything.** The lock names an edition and the checksum of its
index. The index holds a checksum for every package.

## Contributing

`cargo test` runs everything and needs no TeX. To work offline or go easy on the
archive, turn an installed TeX Live into a mirror with
[`tests/mirror.py`](https://github.com/saihv/ltx/blob/main/tests/mirror.py) and point `LTX_MIRROR` at it.

The most useful thing you can send is a document that `ltx` builds wrongly or
explains badly.

Thanks to TeX Live, and to the University of Utah for keeping its past editions.
MIT licensed.
