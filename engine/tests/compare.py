#!/usr/bin/env python3
"""Compare our pages with pdfTeX's, dot by dot.

    compare.py FORMAT TREES paper.tex [more.tex ...]

FORMAT is a latex.fmt made by `engine --trees TREES --ini latex.ini`. Needs pdflatex,
pdftoppm, Pillow and numpy; the same TeX trees must serve both engines.
"""
import glob, os, shutil, subprocess, sys, tempfile
import numpy as np
from PIL import Image, ImageChops

ENGINE = os.path.join(os.path.dirname(__file__), "../target/release/engine")


def pages(source, command, format=None):
    folder = tempfile.mkdtemp()
    shutil.copytree(os.path.dirname(os.path.abspath(source)), folder, dirs_exist_ok=True)
    job = os.path.basename(source)[:-4]
    if os.path.exists(f"{folder}/{job}.pdf"):
        os.remove(f"{folder}/{job}.pdf")
    if format:
        os.symlink(os.path.abspath(format), folder + "/latex.fmt")
    env = dict(os.environ, TZ="UTC")
    for _ in range(3):
        subprocess.run(command + [job + ".tex"], cwd=folder, env=env, stdin=subprocess.DEVNULL, capture_output=True)
    subprocess.run(["pdftoppm", "-r", "100", "-png", job + ".pdf", "p"], cwd=folder, capture_output=True)
    return [Image.open(p).convert("L") for p in sorted(glob.glob(folder + "/p-*.png"))]


format, trees, *sources = sys.argv[1:]
bad = 0
for source in sources:
    theirs = pages(source, ["pdflatex", "-interaction=nonstopmode"])
    ours = pages(source, [os.path.abspath(ENGINE), "--trees", trees], format)
    differ = [
        "size" if a.size != b.size else int((np.asarray(ImageChops.difference(a, b)) > 96).sum())
        for a, b in zip(theirs, ours)
    ]
    same = len(ours) == len(theirs) > 0 and not any(differ)
    bad += not same
    print(f"{source}: {len(theirs)} pages, {len(ours)} of ours, " + ("identical" if same else f"dots that differ: {differ}"))
sys.exit(bad > 0)
