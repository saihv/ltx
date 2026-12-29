#!/usr/bin/env python3
"""Build real papers from arXiv and report how many work.

    tests/arxiv.py 1000 [--out DIR] [--ltx PATH] [--since 2024] [--seed 1]

Every paper here has already built at arXiv, so every failure is ours to explain.
Stop it whenever you like: running it again carries on. Papers stay in DIR and
must not be redistributed; most are not licensed for that.

The papers are strangers' programs. ltx gives them no shell, but it is not a
sandbox, so prefer a machine you would not mind losing.
"""
import argparse, collections, gzip, io, json, os, pathlib, random, re, subprocess, sys, tarfile, time
import urllib.error, urllib.parse, urllib.request
import xml.etree.ElementTree as ET
from concurrent.futures import ThreadPoolExecutor

HOST = os.environ.get("ARXIV_HOST", "https://export.arxiv.org")
PAUSE = float(os.environ.get("ARXIV_PAUSE", "3"))  # what arXiv asks of its API's users
ATOM = "{http://www.w3.org/2005/Atom}"
FIELDS = ["cs", "math", "physics", "stat", "eess", "q-bio", "econ", "astro-ph", "cond-mat", "hep-th", "hep-ph", "quant-ph", "gr-qc"]


def get(path):
    """One polite request."""
    request = urllib.request.Request(HOST + path, headers={"User-Agent": "ltx-compatibility-test/0.1"})
    for attempt in range(4):
        time.sleep(PAUSE * (1 + 4 * attempt))
        try:
            return urllib.request.urlopen(request, timeout=60).read()
        except urllib.error.HTTPError as e:
            if e.code in (403, 404):
                raise
            if e.code in (429, 503):  # asked to slow down
                wait = e.headers.get("Retry-After", "")
                time.sleep(max(60 * (attempt + 1), int(wait) if wait.isdigit() else 0))
        except OSError:
            pass
    raise OSError(f"no answer from {HOST}{path}")


def sample(count, since, rng, answers):
    """Papers from random days, in turn from each field, so no field dominates.
    What arXiv said is kept in `answers`, so that starting again does not ask again."""
    answers.mkdir(exist_ok=True)
    seen = set()
    while len(seen) < count:
        field = FIELDS[len(seen) % len(FIELDS)]
        year, month, day = rng.randint(since, time.gmtime().tm_year - 1), rng.randint(1, 12), rng.randint(1, 26)
        date = f"{year}{month:02}{day:02}"
        category = field if field in ("hep-th", "hep-ph", "quant-ph", "gr-qc") else field + ".*"
        query = urllib.parse.urlencode({"search_query": f"cat:{category} AND submittedDate:[{date}0000 TO {date[:6]}{day + 2:02}2359]", "max_results": 10})
        answer = answers / f"{category.strip('.*')}-{date}.xml"
        if not answer.exists():
            said = get("/api/query?" + query)
            ET.fromstring(said)  # keep only what makes sense
            answer.write_bytes(said)
        for entry in ET.parse(answer).iter(ATOM + "entry"):
            name = entry.findtext(ATOM + "id", "").split("/abs/")[-1]
            if name and name not in seen and len(seen) < count:
                seen.add(name)
                comment = entry.findtext("{http://arxiv.org/schemas/atom}comment", "")
                pages = re.search(r"(\d+)\s*(?:pages|pp)", comment)
                yield {"id": name, "field": field, "claims": int(pages[1]) if pages else None}


def unpack(data, folder):
    """A gzipped tar, or a single gzipped file. Papers sent as PDF have no source."""
    if data[:4] == b"%PDF":
        return False
    data = gzip.decompress(data) if data[:2] == b"\x1f\x8b" else data
    folder.mkdir(parents=True, exist_ok=True)
    try:
        with tarfile.open(fileobj=io.BytesIO(data)) as tar:
            tar.extractall(folder, filter="data")
    except tarfile.ReadError:
        (folder / "main.tex").write_bytes(data)
    return True


def main_file(folder):
    """The document arXiv would build, or None if it is not LaTeX."""
    readme = folder / "00README.json"
    if readme.exists():
        for source in json.loads(readme.read_text()).get("sources", []):
            if source.get("usage") == "toplevel":
                return folder / source["filename"]
    found = []
    for path in sorted(folder.rglob("*.tex")):
        code = re.sub(r"(?<!\\)%.*", "", path.read_text(errors="replace"))
        if re.search(r"\\document(class|style)\b", code) and r"\begin{document}" in code:
            score = (path.with_suffix(".bbl").exists(), path.stem in ("main", "ms", "paper"), -len(path.parts), len(code))
            found.append((score, path))
    return max(found)[1] if found else None


