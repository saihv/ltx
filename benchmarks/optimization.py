"""Check the recorded PDF comparisons and print median milliseconds."""

import argparse
import csv
from collections import defaultdict
from pathlib import Path
from statistics import median


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--incremental", action="store_true", help="compare P1 with P2")
    incremental = parser.parse_args().incremental
    builds = ("pre", "post") if incremental else ("old", "new", "pgo")
    name = "incremental.csv" if incremental else "optimization.csv"
    samples = defaultdict(list)
    sites = defaultdict(list)
    checks = {}
    seen = set()
    with Path(__file__).with_name(name).open() as f:
        for row in csv.DictReader(f):
            paper, build, mode = row["paper"], row["build"], row["mode"]
            edit, trial = row["edit"], row["trial"]
            key = paper, build, mode, edit, trial
            if key in seen:
                raise ValueError(f"Duplicate trial {key}")
            seen.add(key)
            if mode == "clean" or edit != "initial":
                samples[paper, mode, build].append(float(row["ms"]))
            if mode == "watch" and edit != "initial":
                sites[paper, edit[0], build].append(float(row["ms"]))
            # Initial watch runs and trial zero include pixels. Subsequent
            # clean trials include text alone. Compare matching checks only.
            group = paper, edit, "repeat" if mode == "clean" and trial != "0" else "first"
            result = row["pages"], row["sha256"]
            if checks.setdefault(group, result) != result:
                raise ValueError(f"Output differs for {key}")

    expected = set()
    for build in builds:
        for paper in "AVDGTEM":
            eps = paper in "EM"
            for trial in range(1 if eps else 3):
                expected.add((paper, build, "clean", "initial", str(trial)))
            for mode in (["watch"] if eps else ["watch", "once"]):
                repeats = 3 if incremental and mode == "watch" and not eps else 1
                for trial in range(repeats):
                    expected.add((paper, build, mode, "initial", str(trial)))
                    for site in range({"E": 0, "M": 1}.get(paper, 3)):
                        for change in range(3):
                            expected.add((paper, build, mode, f"{site}{change}", str(trial)))
    if seen != expected:
        raise ValueError("Incomplete trial set")
    for paper in "AVDGT":
        cells = []
        for mode in ("clean", "once", "watch"):
            values = [samples[paper, mode, build] for build in builds]
            cells.append(" / ".join(str(round(median(v))) for v in values))
        if incremental:
            for site in "012":
                cells.append(" / ".join(str(round(median(sites[paper, site, b]))) for b in builds))
        print(paper, *cells, sep=" | ")


if __name__ == "__main__":
    main()
