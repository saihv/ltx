"""Check the recorded PDF comparisons and print median milliseconds."""

import csv
from collections import defaultdict
from pathlib import Path
from statistics import median


def main():
    samples = defaultdict(list)
    checks = {}
    seen = set()
    with Path(__file__).with_suffix(".csv").open() as f:
        for row in csv.DictReader(f):
            paper, build, mode = row["paper"], row["build"], row["mode"]
            edit, trial = row["edit"], row["trial"]
            key = paper, build, mode, edit, trial
            if key in seen:
                raise ValueError(f"Duplicate trial {key}")
            seen.add(key)
            if mode == "clean" or edit != "initial":
                samples[paper, mode, build].append(float(row["ms"]))
            # Trial zero includes pixels for original documents. Subsequent
            # clean trials include text alone. Compare matching checks only.
            group = paper, edit, "repeat" if trial != "0" else "first"
            result = row["pages"], row["sha256"]
            if checks.setdefault(group, result) != result:
                raise ValueError(f"Output differs for {key}")

    if len(seen) != 366:
        raise ValueError("Incomplete trial set")
    for paper in "AVDGT":
        cells = []
        for mode in ("clean", "once", "watch"):
            values = [samples[paper, mode, build] for build in ("old", "new", "pgo")]
            if any(len(v) != (3 if mode == "clean" else 9) for v in values):
                raise ValueError(f"Incomplete data for {paper} {mode}")
            cells.append(" / ".join(str(round(median(v))) for v in values))
        print(paper, *cells, sep=" | ")


if __name__ == "__main__":
    main()