def build(paper, folder, ltx):
    main = main_file(folder)
    if not main:
        return {**paper, "result": "skipped", "why": "not LaTeX"}
    start = time.time()
    try:
        done = subprocess.run([ltx, main, "--json"], capture_output=True, timeout=600)
    except subprocess.TimeoutExpired:
        return {**paper, "result": "failed", "why": "timeout"}
    paper = {**paper, "seconds": round(time.time() - start, 1), "main": str(main.relative_to(folder))}
    try:
        report = json.loads(done.stdout)
    except ValueError:
        return {**paper, "result": "failed", "why": "ltx: " + done.stderr.decode(errors="replace").strip()[-200:]}
    errors = [d for d in report["diagnostics"] if d["severity"] == "error"]
    first = errors[0] if errors else None
    return {
        **paper, "result": "built" if report["ok"] else "failed", "pages": report["pages"],
        "why": f"{first['code']}: {first['message']}"[:200] if first else None,
        "loose": any(d["code"] == "approximate" for d in report["diagnostics"]),
        "lost": [d["message"][:200] for d in report["diagnostics"] if d["code"] in ("incomplete-pdf", "stale-bibliography")],
    }


def summary(results):
    tried = [r for r in results if r["result"] != "skipped"]
    built = [r for r in tried if r["result"] == "built"]
    percent = lambda part, whole: f"{100 * len(part) / max(len(whole), 1):.1f}%"
    out = [f"# {percent(built, tried)} of papers build", "", f"{len(built)} of {len(tried)}. Skipped {len(results) - len(tried)} with no LaTeX source.", ""]
    lost = [r for r in built if r.get("lost")]
    if lost:
        out += [f"{len(lost)} of those built are incomplete: {', '.join(r['id'] for r in lost)}.", ""]
    claimed = [r for r in built if r.get("claims")]
    if claimed:
        same = [r for r in claimed if r["pages"] == r["claims"]]
        out += [f"Of {len(claimed)} whose authors state a page count, {percent(same, claimed)} match it.", ""]
    seconds = sorted(r["seconds"] for r in tried if "seconds" in r)
    if seconds:
        out += [f"Half took under {seconds[len(seconds) // 2]} s; nine in ten under {seconds[len(seconds) * 9 // 10]} s.", ""]
    out += ["| Field | Built | Tried |", "| --- | --- | --- |"]
    for field in sorted({r["field"] for r in tried}):
        here = [r for r in tried if r["field"] == field]
        out.append(f"| {field} | {percent([r for r in here if r['result'] == 'built'], here)} | {len(here)} |")
    reasons = collections.defaultdict(list)
    for r in tried:
        if r["result"] == "failed":
            reasons[r["why"]].append(r["id"])
    if reasons:
        out += ["", "| Failures | Why | For example |", "| --- | --- | --- |"]
        for why, ids in sorted(reasons.items(), key=lambda item: -len(item[1])):
            clean = str(why).replace("|", "\\|").replace("\n", " ")
            out.append(f"| {len(ids)} | {clean} | {', '.join(ids[:3])} |")
    return "\n".join(out) + "\n"


def main():
    options = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    options.add_argument("count", type=int)
    options.add_argument("--out", type=pathlib.Path, default=pathlib.Path("arxiv-test"))
    options.add_argument("--ltx", default="ltx")
    options.add_argument("--since", type=int, default=2023)
    options.add_argument("--seed", type=int, default=1)
    args = options.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    args.ltx = str(pathlib.Path(args.ltx).resolve()) if "/" in args.ltx else args.ltx

    # The sample is chosen once, so that a second run tests the same papers.
    listing, log = args.out / "papers.jsonl", args.out / "results.jsonl"
    read = lambda path: [json.loads(l) for l in path.read_text().splitlines()] if path.exists() else []
    papers = read(listing)
    if len(papers) < args.count:
        papers = []
        for paper in sample(args.count, args.since, random.Random(args.seed), args.out / "answers"):
            papers.append(paper)
            print(f"\rchoosing {len(papers)} of {args.count}", end="", file=sys.stderr)
        listing.write_text("".join(json.dumps(p) + "\n" for p in papers))
    papers = papers[: args.count]
    results = read(log)
    done = {r["id"] for r in results}

    def finish(result):
        results.append(result)
        with log.open("a") as f:
            f.write(json.dumps(result) + "\n")
        (args.out / "report.md").write_text(summary(results))
        tried = [r for r in results if r["result"] != "skipped"]
        good = sum(r["result"] == "built" for r in tried)
        print(f"\r\x1b[2K{len(results)} of {len(papers)} · {good} of {len(tried)} built · {result['id']} {result['why'] or ''}"[:110], end="", file=sys.stderr)

    # Downloads go one at a time; builds use every core.
    waiting = set()
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        for paper in papers:
            if paper["id"] in done:
                continue
            folder = args.out / "papers" / paper["id"].replace("/", "_")
            try:
                if not folder.exists() and not unpack(get("/e-print/" + paper["id"]), folder):
                    finish({**paper, "result": "skipped", "why": "PDF only"})
                    continue
            except (OSError, EOFError, tarfile.TarError) as e:
                finish({**paper, "result": "skipped", "why": f"download: {e}"})
                continue
            waiting.add(pool.submit(build, paper, folder, args.ltx))
            for job in [j for j in waiting if j.done()]:
                waiting.remove(job)
                finish(job.result())
        for job in list(waiting):
            finish(job.result())
    print("\n\n" + summary(results))


if __name__ == "__main__":
    main()
