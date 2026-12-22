#!/usr/bin/env python3
"""The piece's mutants: records and per-binary matrix.

  LABEL is mutants/LABEL.jsonl with every mutants/LABEL/*.jsonl.gz.
  mutants.py record LABEL OUTDIR         append OUTDIR/mutants.out's finished mutants to LABEL.jsonl
  mutants.py matrix LABEL [--drop B,..] [--gone ENGINE]
                                         per test binary: what it catches, and what it alone catches;
                                         --drop sets binaries aside, --gone every test ENGINE no longer has

Records name a mutant, its outcome, every nextest binary/test that failed on it, and how many tests its
nextest summary covered (run plus skipped; the whole inventory when the run was not filtered).
Only cli/tests/save.rs compares against fixed digest literals.
"""
import collections, glob, gzip, json, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
PINS = {"sansfiat::save"}

def path(label):
    return os.path.join(HERE, "mutants", label + ".jsonl")

def own_records(label):
    """LABEL.jsonl alone: what this job has measured. A worker starts it empty."""
    if not os.path.exists(path(label)):
        return []
    with open(path(label)) as f:
        return [json.loads(l) for l in f if l.strip()]

def records(label):
    """LABEL.jsonl, and every collected mutants/LABEL/*.jsonl.gz."""
    files = [gzip.open(f, "rt") for f in sorted(glob.glob(os.path.join(HERE, "mutants", label, "*.jsonl.gz")))]
    return own_records(label) + [json.loads(l) for f in files for l in f if l.strip()]

ANSI = re.compile(r"\x1b\[[0-9;]*m")
FAIL = re.compile(r"^\s*(?:FAIL|TIMEOUT|SIGSEGV|SIGABRT|SIGKILL|ABORT)\s+\[[^\]]*\]\s+(?:\(\s*\d+/\d+\)\s+)?(\S+)\s+(\S+)")

def record(label, outdir):
    out = os.path.join(outdir, "mutants.out")
    data = json.load(open(os.path.join(out, "outcomes.json")))
    done = {r["name"] for r in own_records(label)}
    expected = os.path.join(outdir, "expected")
    selected = set(open(expected).read().splitlines()) if os.path.exists(expected) else None
    with open(path(label), "a") as f:
        for o in data["outcomes"]:
            sc = o["scenario"]
            if not isinstance(sc, dict) or "Mutant" not in sc:
                continue
            m = sc["Mutant"]
            if selected is not None and m["name"] not in selected:
                sys.exit("Unexpected mutant: " + m["name"])
            if m["name"] in done:
                continue
            killers = set()
            log = os.path.join(out, o["log_path"])
            lines = []
            if os.path.exists(log):
                lines = [ANSI.sub("", line) for line in open(log, errors="replace")]
                for line in lines:
                    hit = FAIL.match(line)
                    if hit:
                        killers.add(hit.group(1) + " " + hit.group(2))
            covered = None
            if o["summary"] in {"CaughtMutant", "MissedMutant"}:
                summary = next((line for line in reversed(lines) if line.lstrip().startswith("Summary [")), "")
                expected_failures = sum(int(n) for n in re.findall(r"(\d+) (?:failed|timed out)", summary))
                if (not re.search(r"[1-9]\d* tests? run", summary)
                        or expected_failures != len(killers)
                        or bool(killers) != (o["summary"] == "CaughtMutant")):
                    sys.exit("Incomplete nextest result: " + log)
                # The tests the summary ran, and the ones it skipped: the whole inventory when unfiltered.
                ran = re.search(r"(\d+) tests? run", summary)
                skipped = re.search(r"(\d+) skipped", summary)
                covered = int(ran.group(1)) + (int(skipped.group(1)) if skipped else 0)
            done.add(m["name"])
            times = {p["phase"]: round(p["duration"], 1) for p in o.get("phase_results", [])}
            f.write(json.dumps({"name": m["name"], "file": m["file"], "outcome": o["summary"],
                                "killers": sorted(killers), "covered": covered, "build": times.get("Build"),
                                "test": times.get("Test")}) + "\n")

def binary(test):
    return test.split(" ")[0]

def present(engine):
    out = subprocess.run(["cargo", "nextest", "list", "--workspace", "--message-format", "oneline"],
                         cwd=engine, check=True, capture_output=True, text=True,
                         env={**os.environ, "CARGO_TERM_COLOR": "never", "NO_COLOR": "1"}).stdout
    return {l.strip() for l in out.splitlines() if l.strip()}

def matrix(label, drop, gone=None):
    rs = records(label)
    if gone is not None:
        have = present(gone)
        lost = {k for r in rs for k in r["killers"] if k not in have}
        print(f"<!-- tests set aside as gone from {gone}: {len(lost)} -->")
        for r in rs:
            r["killers"] = [k for k in r["killers"] if k in have]
    caught = [r for r in rs if r["outcome"] == "CaughtMutant"]
    by = collections.defaultdict(set)
    alone = collections.Counter()
    for r in caught:
        binaries = {binary(k) for k in r["killers"]}
        for b in binaries:
            by[b].add(r["name"])
        behavioral = binaries - PINS
        if len(behavioral) == 1:
            alone[next(iter(behavioral))] += 1
    killed_without_pins = {r["name"] for r in caught if any(binary(k) not in PINS for k in r["killers"])}
    print(f"# Mutants `{label}`\n")
    counts = collections.Counter(r["outcome"] for r in rs)
    print("| Outcome | Mutants |\n|---|---|")
    for k, v in sorted(counts.items()):
        print(f"| {k} | {v} |")
    print(f"| Caught by a test outside the pins | {len(killed_without_pins)} |")
    if drop:
        left = {r["name"] for r in caught
                if any(binary(k) not in PINS and binary(k) not in drop for k in r["killers"])}
        print(f"| ... without {', '.join(sorted(drop))} | {len(left)} |")
        print("\nLost: " + ", ".join(sorted(killed_without_pins - left)) if killed_without_pins - left else "\nLost: none")
    print("\n| Test binary | Catches | Alone (pins aside) |\n|---|---|---|")
    if gone is not None:
        for k in have:
            by[binary(k)]
    for b in sorted(by, key=lambda b: (-len(by[b]), b)):
        print(f"| `{b}` | {len(by[b])} | {alone[b]} |")
    print("\n## Missed\n")
    for r in rs:
        if r["outcome"] == "MissedMutant":
            print(f"- `{r['name']}`")

if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "record":
        record(sys.argv[2], sys.argv[3])
    elif cmd == "matrix":
        drop = set()
        if "--drop" in sys.argv:
            drop = set(sys.argv[sys.argv.index("--drop") + 1].split(","))
        gone = sys.argv[sys.argv.index("--gone") + 1] if "--gone" in sys.argv else None
        matrix(sys.argv[2], drop, gone)
