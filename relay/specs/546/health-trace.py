"""Print old/new digest evidence for a branch's seven watched games.

python health-trace.py PATH_TO_RELEASE_CLI judge.json[.gz] previous.json.gz new.json.gz
The report and the CLI must come from the same rules. Save stdout in the health ledger.
"""
import gzip
import json
import subprocess
import sys
from pathlib import Path


def read_json(path):
    opener = gzip.open if path.suffix == ".gz" else open
    with opener(path, "rt") as source:
        return json.load(source)


def compare(previous, current):
    first = next((i for i, (a, b) in enumerate(zip(previous, current)) if a != b), None)
    if first is None:
        if len(previous) != len(current):
            raise ValueError("judge horizons differ but the common turns are identical")
        return "same throughout"
    return f"{first} ({previous[first]} → {current[first]})"


def main():
    cli, report, before, after = map(Path, sys.argv[1:])
    previous = read_json(before)
    traces = {}
    rows = []
    for run in read_json(report)["maps"]:
        size, seed = run["size"], str(run["seed"])
        key = f"{size}-{seed}"
        end = run["pick"] + max(200, run["end"]["over"]["turn"])
        cmd = [cli.resolve(), "digest", "--size", size, "--seed", seed, "--turns", str(end)]
        output = subprocess.check_output(cmd, text=True)
        pairs = [line.split() for line in output.splitlines()]
        if [int(t) for t, _ in pairs] != list(range(end + 1)):
            raise ValueError(f"{key}: incomplete turn trace")
        traces[key] = [h for _, h in pairs]
        old, new = previous[key], traces[key]
        rows.append(f"| {key} | {len(old)-1} {old[-1]} | {end} {new[-1]} | {compare(old, new)} |")
    if traces.keys() != previous.keys() or len(traces) != 7:
        raise ValueError("expected the same seven maps in both runs")
    after.write_bytes(gzip.compress(json.dumps(traces, separators=(",", ":")).encode(), mtime=0))
    print("| Map | Old last turn and digest | New last turn and digest | First different turn and digests |")
    print("|---|---|---|---|")
    print("\n".join(rows))


if __name__ == "__main__":
    main()
