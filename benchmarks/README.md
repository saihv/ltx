# Clean builds and rebuilds

[Development builds and page reuse](incremental.md)

[Clean builds](https://www.saihv.com/ltx/?workflow=clean#speed) · [Rebuilds](https://www.saihv.com/ltx/#speed) · [Clean trials](clean.csv) · [Rebuild trials](times.csv)

## Clean builds

How long does the first PDF take when the packages are already installed? Each trial starts a new process in a new extraction of the source archive. There is no warm-up build. We remove generated files such as the thesis archive’s .toc, .out, .brf and .synctex files. Submitted .bbl files stay because the projects use them as inputs. Each ltx run gets an empty cache directory with links to the package store and edition data only. No document snapshots, generated drawings or bibliography caches carry over.

We run three rounds per project, rotating which tool goes first. [clean.py](clean.py) uses the same one-shot commands as [rebuild.py](rebuild.py). Timing starts just before process launch and stops when the process returns. It includes all passes and PDF writing. Extraction and checks happen outside the timer. For each successful build we open the new PDF with PyMuPDF, reject repaired or empty documents, and rasterize every page at 18 dpi. These checks establish readability, not visual equivalence.

The chart reports the median of three successful builds in milliseconds. [clean.csv](clean.csv) uses the project keys below. Failed runs have no time or page count. Package downloads, installation and browser rendering are outside this comparison. Hardware and tool versions are the same as for rebuilds.

## Rebuilds

We changed one word three times at each of three locations per document. The website shows the median elapsed milliseconds at each location. Each tool got a fresh extraction of the same archived source and the same sequence of edits. We warmed each project with an untimed build, then kept the auxiliary files and package caches.

## Workloads

| Key | Project | What we edited |
| --- | --- | --- |
| A | [Attention Is All You Need](https://arxiv.org/abs/1706.03762v7) | Introduction, self-attention discussion, figure caption |
| V | [Vision Transformer](https://arxiv.org/abs/2010.11929v2) | Introduction and two appendix passages |
| D | [DeepSeek-V2](https://arxiv.org/abs/2405.04434v5) | Abstract, model description, evaluation prompt |
| G | [3D Gaussian Splatting](https://arxiv.org/abs/2308.04079v1) | Introduction, implementation, appendix after TikZ figures |
| T | [Cosmology thesis](https://arxiv.org/abs/2112.08201v1) | Introduction, primordial black holes, intergalactic medium |

The page shown for each edit is its location in the ltx PDF. The timing includes any extra passes triggered by the edit. For example, changing a caption can affect the list of figures. The thesis has 576 bibliography entries and unresolved references. Use it as a stress test only.

## Rebuild timing

Apple M5 Pro, macOS 27.3.1, ltx 0.1.0, latexmk 4.90 with pdfTeX 1.40.29 (TeX Live 2026), Tectonic 0.17.0. The tools use their own package versions and engines. We disabled BibTeX regeneration in latexmk to preserve the submitted bibliographies. Other tools used their normal build logic.

- Watch mode compares ltx --watch with latexmk -pvc using pdfLaTeX and no viewer. Both poll every 80 ms. We changed latexmk's default two-second interval so it would spend less time waiting to notice a save.
- One-shot mode starts a fresh process per edit and waits for exit. Tectonic ran with --untrusted. We did not time a single pdfTeX pass in isolation.
- The timer starts at atomic replacement of the source file. For a watcher it ends at the PDF completion message from ltx or the all-targets-up-to-date message from latexmk. We sampled log output every 3 ms. PDF text extraction runs outside the timer.
- We checked for the edited text in the PDF. This checks that a rebuild took place. It does not establish identical line breaks, reference resolution or visual fidelity. The original CLI and watch runs on the four papers used substring matching. The script now checks word boundaries to avoid matching part of an author’s name.
- These are local measurements on one machine. The test excludes editor rendering, network latency and the initial setup. No Overleaf measurements were taken. Small differences can reflect normal variation.

## Reproduce

Use an isolated environment for third-party TeX. Install the tools above, Python 3.12 and PyMuPDF. Run from a scratch directory with the arXiv source archives in a sibling directory named papers. Use the numeric IDs as filenames, for example 1706.03762.src. Check the archives against [the hashes](sources.sha256). Both scripts create temporary build trees and write per-tool logs into the working directory.

```sh
shasum -a 256 -c /path/to/benchmarks/sources.sha256
python /path/to/benchmarks/clean.py > clean-trials.csv
python /path/to/benchmarks/rebuild.py AVDGT watch pvc ltx latexmk tectonic > trials.csv
```

The rebuild script prints project key, workflow, zero-based edit location, zero-based trial, elapsed milliseconds, PDF pages and detected marker page. The published CSV uses descriptive paper names and one-based trials. Failed builds have no time.

## Compatibility notes

Tectonic stopped in pgfsys-pdftex.def for Vision Transformer, whose source specifies the pdftex graphics driver. For DeepSeek-V2, microtype rejected the tracking configuration under XeTeX. We left both projects unchanged.

We also tried [an earlier physics thesis](https://arxiv.org/abs/2104.13442). ltx reported errors loading packages inside a group, so we excluded it from timings.

Tectonic produced a 13-page PDF for 3D Gaussian Splatting, compared with 14 pages for ltx and pdfLaTeX. The page layouts differ. Its run includes BibTeX and conversion through xdvipdfmx. Treat these as workflow times, not a comparison of identical rendering tasks.

All three toolchains produced 274 pages for the thesis. Tectonic also warned about missing glyphs. The early, middle and late labels indicate relative order within the selected editable chapters. The actual ltx locations are pages 29, 81 and 176.

## Reading the results

Watch mode is where ltx benefits most. On DeepSeek-V2 the early edit took 754 ms with ltx and 1,325 ms with latexmk. The late edit took 105 ms with ltx and 1,324 ms with latexmk. Starting a fresh process changes the picture. For the same late edit, latexmk took 1,321 ms and ltx took 1,469 ms. Pick the workflow you use when comparing results.
