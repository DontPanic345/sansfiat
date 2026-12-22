#!/usr/bin/env python3
"""The mutation campaign: measure a wave of shards on the hosted worker, and record what came back.

  campaign.py run SUITE FIRST LAST [--deadline MINUTES]
      One call does what is next and returns within nine minutes. It prints one line and exits 0 when
      shards FIRST to LAST (of 512) are all recorded, 75 when there is more to wait for, and 2 for a fault
      that needs a person. Repeat it while it exits 75. --deadline sets the worker's deadline for the
      request this call submits; the worker's default is 125 minutes.
  campaign.py import SUITE RUN DIR --commit SHA [--no-logs]
      Records the artifacts of a run that came before this script: DIR holds its shard-N-attempt-M folders
      and SHA is its request commit on measure/559. --no-logs takes rows whose cargo-mutants logs were not
      kept, as their record says; only the first smoke run lacks them.

State is the request history, mutants/SUITE/requests.jsonl (the last line for a ticket wins), and the
committed records: mutants/SUITE/wave-NN.jsonl.gz, one row an identity in shard order, and
wave-NN.receipt.json. The request at the head of measure/559 that the history doesn't hold is the open one.
Every row is checked against the job's own meta, manifest, baseline and cargo-mutants log, in its artifacts.
"""
import argparse, collections, datetime, glob, gzip, hashlib, importlib.util, json, os, re, secrets, subprocess, sys, tempfile, time

SPEC = os.path.dirname(os.path.abspath(__file__))
REPO = "DontPanic345/sansfiat"
BRANCH = "measure/559"
SHARDS = 512
WAVE_SHARDS = 16
ATTEMPTS = 3
WAIT = 6 * 60          # seconds one call waits on a run
RUN_START = 15 * 60    # seconds a request may wait for its run to start
TOOL_FILES = ["worker.sh", "mutants.sh", "mutants.py", "nextest.toml"]
TOOLS = re.compile(r"cargo-mutants 27\.1\.0 cargo-nextest 0\.9\.152( |$)")
TOOLCHAIN = re.compile(r"rustc 1\.100\.1 ")
OUTCOMES = {"CaughtMutant", "MissedMutant", "Timeout", "Unviable"}
MAIN = {"source": "517050fc568b6cb6154479eb88afd60f7f29fb04", "manifest": "mutants/manifest-main.txt.gz",
        "manifest_sha": "5f3d99d39b7159036116c7c99d7e44b89c69a2bf105a8152cf69367f076ce269"}
SUMMARY = re.compile(r"Summary \[[^\]]*\]\s+(?:\d+/)?(\d+) tests? run: ([^\n]*)")


