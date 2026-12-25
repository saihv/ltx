# ltx

**LaTeX that just works.**

```sh
ltx paper.tex
```

You get `paper.pdf`. There is nothing to install first, nothing to configure and
nothing to choose. If your paper needs a package, a font or a language, it
arrives. EPS figures just work. If something is wrong, you are told what, where and how to fix it.

![A broken document, explained](docs/build.svg)

## Install

`ltx` is one file with nothing behind it. Download it for macOS, Linux or Windows
from the releases page and put it on your `PATH`. If you have
[uv](https://docs.astral.sh/uv/), you can skip even that:

```sh
uvx ltx paper.tex
```

To build it yourself, run `cargo install --path .`

For an agent, add it as an MCP server. In Claude Code:

```sh
claude mcp add ltx -- ltx mcp
```

## Use

| | |
| --- | --- |
| `ltx paper.tex` | Make the PDF. |
| `ltx --watch` | Keep making it as you write. |
| `ltx look --limit 8` | How far over the page limit am I, and what is cheapest to cut? |
| `ltx look` | Where did every heading and figure land? |
| `ltx try` | What would these edits do? Nothing is written. |
| `ltx sync` | Download everything this paper needs, for the plane. |
| `ltx mcp` | All of this, for an agent. |

![Lines over the limit, and where to find them](docs/look.svg)

![Four edits compared](docs/try.svg)

`ltx` writes one small file beside your paper, `ltx.lock`. Commit it, and the
paper builds the same for your coauthors, on any system, in any year.

## Speed

The two-page [example paper](examples/paper), on two cloud cores, with packages
served from the same machine:

| | |
| --- | --- |
| First paper ever, nothing on disk | 12 s |
| Again | 0.8 s |
| While you write, under `--watch` | 0.14 s |

## Limits

- Fonts load by file name, such as `texgyretermes-regular.otf`. Family names do
  not work yet.
- Packages that run other programs, such as `minted`, do not work.
- Files must sit beside or below the main file. `../figures` is out of reach.
- `ltx` is not a sandbox. Treat a stranger's `.tex` as you would their script.
- Linux needs glibc, so not Alpine.

## How it works

You do not need to know any of this.

**TeX asks, ltx answers.** `ltx` keeps an index of a frozen year of
[TeX Live](https://tug.org/texlive/), which says which package holds every file.
Its first engine, LuaTeX, lets a program answer each question it has about files.
[`resolve.lua`](src/resolve.lua) passes them to `ltx`, which fetches the package if
it must and replies with a path.

**One engine for questions, one for the PDF.** LuaTeX can say where every line
landed, so it finds the errors and takes the measurements. Most papers are written
for pdfTeX, and publishers run pdfTeX, so [`press.rs`](src/press.rs) makes the
final PDF with that. They run side by side. If a line falls differently in the
two, `ltx` says so. Documents that use OpenType fonts or Lua stay with LuaTeX.

**Builds wait for you.** `--watch` and `mcp` keep engines that have already read
your preamble and are parked at `\begin{document}`.

**Figures are drawn first.** Neither engine reads EPS, so
[`figures.rs`](src/figures.rs) turns it into PDF with
[stet](https://github.com/AndyCappDev/stet), a PostScript interpreter built into
`ltx`. There is no Ghostscript to install.

**Looking changes nothing.** [`look.lua`](src/look.lua) hooks TeX's error handler
and reads finished pages. The tests compare raw page streams with and without it,
byte for byte.

**Two lines pin everything.** The lock names an edition and the checksum of its
index. The index holds a checksum for every package.

## Contributing

`cargo test` runs everything and needs no TeX. To work offline or go easy on the
archive, turn an installed TeX Live into a mirror with
[`tests/mirror.py`](tests/mirror.py) and point `LTX_MIRROR` at it.

The most useful thing you can send is a document that `ltx` builds wrongly or
explains badly.

Thanks to TeX Live, and to the University of Utah for keeping its past editions.
MIT licensed.
