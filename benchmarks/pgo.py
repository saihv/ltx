"""Build a native profile-guided ltx using trusted training projects."""

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("papers", nargs="+", type=Path,
                        help="TeX entry file in a dedicated project folder (copied recursively)")
    args = parser.parse_args()
    papers = [p.resolve(strict=True) for p in args.papers]
    host = next(line.split()[1] for line in subprocess.check_output(
        ["rustc", "-vV"], text=True).splitlines() if line.startswith("host:"))
    sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    bundled = Path(sysroot) / "lib/rustlib" / host / "bin/llvm-profdata"
    tool = os.getenv("LLVM_PROFDATA") or (str(bundled) if bundled.exists() else shutil.which("llvm-profdata"))
    if not tool:
        parser.error("Install llvm-tools-preview or set LLVM_PROFDATA to match rustc's LLVM version")

    def build(stage, flag):
        target = ROOT / "target" / stage
        subprocess.run(["cargo", "build", "--release", "--locked", "--target", host,
                        "--target-dir", target], cwd=ROOT, check=True,
                       env=dict(os.environ, CARGO_ENCODED_RUSTFLAGS=flag))
        return target / host / "release/ltx"

    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp).resolve()
        raw = work / "profiles"
        raw.mkdir()
        instrumented = build("pgo-train", f"-Cprofile-generate={raw}")
        for i, paper in enumerate(papers):
            if work.is_relative_to(paper.parent):
                parser.error("Training project contains the temporary directory")
            project = shutil.copytree(paper.parent, work / str(i), symlinks=True)
            subprocess.run([instrumented, paper.name], cwd=project, check=True,
                           env=dict(os.environ, LLVM_PROFILE_FILE=str(raw / "%m.profraw")))
        profile = work / "merged.profdata"
        subprocess.run([tool, "merge", "-o", profile, raw], check=True)
        print(build("pgo", f"-Cprofile-use={profile}"))


if __name__ == "__main__":
    main()
