# What changes when ltx reuses painted pages?

The baseline is the saved release-profile binary from [the previous development round](https://github.com/saihv/ltx/commit/7cab8d82e6ca1eb36606f108b1c9d97577b722e5). It predates the final guard for repeated document markers in listings. Both builds used the release profile without PGO. For the earlier comparison with 0.1.0, see [the first optimization round](optimization.md).

## Results

Watch medians changed by 0–3%. Late Vision Transformer edits went from 85 to 72 ms, while late DeepSeek edits went from 68 to 70 ms. New-process edits were slower on DeepSeek and Gaussian Splatting.

Each pair is **before / after**, in milliseconds. Lower is better. Clean and new-process builds provide controls for the in-memory page cache.

| Paper | Clean | Edit, new process | Edit, watch |
| --- | ---: | ---: | ---: |
| Attention Is All You Need | 371 / 368 | 233 / 230 | 83 / 83 |
| Vision Transformer | 628 / 553 | 168 / 166 | 106 / 103 |
| DeepSeek-V2 | 1333 / 1272 | 376 / 385 | 212 / 207 |
| 3D Gaussian Splatting | 1358 / 1316 | 501 / 523 | 180 / 180 |
| Dark matter thesis | 2835 / 2865 | 992 / 977 | 732 / 726 |

### Watch by edit location

| Paper | Early | Middle | Late |
| --- | ---: | ---: | ---: |
| Attention Is All You Need | 83 / 83 | 60 / 57 | 129 / 128 |
| Vision Transformer | 139 / 141 | 106 / 103 | 85 / 72 |
| DeepSeek-V2 | 661 / 650 | 212 / 207 | 68 / 70 |
| 3D Gaussian Splatting | 326 / 325 | 180 / 180 | 131 / 131 |
| Dark matter thesis | 890 / 874 | 732 / 726 | 487 / 483 |

## What ltx can skip

- Watch mode records local files consulted by the pdfLaTeX engine. After a successful build, an edit to an unrelated existing file can skip compilation and PDF writing. New or removed files can change search order, including previously missing inputs. Those changes still trigger a build. So do EPS and bibliography edits.
- A checkpoint search shares file stamps across candidates, including failed lookups. Open files still need a matching prefix if their contents changed. Each new pass checks stamps again.
- A retained session can reuse the previous render of a page at the same position. It checks DVI, page dimensions, origin, fonts, compression settings, margins, literal bytes and figure placement. A page shipped again after an edit can match even when its allocation changed. Image content, links, resources and destinations are resolved against the current PDF.

A matching page saves PDF painting. TeX still runs from the last valid checkpoint through the rest of the document. Matching page appearance alone cannot establish that counters, pending floats, references or macro definitions have converged. The writer also still serializes a complete PDF. The five papers measure edits to actual inputs, so they do not exercise the unrelated-file shortcut.

## Measurement

We used an Apple M5 Pro running macOS 27.3.1, the [same archives and edit locations](README.md), and independent, warmed LaTeX format caches. An initial attempt shared a format directory and the binaries evicted each other's formats. We discarded that attempt and excluded the two warm-up builds. Each clean trial started with a fresh extraction and no document cache. The thesis retains its unresolved references.

Clean times are medians of three trials. New-process edits use one sequence of nine saves. Watch uses three independent sessions per binary per paper, each with three edits at each of three sites. We alternated build order. The table pools 27 saves per paper and the location table pools nine. Some tests ran during the first comparison. Checkpoint placement depends on elapsed time, so small differences can change sign between runs.

For each save, we staged the replacement outside the watched directory and renamed it atomically. Timing ran from process launch or save to exit or the watch completion message, polled every 2 ms. Verification ran outside the timer. We rejected empty or repaired PDFs, checked replacement words and compared extracted text and page counts. For initial watch and new-process PDFs and the first clean trial we also compared every page at 54 dpi. Most edited PDFs have text checks only.

The recorded checks matched across all 444 outputs.

## EPS checks

[WMAP](https://arxiv.org/abs/0803.0547) has 52 pages and 21 EPS figures. We checked that paper and a 22-page fixture combining the EPS files with a transparent PNG from Attention at 108 dpi, including all mixed-fixture edits. A separate [live replacement check](check_eps.py) changes the color and bounding box of an EPS figure, then restores it. It checks a cross-page link and compares all three pages with fresh builds at 144 dpi. The Rust suite also tests malformed EPS and recovery.

## Reproduce

Use Python 3.12 with PyMuPDF, trusted source archives named by arXiv ID with the .src extension, and a populated ltx package store. The script copies edition data into temporary folders and shares the installed package store. The [trial data](incremental.csv) includes startup rows excluded from the edit medians. For edit labels, the first digit identifies the site and the second identifies the replacement.

```sh
python3 benchmarks/incremental.py /path/to/before /path/to/after /path/to/papers > trials.csv
python3 benchmarks/check_eps.py /path/to/after
python3 benchmarks/optimization.py --incremental
```

The last command validates the checked-in data and prints the medians.
