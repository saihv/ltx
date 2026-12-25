# ltx

**LaTeX without the distribution.**

```sh
ltx paper.tex
```

That is all. There is no TeX to install first. `ltx` is one small binary that
behaves as if all of TeX Live were on your disk, and downloads each package the
first time a document opens it.

|  | A TeX distribution | ltx |
| --- | --- | --- |
| Install | Gigabytes, once a year | 6 MB, plus what you use |
| Missing package | Find it, install it, try again | Already there |
| Same result next year | Hope | `ltx.lock` |
| Something is wrong | Read the log | Read the answer |

The two-page [example paper](examples/paper) needs 26 MB of TeX Live. On two
cloud cores, with packages served from the same machine, it takes 8 s the first
time, 0.6 s after that, and 0.14 s when you edit it under `ltx --watch`.

## Install

`ltx` runs on macOS, Linux and Windows, on Intel and ARM. The same document and
the same `ltx.lock` use the same packages on all of them.

Download a binary from the releases page and put it on your `PATH`, or build it:

```sh
cargo install --path .
```

For an agent, add it as an MCP server. In Claude Code:

```sh
claude mcp add ltx -- ltx mcp
```

## Use

| | |
| --- | --- |
| `ltx [paper.tex]` | Build. Add `--watch` to keep building. |
| `ltx look` | Where did everything land? With `--limit 8`: how far over am I? |
| `ltx try` | What would these edits do? |
| `ltx sync` | Download everything in `ltx.lock`, to work offline. |
| `ltx mcp` | All of this, for an agent. |

Everything but `sync` and `mcp` takes `--json`.

### Errors are answers

![A broken document, explained](docs/build.svg)

### Pages are data

`ltx` knows where every line, float and heading landed. So it can tell you how
many lines to lose, and which paragraphs would give one back for a word or two.

![Lines over the limit, and where to find them](docs/look.svg)

### Edits are questions

`ltx try` builds several edits at once and says what each would change. It never
writes to your files, so an agent can explore before it commits.

![Four edits compared](docs/try.svg)

## The lock

`ltx` writes a file beside your document. Commit it.

```toml
edition = "2025"
index = "9866c1c0…"
packages = ["amsmath", "booktabs", …]
```

An edition is a year of TeX Live that will never change again. The digest pins
its index, the index pins a checksum for every package, and so two short lines
pin everything. The list of packages is there to download them all at once.

## How it works

**TeX asks, ltx answers.** LuaTeX lets a program answer every question it has
about files. [`resolve.lua`](src/resolve.lua) sends each one to `ltx`, which looks
it up in the index, fetches the package if it must, and replies with a path. There
are no search paths, no filename databases and no installed state to go stale.

**Engines wait for you.** `--watch` and `mcp` keep engines that have already run
your preamble and are parked at `\begin{document}`, waiting for the body.

**Nothing parses the log.** [`look.lua`](src/look.lua) hooks TeX's error handler
and reads finished pages as they ship. It adds nothing to your document: the tests
compare raw PDF page streams with and without it, byte for byte.

**pdfLaTeX documents stay pdfLaTeX documents.** The engine is always LuaTeX, but
unless your preamble asks for LuaLaTeX, `ltx` gives it pdfLaTeX's fonts and
encodings. In the example paper every line breaks where pdfLaTeX breaks it. With
`microtype` and other fonts a word may wrap differently, so check the final
version with your publisher's engine.

## Limits

- **It is not a sandbox.** Shell escape is off, but documents can run Lua. Treat a
  stranger's `.tex` as you would a stranger's script.
- **No shell escape** means no `minted`.
- **pdfTeX-only and XeTeX-only documents** may not build: the engine is LuaTeX.
- **OpenType fonts** load by file name, such as `texgyretermes-regular.otf`, from
  TeX Live or from beside your document. Family names do not work yet.
- **Files must live beside or below the main file.** `../figures` is out of reach.
- **Accented letters in `\label` and `\cite` keys** fail in pdfLaTeX documents.
- **Linux** needs glibc, as TeX Live's own programs do. Alpine does not have it.

## Contributing

`cargo test` runs everything and needs no TeX. To work offline or go easy on the
archive, turn an installed TeX Live into a mirror with
[`tests/mirror.py`](tests/mirror.py) and point `LTX_MIRROR` at it.

The most useful thing you can send is a document that `ltx` builds wrongly or
explains badly.

`ltx` stands on [TeX Live](https://tug.org/texlive/) and on the University of Utah
archive that keeps its past editions. MIT licensed.
