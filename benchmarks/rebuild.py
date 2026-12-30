"""Python 3.12, pymupdf. Run with archived arXiv sources named ID.src in ../papers."""

import re, sys, time, subprocess as sp, tarfile, tempfile, os, signal
from pathlib import Path
import pymupdf

papers = {
    "T": (
        "2112.08201",
        "Tesis_main",
        [
            ("Chapters/Chapter_Intro/Chapter_Intro", 45, "astounding"),
            ("Chapters/Chapter_PBH/Chapter_PBH", 45, "Primordial"),
            ("Chapters/Chapter_IGM/Chapter_IGM", 728, "kinetic"),
        ],
    ),
    "A": (
        "1706.03762",
        "ms",
        [
            ("introduction", 1, "Recurrent"),
            ("why_self_attention", 85, "computational"),
            ("visualizations", 11, "attention"),
        ],
    ),
    "V": (
        "2010.11929",
        "main",
        [
            ("01_introduction", 5, "dominant"),
            ("06_appendix", 6, "Standard"),
            ("06_appendix", 360, "flagship"),
        ],
    ),
    "D": (
        "2405.04434",
        "main",
        [
            ("main", 118, "present"),
            ("main", 1025, "employs"),
            ("tables/evaluation_format", 792, "given"),
        ],
    ),
    "G": (
        "2308.04079",
        "fast_radiance_fields",
        [
            ("intro", 3, "Meshes"),
            ("implementation_results_eval", 150, "implemented"),
            ("appendices", 5, "Recall"),
        ],
    ),
}
mk = [
    "latexmk",
    "-norc",
    "-pdf",
    "-bibtex-",
    "-interaction=nonstopmode",
    "-halt-on-error",
]
tools = {
    "watch": ["ltx", "--watch"],
    "pvc": mk + ["-pvc", "-view=none", "-e", "$sleep_time=0.08;"],
    "ltx": ["ltx"],
    "latexmk": mk,
    "tectonic": ["tectonic", "--untrusted"],
}


def run(k, tool):
    id, m, sites = papers[k]
    with (
        tempfile.TemporaryDirectory(dir=".") as tmp,
        open(k + tool + ".log", "wb") as log,
    ):
        d = Path(tmp)
        with tarfile.open("../papers/" + id + ".src") as a:
            a.extractall(d, filter="data")
        pdf = d / (m + ".pdf")
        cmd = tools[tool] + [m + ".tex"]
        watch = tool in ["watch", "pvc"]
        proc = None

        def build():
            nonlocal proc
            if not watch:
                if sp.call(cmd, cwd=d, stdout=log, stderr=log, timeout=600):
                    raise ValueError("build")
                return
            start = log.tell()
            if proc is None:
                proc = sp.Popen(
                    cmd, cwd=d, stdout=log, stderr=log, start_new_session=True
                )
            end = time.monotonic() + 90
            with open(log.name, "rb") as read:
                read.seek(start)
                buf = b""
                while time.monotonic() < end:
                    buf += read.read()
                    if (
                        b"All targets (" if tool == "pvc" else (m + ".pdf  ").encode()
                    ) in buf:
                        return
                    if proc.poll() is not None:
                        break
                    time.sleep(0.003)
            raise ValueError("no completion")

        try:
            build()
            for i, (name, line, word) in enumerate(sites):
                f = d / (name + ".tex")
                src = f.read_bytes().splitlines(True)
                orig = src[line - 1]
                assert word.encode() in orig, (line, orig[:50])
                for j, tag in enumerate(["Zax", "Zex", "Zox"]):
                    time.sleep([0.117, 0.153, 0.186][j])
                    src[line - 1] = orig.replace(word.encode(), tag.encode(), 1)
                    swap = f.with_suffix(".tmp")
                    swap.write_bytes(b"".join(src))
                    t = time.monotonic()
                    swap.replace(f)
                    build()
                    ms = round((time.monotonic() - t) * 1000)
                    with pymupdf.open(pdf) as doc:
                        pages = [
                            p.number + 1
                            for p in doc
                            if re.search(r"\b" + tag + r"\b", p.get_text(), re.I)
                        ]
                        assert pages, (tag, line)
                        print(
                            k, tool, i, j, ms, len(doc), pages[-1], sep=",", flush=True
                        )
        finally:
            if proc and proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                proc.wait()


if __name__ == "__main__":
    for k in sys.argv[1]:
        for tool in sys.argv[2:] or tools:
            try:
                run(k, tool)
            except Exception as e:
                print(k, tool, repr(e), file=sys.stderr, flush=True)
