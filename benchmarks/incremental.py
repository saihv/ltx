"""Compare two ltx binaries on trusted archived sources using Python 3.12 and PyMuPDF."""

import argparse
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile
import time

import pymupdf

from clean import CACHE, GENERATED
from rebuild import papers

PROJECTS = {
    **papers,
    "E": ("0803.0547", "wmap_5yr_interpretation_v2", []),
    "M": ("0803.0547", "mix", [("mix", 4, "Alpha")]),
}


def extract(archives, paper, source):
    archive, stem, sites = PROJECTS[paper]
    with tarfile.open(archives / f"{archive}.src") as bundle:
        bundle.extractall(source, filter="data")
    for path in source.rglob("*"):
        if path.is_file() and path.suffix in GENERATED:
            path.unlink()
    if paper == "M":
        with tarfile.open(archives / "1706.03762.src") as bundle:
            png = next(m for m in bundle if m.name.endswith("Figures/ModalNet-21.png"))
            (source / "test.png").write_bytes(bundle.extractfile(png).read())
        figures = "".join(
            rf"\clearpage\includegraphics[width=4in,height=5in,keepaspectratio]{{f{i}.eps}}"
            for i in range(1, 22)
        )
        (source / "mix.tex").write_text(
            r"""\documentclass{article}
\usepackage{graphicx}
\begin{document}
Alpha \includegraphics[width=2in]{test.png}
""" + figures + r"\end{document}"
        )
    return stem, sites


def verify(pdf, paper, tag, pixels):
    digest = hashlib.sha256()
    found = False
    with pymupdf.open(pdf) as doc:
        if doc.is_repaired or not len(doc):
            raise ValueError("Invalid PDF")
        for page in doc:
            text = page.get_text()
            digest.update(text.encode())
            if tag and re.search(rf"\b{tag}\b", text, re.I):
                found = True
            if pixels or paper == "M":
                scale = 1.5 if paper in "EM" else 0.75
                digest.update(page.get_pixmap(matrix=pymupdf.Matrix(scale, scale)).samples)
        if tag and not found:
            raise ValueError(f"Missing replacement {tag}")
        return len(doc), pdf.stat().st_size, digest.hexdigest()


def trial(archives, home, binary, build, paper, mode, number, warmup=False):
    with tempfile.TemporaryDirectory(dir=home) as tmp:
        root = Path(tmp)
        source = root / "source"
        stem, sites = extract(archives, paper, source)
        cache = root / "ltx"
        cache.mkdir()
        (cache / "editions").symlink_to(home / build)
        (cache / "store").symlink_to((CACHE / "store").resolve())
        env = dict(os.environ, XDG_CACHE_HOME=str(root))
        pdf = source / f"{stem}.pdf"
        cmd = [binary, f"{stem}.tex"]
        process = None
        log = root / "log"

        def run(out, edit="initial", tag=None, swap=None, path=None):
            nonlocal process
            offset = log.stat().st_size
            start = time.monotonic()
            if swap:
                swap.replace(path)
            if mode == "watch":
                if process is None:
                    process = subprocess.Popen(cmd + ["--watch"], cwd=source, env=env,
                                               stdout=out, stderr=out)
                with log.open("rb") as reader:
                    reader.seek(offset)
                    buf = b""
                    while f"{stem}.pdf  ".encode() not in buf:
                        if process.poll() is not None or time.monotonic() - start > 90:
                            raise RuntimeError(log.read_text())
                        time.sleep(0.002)
                        buf += reader.read()
                    if "✓".encode() not in buf:
                        raise RuntimeError(log.read_text())
            else:
                result = subprocess.run(cmd, cwd=source, env=env, stdout=out, stderr=out, timeout=120)
                if result.returncode:
                    raise RuntimeError(log.read_text())
            ms = round((time.monotonic() - start) * 1000, 2)
            checks = verify(pdf, paper, tag, not tag and (number == 0 or mode == "watch"))
            if not warmup:
                print(paper, build, mode, edit, number, ms, *checks, sep=",", flush=True)

        try:
            with log.open("wb") as out:
                run(out)
                if mode == "clean":
                    return
                for i, (name, line, word) in enumerate(sites):
                    path = source / f"{name}.tex"
                    lines = path.read_bytes().splitlines(True)
                    original = lines[line - 1]
                    if word.encode() not in original:
                        raise ValueError(f"Archive differs at {name}:{line}")
                    for j, tag in enumerate(["Zax", "Zex", "Zox"]):
                        time.sleep([0.117, 0.153, 0.186][j])
                        lines[line - 1] = original.replace(word.encode(), tag.encode(), 1)
                        staged = root / "staged"
                        staged.write_bytes(b"".join(lines))
                        run(out, f"{i}{j}", tag, staged, path)
        finally:
            if process and process.poll() is None:
                process.terminate()
                process.wait(timeout=10)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pre", type=Path)
    parser.add_argument("post", type=Path)
    parser.add_argument("archives", type=Path)
    parser.add_argument("--papers", default="EMAVDGT")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        home = Path(tmp).resolve()
        builds = ["pre", "post"]

        def compare(paper, mode, number, reverse):
            for build in builds[::-1] if reverse else builds:
                trial(args.archives, home, getattr(args, build).resolve(), build, paper, mode, number)

        for build in builds:
            shutil.copytree(CACHE / "editions", home / build)
            trial(args.archives, home, getattr(args, build).resolve(), build, "A", "clean", 0, True)
        print("paper,build,mode,edit,trial,ms,pages,bytes,sha256")
        for paper in args.papers:
            eps = paper in "EM"
            for mode in (["clean", "watch"] if eps else ["clean", "watch", "once"]):
                for n in range(3 if mode == "clean" and not eps else 1):
                    compare(paper, mode, n, (n + "EMAVDGT".index(paper) + (mode == "watch")) % 2 == 0)
        for n in (1, 2):
            for paper in args.papers:
                if paper not in "EM":
                    compare(paper, "watch", n, ("AVDGT".index(paper) + n) % 2 == 1)


if __name__ == "__main__":
    main()
