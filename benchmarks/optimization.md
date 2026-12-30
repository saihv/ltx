# What changed since ltx 0.1.0?

Each cell shows **0.1.0 / development / development with PGO** in milliseconds. Lower is better. Compare within a column. The [release benchmarks](README.md) cover other compilers.

| Paper | Clean build | Edit, new process | Edit, watch |
| --- | ---: | ---: | ---: |
| Attention Is All You Need | 422 / 405 / 386 | 250 / 243 / 238 | 172 / 82 / 80 |
| Vision Transformer | 607 / 567 / 519 | 176 / 166 / 150 | 165 / 97 / 98 |
| DeepSeek-V2 | 1529 / 1404 / 1307 | 458 / 401 / 374 | 273 / 213 / 200 |
| 3D Gaussian Splatting | 1514 / 1420 / 1350 | 527 / 512 / 529 | 229 / 188 / 178 |
| Dark matter thesis | 3225 / 2902 / 2869 | 1040 / 993 / 937 | 896 / 773 / 681 |

## How we measured

We used the [same five archives and edit locations](README.md) on an Apple M5 Pro running macOS 27.3.1. Each clean trial started with a fresh extraction, empty document cache and installed packages. We took the median of three process runs. For edits, each mode started with its own initial build. We replaced a word three times at each of three locations, keeping earlier edits, and took the median of all nine saves per mode. The thesis still has unresolved references.

The clock started before launch for a fresh process or at the atomic save for watch. It stopped at process exit or the watch completion message, sampled every 2 ms. The development, PGO and release trials ran in separate blocks in that order. Some test runs overlapped the benchmarks. Treat small differences as noise. The final code also guards against repeated document markers inside listings.

The watcher now uses filesystem events with periodic checks. The engine keeps more checkpoints near a recent edit and handles common stored tokens directly. Watch mode uses faster lossless compression for decoded PNGs. On Attention the initial PDF grew from 1.50 to 1.80 MB in watch mode. A regular build still uses the usual compression.

## Checking the PDFs

Run `python3 benchmarks/optimization.py` to check the [recorded trials](optimization.csv) and reproduce the table. The first digit of each edit identifies the location, the second identifies the replacement. We checked for the edited word and rejected empty or repaired PDFs. SHA-256 covers extracted text in page order, plus RGB pixels after each page's text for initial builds in trial zero (54 dpi). Repeat clean runs and edits use text only, except for the mixed fixture.

We also checked [WMAP](https://arxiv.org/abs/0803.0547) with 21 EPS figures (E) and a 22-page fixture combining those figures with a transparent PNG from Attention (M). These checks used 108 dpi, including every mixed-fixture edit. Matching renders at these resolutions cannot rule out every PDF difference.

## Optional profile-guided build

Run `python3 benchmarks/pgo.py examples/paper/main.tex` with Rust's llvm-tools-preview installed, or set `LLVM_PROFDATA` to a matching llvm-profdata executable. Pass more TeX files to train on representative workloads. Use trusted projects in dedicated folders. The script copies each folder and prints the final binary path.

We trained on the bundled example, WMAP and QLoRA, separate from the five timed papers. LLVM reported 67 profile mismatches during the experiment, so some functions did not benefit. PGO remains opt-in.
