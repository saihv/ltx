#!/usr/bin/env python3
"""Make a small TeX Live network repository from an installed tree.

    mirror.py OUT ENGINE_PREFIX ARCH TREE...

The layout is the one tlmgr uses, so tests exercise the same code as the real
thing. Files are assigned to packages by the directory that holds them.
"""
import hashlib, io, lzma, pathlib, re, subprocess, sys, tarfile
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor

out, prefix, arch, *trees = sys.argv[1:]
out, prefix = pathlib.Path(out), pathlib.Path(prefix)
KINDS = {"tex", "fonts", "bibtex", "biber"}
DEPENDS = {
    "latex-bin": "latex l3kernel l3backend l3packages latexconfig latex-fonts lm luaotfload lualibs unicode-data tex-ini-files hyphen-base firstaid luatex lualatex-math".split(),
    "hyperref": "atbegshi bitset etoolbox gettitlestring hycolor infwarerr intcalc kvdefinekeys kvoptions kvsetkeys letltxmacro ltxcmds pdfescape pdftexcmds refcount rerunfilecheck stringenc url uniquecounter bigintcalc auxhook".split(),
    "pgf": ["xcolor", "graphics", "ms"],
}

def package(path):
    p = path.parts
    if p[0] == "fonts":
        return p[3] if len(p) > 4 else p[-2]
    if p[:3] == ("tex", "generic", "hyphen") or p[:3] == ("tex", "generic", "config"):
        return "hyphen-base"
    return p[2] if len(p) > 3 and p[0] == "tex" else p[2] if len(p) > 3 else p[-2]

files = defaultdict(dict)
for tree in map(pathlib.Path, trees):
    for f in tree.rglob("*"):
        rel = f.relative_to(tree)
        if f.is_file() and rel.parts[0] in KINDS and rel.parts[1] != "afm" and rel.parts[1] != "context":
            files[package(rel)].setdefault(rel, f)

enabled = {m for cfg in pathlib.Path("/var/lib/texmf").glob("updmap.cfg-*") for m in re.findall(r"^\s*(?:Mixed)?Map\s+(\S+)", cfg.read_text(), re.M)}
(out / "archive").mkdir(parents=True, exist_ok=True)
(out / "tlpkg").mkdir(exist_ok=True)

def pack(name, members, info):
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w", dereference=True) as tar:
        entry = tarfile.TarInfo(f"tlpkg/tlpobj/{name}.tlpobj")
        entry.size = len(info)
        tar.addfile(entry, io.BytesIO(info.encode()))
        for path, source in members:
            tar.add(source, arcname=str(path), recursive=False)
    data = lzma.compress(raw.getvalue(), preset=1)
    (out / "archive" / f"{name}.tar.xz").write_bytes(data)
    return f"containersize {len(data)}\ncontainerchecksum {hashlib.sha512(data).hexdigest()}\n"

def one(item):
    name, contents = item
    blocks = sum((f.stat().st_size + 4095) // 4096 for f in contents.values())
    maps = sorted({p.name for p in contents if p.name in enabled})
    head = f"name {name}\ncategory Package\nrevision 1\nshortdesc {name}\nrelocated 1\n"
    tail = "".join(f"depend {d}\n" for d in sorted(DEPENDS.get(name, [])) if d in files) + "".join(f"execute addMap {m}\n" for m in maps)
    tail += f"runfiles size={blocks}\n" + "".join(f" RELOC/{p}\n" for p in sorted(contents))
    return head + pack(name, sorted(contents.items()), head + tail) + tail

def program(name):
    lib = {f.resolve() if False else f for f in (prefix / "lib").glob("*.so*")}
    needed = subprocess.run(["ldd", prefix / "bin" / name], capture_output=True, text=True).stdout
    libs = [f for f in lib if f.name in needed]
    members = [(f"bin/{arch}/{name}", (prefix / "bin" / name).resolve())] + [(f"bin/lib/{f.name}", f.resolve()) for f in libs]
    full = f"{name}.{arch}"
    head = f"name {full}\ncategory Package\nrevision 1\nshortdesc {arch} files of {name}\n"
    tail = f"binfiles arch={arch} size=1\n" + "".join(f" {p}\n" for p, _ in members)
    return head + pack(full, members, head + tail) + tail

files["latex-bin"] = {}
with ThreadPoolExecutor() as pool:
    records = list(pool.map(one, sorted(files.items())))
records += [program(n) for n in ("luahbtex", "bibtex")]
config = "name 00texlive.config\ncategory TLCore\nrevision 1\nshortdesc TeX Live config\ndepend container_format/xz\ndepend release/2026\n"
database = "\n".join([config, *records]) + "\n"
data = lzma.compress(database.encode())
(out / "tlpkg/texlive.tlpdb.xz").write_bytes(data)
(out / "tlpkg/texlive.tlpdb").write_text(database)
print(f"{len(records)} packages, {sum(map(len, files.values()))} files")
