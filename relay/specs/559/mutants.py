#!/usr/bin/env python3
"""The piece's mutants: its sample, its records and its matrix.

  mutants.py pending LABEL ENGINE        the -F regex for the sample's mutants not yet in LABEL.jsonl
  mutants.py record LABEL OUTDIR         append OUTDIR/mutants.out's finished mutants to LABEL.jsonl
  mutants.py matrix LABEL [--drop B,..] [--gone ENGINE]
                                         per test binary: what it catches, and what it alone catches;
                                         --drop sets binaries aside, --gone every test ENGINE no longer has

The sample is round-robin shard 0/83 of `cargo mutants --list` outside core/src/data/: about 100
of main's 8,276. A record is {name, file, outcome, killers, build, test}; killers are the
nextest names (`binary test`) that failed on it. The pins (PINS) catch any change by design, so
the matrix sets them aside when it asks what a file alone catches.
"""
import json, os, re, subprocess, sys, collections

HERE = os.path.dirname(os.path.abspath(__file__))
SAMPLE = ["--workspace", "--exclude", "core/src/data/**", "--shard", "0/83", "--sharding", "round-robin"]
PINS = {"sansfiat::save", "sansfiat::digest_game"}

def path(label):
    return os.path.join(HERE, "mutants", label + ".jsonl")

def records(label):
    if not os.path.exists(path(label)):
        return []
    return [json.loads(l) for l in open(path(label)) if l.strip()]

def sample(engine):
    out = subprocess.run(["cargo", "mutants", "--list", *SAMPLE], cwd=engine, check=True,
                         capture_output=True, text=True).stdout
    return [l for l in out.splitlines() if l.strip()]

def escape(s):
    return "".join("\\" + c if c in "\\.+*?()|[]{}^$#&-~" else c for c in s)

def pending(label, engine):
    done = {r["name"] for r in records(label)}
    left = [m for m in sample(engine) if m not in done]
    print("^(" + "|".join(escape(m) for m in left) + ")$" if left else "")

FAIL = re.compile(r"^\s*(?:FAIL|TIMEOUT|SIGSEGV|SIGABRT|SIGKILL|ABORT)\s+\[[^\]]*\]\s+(?:\(\s*\d+/\d+\)\s+)?(\S+)\s+(\S+)")

def record(label, outdir):
    out = os.path.join(outdir, "mutants.out")
    data = json.load(open(os.path.join(out, "outcomes.json")))
    done = {r["name"] for r in records(label)}
    with open(path(label), "a") as f:
        for o in data["outcomes"]:
            sc = o["scenario"]
            if not isinstance(sc, dict) or "Mutant" not in sc:
                continue
            m = sc["Mutant"]
            if m["name"] in done:
                continue
            killers = set()
            log = os.path.join(out, o["log_path"])
            if os.path.exists(log):
                for line in open(log, errors="replace"):
                    hit = FAIL.match(line)
                    if hit:
                        killers.add(hit.group(1) + " " + hit.group(2))
            times = {p["phase"]: round(p["duration"], 1) for p in o.get("phase_results", [])}
            f.write(json.dumps({"name": m["name"], "file": m["file"], "outcome": o["summary"],
                                "killers": sorted(killers), "build": times.get("Build"),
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
    for r in caught:
        for k in r["killers"]:
            by[binary(k)].add(r["name"])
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
    for b in sorted(by, key=lambda b: -len(by[b])):
        alone = [n for n in by[b] if all(binary(k) == b or binary(k) in PINS for k in
                 next(r for r in caught if r["name"] == n)["killers"])]
        print(f"| `{b}` | {len(by[b])} | {len(alone)} |")
    print("\n## Missed\n")
    for r in rs:
        if r["outcome"] == "MissedMutant":
            print(f"- `{r['name']}`")

if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "pending":
        pending(sys.argv[2], sys.argv[3])
    elif cmd == "record":
        record(sys.argv[2], sys.argv[3])
    elif cmd == "matrix":
        drop = set()
        if "--drop" in sys.argv:
            drop = set(sys.argv[sys.argv.index("--drop") + 1].split(","))
        gone = sys.argv[sys.argv.index("--gone") + 1] if "--gone" in sys.argv else None
        matrix(sys.argv[2], drop, gone)