def _load_mutants():
    spec = importlib.util.spec_from_file_location("mutants_py", os.path.join(SPEC, "mutants.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M = _load_mutants()  # the recorder's own reading of a log: its FAIL lines and ANSI codes


class Stop(Exception):
    """The call ends here with `code`, and `msg` is its one line."""

    def __init__(self, code, msg):
        super().__init__(msg)
        self.code = code
        self.msg = msg


def fault(msg):
    return Stop(2, "fault: " + msg)


def now():
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def epoch(stamp):
    """An ISO time, with Z or an offset, as seconds since the epoch."""
    return datetime.datetime.fromisoformat(stamp.replace("Z", "+00:00")).timestamp()


def read(path):
    with open(path, errors="replace") as f:
        return f.read()


def git(*args, input=None, env=None):
    out = subprocess.run(["git", "-C", SPEC, *args], capture_output=True, text=True, input=input, env=env)
    if out.returncode:
        raise fault(f"git {args[0]}: {out.stderr.strip()[:300]}")
    return out.stdout.strip()


def gh(*args):
    out = subprocess.run(["gh", *args], capture_output=True, text=True)
    if out.returncode:
        raise fault(f"gh {args[0]}: {out.stderr.strip()[:300]}")
    return out.stdout


def suite_config(suite):
    if suite == "main":
        return dict(MAIN)
    if suite == "branch":
        path = os.path.join(SPEC, "branch-target.md")
        if not os.path.exists(path):
            raise fault("the branch suite needs branch-target.md")
        found = re.search(r"\b[0-9a-f]{40}\b", read(path))
        if not found:
            raise fault("branch-target.md names no commit")
        return {"source": found.group(0), "manifest": "mutants/manifest-branch.txt.gz", "manifest_sha": None}
    raise fault(f"no suite {suite}: main and branch are measured")


def load_manifest(cfg):
    path = os.path.join(SPEC, cfg["manifest"])
    if not os.path.exists(path):
        raise fault(f"no manifest at {cfg['manifest']}")
    with gzip.open(path, "rt") as f:
        text = f.read()
    sha = hashlib.sha256(text.encode()).hexdigest()
    if cfg["manifest_sha"] and sha != cfg["manifest_sha"]:
        raise fault("the manifest is not the pinned one")
    names = text.splitlines()
    index = {}
    for i, name in enumerate(names):
        if name in index:
            raise fault(f"the manifest names {name} twice")
        index[name] = i
    return {"sha": sha, "names": names, "index": index, "total": len(names)}


def identities_of(request, total):
    """The manifest positions a request measures: shard s holds s, s+of, … below the total."""
    out = set()
    for s in request["shards"]:
        out.update(range(s, total, request["of"]))
    return sorted(out)


def wave_of(position):
    return (position % SHARDS) // WAVE_SHARDS + 1


def parse_summary(text):
    found = list(SUMMARY.finditer(text))
    if not found:
        return None
    m = found[-1]
    skipped = re.search(r"(\d+) skipped", m.group(2))
    failed = sum(int(n) for n in re.findall(r"(\d+) (?:failed|timed out)", m.group(2)))
    return {"ran": int(m.group(1)), "skipped": int(skipped.group(1)) if skipped else 0, "failed": failed}


def killers_in(text):
    out = set()
    for line in M.ANSI.sub("", text).splitlines():
        hit = M.FAIL.match(line)
        if hit:
            out.add(hit.group(1) + " " + hit.group(2))
    return out


# ---- the request history ----

def history_file(suite):
    return os.path.join(SPEC, "mutants", suite, "requests.jsonl")


def load_history(suite):
    entries = {}
    if os.path.exists(history_file(suite)):
        for line in read(history_file(suite)).splitlines():
            if line.strip():
                entry = json.loads(line)
                entries[entry["ticket"]] = entry
    return entries


def save_entry(suite, entry):
    os.makedirs(os.path.dirname(history_file(suite)), exist_ok=True)
    with open(history_file(suite), "a") as f:
        f.write(json.dumps(entry, sort_keys=True) + "\n")


def new_entry(suite, request, commit, total, status, submitted):
    return {"ticket": request["ticket"], "suite": suite, "request": request, "commit": commit,
            "identities": identities_of(request, total), "status": status, "submitted": submitted}


# ---- the committed records ----

def wave_path(suite, wave, ext):
    return os.path.join(SPEC, "mutants", suite, f"wave-{wave:02d}.{ext}")


def load_waves(suite):
    rows = {}
    for path in sorted(glob.glob(os.path.join(SPEC, "mutants", suite, "wave-*.jsonl.gz"))):
        with gzip.open(path, "rt") as f:
            for line in f:
                if line.strip():
                    row = json.loads(line)
                    rows[row["position"]] = row
    return rows


def write_wave(suite, wave, rows):
    os.makedirs(os.path.dirname(wave_path(suite, wave, "x")), exist_ok=True)
    body = "".join(json.dumps(rows[p], sort_keys=True) + "\n" for p in sorted(rows)).encode()
    with gzip.GzipFile(filename=wave_path(suite, wave, "jsonl.gz"), mode="wb", mtime=0) as f:
        f.write(body)


def same_row(a, b):
    return (a["name"], a["outcome"], a["killers"]) == (b["name"], b["outcome"], b["killers"])


def merge_rows(suite, cfg, man, rows, entry, history):
    """Adds a collected request's rows to the waves and rewrites the receipts of the waves it touches."""
    existing = load_waves(suite)
    fresh = {}
    for position, row in rows.items():
        if position in existing:
            if same_row(existing[position], row):
                continue
            raise fault(f"conflicting records for {row['name']}: {existing[position]['outcome']} and {row['outcome']}")
        fresh[position] = row
    existing.update(fresh)
    touched = {wave_of(p) for p in entry["identities"]} | {wave_of(p) for p in fresh}
    for wave in sorted(touched):
        write_wave(suite, wave, {p: r for p, r in existing.items() if wave_of(p) == wave})
    for wave in sorted(touched):
        write_receipt(suite, cfg, man, wave, existing, history)


def write_receipt(suite, cfg, man, wave, rows, history):
    expected = [p for p in range(man["total"]) if wave_of(p) == wave]
    done = [p for p in expected if p in rows]
    requests = []
    for e in history.values():
        if e.get("suite") == suite and any(wave_of(p) == wave for p in e["identities"]):
            requests.append({"ticket": e["ticket"], "status": e["status"], "commit": e["commit"],
                             "run": e.get("run"), "url": e.get("url"), "conclusion": e.get("conclusion"),
                             "of": e["request"]["of"], "shards": e["request"]["shards"],
                             "deadline": e["request"].get("deadline"), "meta": e.get("meta")})
    receipt = {"suite": suite, "wave": wave, "shards": [WAVE_SHARDS * (wave - 1), WAVE_SHARDS * wave - 1],
               "source": cfg["source"], "manifest": man["sha"], "mutants": man["total"],
               "identities": {"expected": len(expected), "done": len(done),
                              "outstanding": [p for p in expected if p not in rows]},
               "requests": sorted(requests, key=lambda r: r["ticket"]), "updated": now()}
    with open(wave_path(suite, wave, "receipt.json"), "w") as f:
        f.write(json.dumps(receipt, indent=2, sort_keys=True) + "\n")


# ---- the artifacts of one run ----

def job_logs(jobdir):
    """cargo-mutants' outcome and log for each mutant the job's run folders hold: name -> (outcome, log path)."""
    logs = {}
    for out in glob.glob(os.path.join(jobdir, "run.*", "mutants.out", "outcomes.json")):
        base = os.path.dirname(out)
        with open(out) as f:
            for o in json.load(f)["outcomes"]:
                sc = o["scenario"]
                if isinstance(sc, dict) and "Mutant" in sc:
                    logs[sc["Mutant"]["name"]] = (o["summary"], os.path.join(base, o["log_path"]))
    return logs


def check_row(rec, inv, inv_n, logs, no_logs):
    """Refuses what the row claims and the job's own logs don't show. Returns whether the logs checked it."""
    name, outcome, killers = rec["name"], rec["outcome"], rec["killers"]
    if outcome not in OUTCOMES:
        raise fault(f"{name}: outcome {outcome} is not one the campaign knows")
    foreign = [k for k in killers if k not in inv]
    if foreign:
        raise fault(f"{name}: names tests outside the inventory, {foreign[:3]}")
    if no_logs:
        return False
    if name not in logs:
        raise fault(f"{name}: no cargo-mutants log in the artifacts")
    summary, path = logs[name]
    if summary != outcome:
        raise fault(f"{name}: recorded {outcome}, cargo-mutants says {summary}")
    text = read(path)
    derived = killers_in(text)
    if derived != set(killers):
        raise fault(f"{name}: its killers differ from the log's FAIL lines")
    if outcome in {"CaughtMutant", "MissedMutant"}:
        s = parse_summary(M.ANSI.sub("", text))
        if s is None:
            raise fault(f"{name}: the log has no nextest summary")
        covered = s["ran"] + s["skipped"]
        if covered != inv_n:
            raise fault(f"{name}: a filtered run covered {covered} of the {inv_n} tests in the inventory")
        if rec.get("covered") not in (None, covered):
            raise fault(f"{name}: records {rec['covered']} tests, the log {covered}")
        if (outcome == "CaughtMutant") != bool(derived):
            raise fault(f"{name}: {outcome} with {len(derived)} failing tests in its log")
    return True


def check_job(jobdir, shard, attempt, entry, man, no_logs):
    """One shard's job: its rows, checked, and what it left outstanding. Refuses a job that isn't the request's."""
    name = os.path.basename(jobdir)
    request = entry["request"]

    def path(f):
        return os.path.join(jobdir, f)

    info = {"artifact": name, "stopped": None, "measured": 0, "missing": [], "meta": None}
    if not os.path.exists(path("meta.json")):
        info["stopped"] = "no meta.json"
        info["missing"] = identities_of({"of": request["of"], "shards": [shard]}, man["total"])
        return {}, info
    meta = json.loads(read(path("meta.json")))
    if meta.get("request") != request:
        raise fault(f"{name}: ran a request other than the one submitted")
    if meta.get("source") != request["source"]:
        raise fault(f"{name}: source {meta.get('source')} is not {request['source']}")
    if meta.get("manifest") != man["sha"] or meta.get("mutants") != man["total"]:
        raise fault(f"{name}: manifest {meta.get('manifest')} of {meta.get('mutants')} is not the pinned one")
    if not os.path.exists(path("manifest.txt")) or hashlib.sha256(read(path("manifest.txt")).encode()).hexdigest() != man["sha"]:
        raise fault(f"{name}: its manifest.txt is not the pinned one")
    if not TOOLS.match(str(meta.get("tools"))):
        raise fault(f"{name}: tools are {meta.get('tools')}")
    if not TOOLCHAIN.match(str(meta.get("rustc"))):
        raise fault(f"{name}: toolchain is {meta.get('rustc')}")
    if str(meta.get("run")) != str(entry["run"]):
        raise fault(f"{name}: ran as run {meta.get('run')}, not {entry['run']}")
    if meta.get("shard") != shard:
        raise fault(f"{name}: meta says shard {meta.get('shard')}")
    info["meta"] = {k: meta.get(k) for k in ("tools", "rustc", "cpu", "manifest", "mutants", "source")}
    expected = set(range(shard, man["total"], request["of"]))
    info["missing"] = sorted(expected)
    if not os.path.exists(path("tests.txt")):
        return {}, info
    inventory = [line for line in read(path("tests.txt")).splitlines() if line.strip()]
    baseline = parse_summary(M.ANSI.sub("", read(path("baseline.log")))) if os.path.exists(path("baseline.log")) else None
    if baseline is None:
        return {}, info  # cut off before its unmutated run ended: nothing measured
    if baseline["failed"] or baseline["ran"] + baseline["skipped"] != len(inventory):
        raise fault(f"{name}: the unmutated run does not cover its {len(inventory)} tests, or some failed")
    inv, inv_n = set(inventory), len(inventory)
    logs = job_logs(jobdir)
    rows, seen = {}, {}
    records = [json.loads(line) for line in read(path("records.jsonl")).splitlines() if line.strip()] \
        if os.path.exists(path("records.jsonl")) else []
    for rec in records:
        if rec["name"] not in man["index"]:
            raise fault(f"{name}: {rec['name']} is not in the manifest")
        position = man["index"][rec["name"]]
        if position not in expected:
            raise fault(f"{name}: foreign identity {rec['name']} at {position}, outside shard {shard}")
        if position in seen:
            if seen[position] == rec:
                continue  # the same row twice counts once
            raise fault(f"{name}: two different rows for {rec['name']}")
        checked = check_row(rec, inv, inv_n, logs, no_logs)
        seen[position] = rec
        rows[position] = {"position": position, "name": rec["name"], "file": rec["file"], "outcome": rec["outcome"],
                          "killers": sorted(rec["killers"]), "covered": rec.get("covered"), "build": rec.get("build"),
                          "test": rec.get("test"), "checked": checked, "ticket": entry["ticket"], "run": str(entry["run"]),
                          "shard": shard, "attempt": attempt}
    status = json.loads(read(path("status.json"))) if os.path.exists(path("status.json")) else None
    stopped = status.get("stopped") if status else None
    missing = sorted(expected - set(rows))
    if missing and status is not None and stopped is None:
        raise fault(f"{name}: ran to its end without a row for {missing[:5]}")
    info.update(stopped=stopped, measured=len(rows), missing=missing)
    return rows, info


def collect(entry, root, man, no_logs):
    """Every row the artifacts under ROOT hold for the request, checked and merged; and each job's account."""
    request = entry["request"]
    rows, jobs = {}, []
    for jobdir in sorted(glob.glob(os.path.join(root, "shard-*-attempt-*"))):
        m = re.fullmatch(r"shard-(\d+)-attempt-(\d+)", os.path.basename(jobdir))
        if not m:
            raise fault(f"unknown artifact {os.path.basename(jobdir)}")
        shard, attempt = int(m[1]), int(m[2])
        if shard not in request["shards"]:
            raise fault(f"an artifact for shard {shard}, which the request does not ask for")
        got, info = check_job(jobdir, shard, attempt, entry, man, no_logs)
        jobs.append(info)
        for position, row in got.items():
            if position in rows and same_row(rows[position], row):
                continue
            if position in rows:
                raise fault(f"conflicting rows for {row['name']} from two jobs")
            rows[position] = row
    metas = [j["meta"] for j in jobs if j["meta"]]
    return rows, jobs, (metas[0] if metas else None)


def download(run_id, dest):
    out = subprocess.run(["gh", "run", "download", str(run_id), "--repo", REPO, "--dir", dest],
                         capture_output=True, text=True)
    if out.returncode and "no valid artifacts" not in out.stderr:
        raise fault(f"gh run download {run_id}: {out.stderr.strip()[:300]}")


def find_run(commit):
    runs = json.loads(gh("run", "list", "--repo", REPO, "--branch", BRANCH, "--event", "push", "--limit", "60",
                         "--json", "databaseId,headSha,status,conclusion,createdAt"))
    return next((r for r in runs if r["headSha"] == commit), None)


def wait_run(run_id):
    end = time.time() + WAIT
    while True:
        view = json.loads(gh("run", "view", str(run_id), "--repo", REPO, "--json", "status,conclusion,jobs"))
        if view["status"] == "completed" or time.time() >= end:
            return view
        time.sleep(30)


def jobs_line(view):
    jobs = view.get("jobs") or []
    done = sum(1 for j in jobs if j.get("status") == "completed")
    return f"{done}/{len(jobs)} jobs done"


# ---- the branch and the requests ----

def fetch_head(branch):
    git("fetch", "-q", "origin", branch)
    return git("rev-parse", "FETCH_HEAD")


def pushed_tools():
    """The tools commit: this checkout's HEAD, which must carry the committed harness and be on origin."""
    dirty = git("status", "--porcelain", "--", *TOOL_FILES)
    if dirty:
        raise fault("commit the tool files before a request names them: " + dirty.replace("\n", "; "))
    branch = git("symbolic-ref", "--short", "-q", "HEAD")
    if not branch:
        raise fault("a request names a tools commit on a branch: check one out")
    head = git("rev-parse", "HEAD")
    git("fetch", "-q", "origin", branch)
    if subprocess.run(["git", "-C", SPEC, "merge-base", "--is-ancestor", head, "FETCH_HEAD"]).returncode:
        git("push", "-q", "origin", f"HEAD:refs/heads/{branch}")
    return head


def make_request_commit(parent, request):
    """A commit on PARENT whose tree is PARENT's with request.json replaced: the workflow reads nothing else."""
    body = json.dumps(request, indent=2) + "\n"
    with tempfile.TemporaryDirectory(prefix="campaign-index-") as tmp:
        env = {**os.environ, "GIT_INDEX_FILE": os.path.join(tmp, "index")}
        git("read-tree", parent, env=env)
        blob = git("hash-object", "-w", "--stdin", input=body)
        git("update-index", "--add", "--cacheinfo", f"100644,{blob},request.json", env=env)
        tree = git("write-tree", env=env)
    return git("commit-tree", tree, "-p", parent, "-m", f"Request: {request['ticket']}")


def next_request(suite, first, last, total, done, attempts):
    """The next request, or None when the range is recorded. Waves of whole shards; a shard partly done goes
    as singletons, its outstanding identities (of = the manifest's length), at most sixteen to a request."""
    pending = [s for s in range(first, last + 1) if any(p not in done for p in range(s, total, SHARDS))]
    if not pending:
        return None
    first_pending = pending[0]
    if any(p in done for p in range(first_pending, total, SHARDS)):
        outstanding = []
        for s in pending:
            outstanding += [p for p in range(s, total, SHARDS) if p not in done]
            if len(outstanding) >= WAVE_SHARDS:
                break
        request = {"of": total, "shards": outstanding[:WAVE_SHARDS]}
    else:
        end = (first_pending // WAVE_SHARDS) * WAVE_SHARDS + WAVE_SHARDS - 1
        shards = []
        for s in pending:
            if s > end or any(p in done for p in range(s, total, SHARDS)):
                break
            shards.append(s)
        request = {"of": SHARDS, "shards": shards}
    identities = identities_of(request, total)
    stuck = [p for p in identities if p not in done and attempts[p] >= ATTEMPTS]
    if stuck:
        raise fault(f"identities {stuck[:5]} have no row after {ATTEMPTS} attempts: look at their jobs")
    request["identities"] = identities
    return request


def attempts_of(history, suite):
    counts = collections.Counter()
    for e in history.values():
        if e.get("suite") == suite and e["status"] in ("collected", "imported"):
            counts.update(e["identities"])
    return counts


def submit(suite, cfg, req, deadline, history):
    tools = pushed_tools()
    ticket = f"{suite}-{time.strftime('%Y%m%d%H%M%S', time.gmtime())}-{secrets.token_hex(3)}"
    request = {"ticket": ticket, "suite": suite, "tools": tools, "source": cfg["source"], "of": req["of"],
               "shards": req["shards"]}
    if deadline:
        request["deadline"] = deadline
    commit = make_request_commit(fetch_head(BRANCH), request)
    entry = {"ticket": ticket, "suite": suite, "request": request, "commit": commit,
             "identities": req["identities"], "status": "submitted", "submitted": now()}
    save_entry(suite, entry)
    history[ticket] = entry
    try:
        git("push", "-q", "origin", f"{commit}:refs/heads/{BRANCH}")
    except Stop as err:
        entry["status"] = "failed"
        entry["note"] = err.msg
        save_entry(suite, entry)
        raise
    return entry


def commit_time(commit):
    return git("show", "-s", "--format=%cI", commit)


def cmd_run(suite, first, last, deadline):
    if not (0 <= first <= last < SHARDS):
        raise fault(f"shards {first} to {last} are not in 0 to {SHARDS - 1}")
    if deadline is not None and not (1 <= deadline <= 135):
        raise fault("--deadline is 1 to 135 minutes")
    cfg = suite_config(suite)
    man = load_manifest(cfg)
    total = man["total"]
    history = load_history(suite)
    head = fetch_head(BRANCH)
    head_request = json.loads(git("show", f"{head}:request.json"))
    if head_request["ticket"] not in history:
        entry = new_entry(suite, head_request, head, total, "submitted", commit_time(head))
        save_entry(suite, entry)
        history[entry["ticket"]] = entry
    open_entries = [e for e in history.values() if e.get("suite") == suite and e["status"] == "submitted"]
    if len(open_entries) > 1:
        raise fault("more than one request is open: " + ", ".join(e["ticket"] for e in open_entries))
    if open_entries:
        e = open_entries[0]
        run = find_run(e["commit"])
        if run is None:
            if time.time() - epoch(e["submitted"]) > RUN_START:
                raise fault(f"no run for {e['commit'][:10]} after 15 minutes")
            raise Stop(75, f"{e['ticket']}: waiting for its run to start")
        view = wait_run(run["databaseId"])
        if view["status"] != "completed":
            raise Stop(75, f"{e['ticket']}: run {run['databaseId']} {jobs_line(view)}")
        collect_open(suite, cfg, man, history, e, run["databaseId"], view.get("conclusion"), no_logs=False)
    done = set(load_waves(suite))
    need = [p for s in range(first, last + 1) for p in range(s, total, SHARDS)]
    outstanding = [p for p in need if p not in done]
    label = f"{suite} shards {first}-{last}"
    if not outstanding:
        raise Stop(0, f"{label}: all {len(need)} identities recorded, waves {wave_of(first)}-{wave_of(last)}")
    req = next_request(suite, first, last, total, done, attempts_of(history, suite))
    entry = submit(suite, cfg, req, deadline, history)
    raise Stop(75, f"{label}: submitted {entry['ticket']}, {len(req['identities'])} identities in "
                   f"{len(req['shards'])} {'singletons' if req['of'] == total else 'shards'}; "
                   f"{len(outstanding)} of {len(need)} outstanding")


def collect_open(suite, cfg, man, history, entry, run_id, conclusion, no_logs):
    entry["run"] = str(run_id)
    entry["url"] = f"https://github.com/{REPO}/actions/runs/{run_id}"
    with tempfile.TemporaryDirectory(prefix="campaign-") as tmp:
        download(run_id, tmp)
        rows, jobs, meta = collect(entry, tmp, man, no_logs)
    entry.update(status="collected", conclusion=conclusion, collected=now(), jobs=jobs, meta=meta, rows=len(rows))
    history[entry["ticket"]] = entry
    merge_rows(suite, cfg, man, rows, entry, history)
    save_entry(suite, entry)


def cmd_import(suite, run_id, root, commit, no_logs):
    cfg = suite_config(suite)
    man = load_manifest(cfg)
    history = load_history(suite)
    jobs = sorted(glob.glob(os.path.join(root, "shard-*-attempt-*")))
    if not jobs:
        raise fault(f"no shard artifacts under {root}")
    request = json.loads(read(os.path.join(jobs[0], "meta.json")))["request"]
    if request["suite"] != suite or request["ticket"] in history:
        raise fault(f"{request['ticket']} is not a new {suite} request")
    entry = new_entry(suite, request, commit, man["total"], "imported", now())
    entry["run"] = str(run_id)
    entry["url"] = f"https://github.com/{REPO}/actions/runs/{run_id}"
    rows, infos, meta = collect(entry, root, man, no_logs)
    entry.update(collected=now(), jobs=infos, meta=meta, rows=len(rows), note="no cargo-mutants logs kept" if no_logs else "")
    history[entry["ticket"]] = entry
    merge_rows(suite, cfg, man, rows, entry, history)
    save_entry(suite, entry)
    raise Stop(0, f"imported {request['ticket']}: {len(rows)} rows of {len(entry['identities'])} identities")


def main(argv):
    ap = argparse.ArgumentParser(prog="campaign.py")
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("suite")
    r.add_argument("first", type=int)
    r.add_argument("last", type=int)
    r.add_argument("--deadline", type=int)
    i = sub.add_parser("import")
    i.add_argument("suite")
    i.add_argument("run")
    i.add_argument("dir")
    i.add_argument("--commit", required=True)
    i.add_argument("--no-logs", action="store_true")
    a = ap.parse_args(argv)
    try:
        if a.cmd == "run":
            cmd_run(a.suite, a.first, a.last, a.deadline)
        else:
            cmd_import(a.suite, a.run, a.dir, a.commit, a.no_logs)
    except Stop as stop:
        print(stop.msg)
        return stop.code
    except (OSError, ValueError, KeyError, json.JSONDecodeError) as err:
        print(f"fault: {err}")
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
