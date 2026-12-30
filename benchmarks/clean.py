"""Time fresh builds with cached packages. See README.md for archive layout."""

import csv
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import time

import pymupdf
from rebuild import papers, tools

CACHE = (
    Path(
        os.environ.get(
            "XDG_CACHE_HOME",
            Path.home() / ("Library/Caches" if sys.platform == "darwin" else ".cache"),
        )
    )
    / "ltx"
)
GENERATED = {
    ".aux",
    ".toc",
    ".out",
    ".brf",
    ".synctex",
    ".lof",
    ".lot",
    ".log",
    ".fls",
    ".blg",
    ".fdb_latexmk",
    ".bcf",
}


def trial(key, tool, number):
    archive, stem, _ = papers[key]
    with tempfile.TemporaryDirectory(dir=".") as tmp:
        root = Path(tmp).resolve()
        project = root / "source"
        with tarfile.open(f"../papers/{archive}.src") as bundle:
            bundle.extractall(project, filter="data")
        pdf = project / (stem + ".pdf")
        for path in project.rglob("*"):
            if path.is_file() and (
                path.suffix in GENERATED
                or path.name.endswith((".synctex.gz", ".run.xml"))
                or path == pdf
            ):
                path.unlink()
        env = os.environ.copy()
        if tool == "ltx":
            cache = root / "cache" / "ltx"
            cache.mkdir(parents=True)
            for name in ("editions", "store"):
                (cache / name).symlink_to(
                    (CACHE / name).resolve(), target_is_directory=True
                )
            env["XDG_CACHE_HOME"] = str(cache.parent)
        cmd = tools[tool] + [stem + ".tex"]
        with open(f"clean-{key}-{tool}-{number}.log", "wb") as log:
            start = time.perf_counter()
            result = subprocess.run(
                cmd,
                cwd=project,
                env=env,
                stdout=log,
                stderr=subprocess.STDOUT,
                timeout=600,
            )
            ms = round((time.perf_counter() - start) * 1000)
        if result.returncode:
            return "failed", "", ""
        with pymupdf.open(pdf) as doc:
            if not doc.is_pdf or doc.is_repaired or not len(doc):
                raise ValueError(f"Invalid PDF for {key} {tool}")
            for page in doc:
                page.get_pixmap(matrix=pymupdf.Matrix(0.25, 0.25))
            return "ok", ms, len(doc)


if __name__ == "__main__":
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["paper", "workflow", "trial", "status", "ms", "pdf_pages"])
    order = ["ltx", "latexmk", "tectonic"]
    for key in "AVDGT":
        for i in range(3):
            for tool in order[i:] + order[:i]:
                writer.writerow([key, tool, i + 1, *trial(key, tool, i + 1)])
                sys.stdout.flush()
