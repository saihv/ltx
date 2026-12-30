"""Compare live EPS edits to fresh PDFs, including adjacent pages and a link."""

import argparse
from pathlib import Path
import subprocess
import tempfile
import time

import pymupdf

SOURCE = r"""\documentclass{article}
\usepackage{graphicx}
\usepackage{hyperref}
\begin{document}
\hyperlink{end}{Jump}\newpage
\includegraphics[width=1in]{box.eps}\includegraphics[width=1in]{test.png}\newpage
\hypertarget{end}{End}
\end{document}"""


def render(project):
    with pymupdf.open(project / "main.pdf") as doc:
        if len(doc) != 3 or doc.is_repaired or doc[0].get_links()[0]["page"] != 2:
            raise ValueError("Broken document or link")
        return [page.get_pixmap(dpi=144).samples for page in doc]


def prepare(folder):
    folder.mkdir()
    (folder / "main.tex").write_text(SOURCE)
    pixels = bytes([0, 0, 128, 128, 255, 0, 0, 255])
    pymupdf.Pixmap(pymupdf.csRGB, 2, 1, pixels, True).save(folder / "test.png")


def check(binary, root):
    watch = root / "watch"
    prepare(watch)
    previous = None
    log = root / "log"
    process = None
    try:
        for i, (color, width) in enumerate([
            ("1 0 0", 150), ("0 1 0", 150), ("0 1 0", 230), ("1 0 0", 150)
        ]):
            clean = root / f"clean-{i}"
            prepare(clean)
            offset = log.stat().st_size if process else 0
            for project in (clean, watch):
                staged = root / "staged"
                staged.write_text(
                    f"%!PS-Adobe-2.0\n%%BoundingBox: 100 200 {100 + width} 300\n"
                    f"{color} setrgbcolor 100 200 {width} 100 rectfill\nshowpage\n"
                )
                staged.replace(project / "box.eps")
            if process is None:
                with log.open("wb") as output:
                    process = subprocess.Popen(
                        [binary, "--watch", "main.tex"], cwd=watch,
                        stdout=output, stderr=subprocess.STDOUT,
                    )
            deadline = time.monotonic() + 120
            while b"main.pdf  " not in log.read_bytes()[offset:]:
                if time.monotonic() > deadline or process.poll() is not None:
                    raise RuntimeError(log.read_text())
                time.sleep(0.01)
            actual = render(watch)
            subprocess.run([binary, "main.tex"], cwd=clean, check=True, timeout=120)
            if actual != render(clean):
                raise ValueError(f"Watch differs from clean on edit {i}")
            if previous:
                changed = [a != b for a, b in zip(previous, actual)]
                if changed != [False, True, False]:
                    raise ValueError(f"Unexpected changed pages on edit {i}")
            previous = actual
    finally:
        if process:
            process.terminate()
            process.wait(timeout=10)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(parser.parse_args().binary.resolve(), Path(tmp))
