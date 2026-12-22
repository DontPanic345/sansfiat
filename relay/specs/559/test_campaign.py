"""The campaign's collector on made-up records: python3 -m unittest test_campaign (from this folder).

Each test builds a job's artifacts in a temporary folder, as worker.sh leaves them, and checks what the
collector takes and refuses. The real suite, its manifest and its tests are not needed: the fixture has
twelve mutants and seven tests, and the request is shard 0 of 4.
"""
import gzip, hashlib, json, os, subprocess, tempfile, unittest
from unittest import mock

import campaign as C  # campaign.M is the recorder, mutants.py

NAMES = [f"core/src/a.rs:{i}:1: replace x with y" for i in range(12)]
TESTS = [f"engine::a t{i}" for i in range(7)]
TOOLS = "cargo-mutants 27.1.0 cargo-nextest 0.9.152 (26ebeda79 2026-11-13)"
RUSTC = "rustc 1.100.1 (20ddd0171 2026-11-25)"
MAN_TEXT = "\n".join(NAMES) + "\n"
MAN = {"sha": hashlib.sha256(MAN_TEXT.encode()).hexdigest(), "names": NAMES,
       "index": {n: i for i, n in enumerate(NAMES)}, "total": len(NAMES)}
REQUEST = {"ticket": "t-1", "suite": "main", "tools": "a" * 40, "source": "b" * 40, "of": 4, "shards": [0]}
IDS = [0, 4, 8]  # shard 0 of 4 in the fixture
ENTRY = {"ticket": "t-1", "suite": "main", "request": REQUEST, "commit": "c" * 40, "identities": IDS,
         "status": "submitted", "run": "42"}

CAUGHT = "Summary [   1.000s] 7 tests run: 6 passed, 1 failed\n FAIL [   0.1s] engine::a t2\n"
MISSED = "Summary [   1.000s] 7 tests run: 7 passed\n"
FILTERED = "Summary [   1.000s] 3 tests run: 3 passed\n"
TIMED = "Summary [ 600.0s] 2/7 tests run: 1 passed, 1 timed out\n TIMEOUT [ 120.0s] engine::a t3\n"
UNVIABLE = "error: could not compile\n"
BASELINE = "Summary [ 9.0s] 7 tests run: 7 passed\n"


def read(path):
    with open(path) as f:
        return f.read()


def jload(path):
    return json.loads(read(path))


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)


def make_job(root, shard=0, of=4, rows=(), logs=True, status="complete", meta_patch=None, request=REQUEST):
    """A job folder: rows is (name, outcome, killers, log text) for each mutant the job measured."""
    job = os.path.join(root, f"shard-{shard}-attempt-1")
    meta = {"request": request, "source": request["source"], "shard": shard, "manifest": MAN["sha"],
            "mutants": MAN["total"], "tools": TOOLS, "rustc": RUSTC, "run": "42", "cpu": "4"}
    meta.update(meta_patch or {})
    write(os.path.join(job, "meta.json"), json.dumps(meta))
    write(os.path.join(job, "manifest.txt"), MAN_TEXT)
    write(os.path.join(job, "tests.txt"), "\n".join(TESTS) + "\n")
    write(os.path.join(job, "baseline.log"), BASELINE)
    recs, outs = [], []
    for i, (name, outcome, killers, text) in enumerate(rows):
        recs.append({"name": name, "file": name.split(":")[0], "outcome": outcome, "killers": killers,
                     "covered": 7 if outcome in ("CaughtMutant", "MissedMutant") else None, "build": 1.0, "test": 2.0})
        log = f"log/{i}.log"
        if logs:
            write(os.path.join(job, "run.x", "mutants.out", log), text)
        outs.append({"scenario": {"Mutant": {"name": name}}, "summary": outcome, "log_path": log})
    if logs and outs:
        write(os.path.join(job, "run.x", "mutants.out", "outcomes.json"), json.dumps({"outcomes": outs}))
    write(os.path.join(job, "records.jsonl"), "".join(json.dumps(r) + "\n" for r in recs))
    if status is not None:
        write(os.path.join(job, "status.json"), json.dumps({"stopped": None if status == "complete" else status,
                                                           "measured": [], "not_started": []}))
    return job


def clean_rows():
    return [(NAMES[0], "CaughtMutant", ["engine::a t2"], CAUGHT),
            (NAMES[4], "MissedMutant", [], MISSED),
            (NAMES[8], "Timeout", ["engine::a t3"], TIMED)]


class Collector(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name

    def tearDown(self):
        self.tmp.cleanup()

    def job(self, **kw):
        return make_job(self.root, **kw)

    def check(self, job, no_logs=False, entry=ENTRY):
        return C.check_job(job, 0, 1, entry, MAN, no_logs)

    def test_a_clean_job_gives_its_rows_checked_against_its_logs(self):
        rows, info = self.check(self.job(rows=clean_rows()))
        self.assertEqual(sorted(rows), IDS)
        self.assertTrue(all(r["checked"] for r in rows.values()))
        self.assertEqual(info["missing"], [])

    def test_a_filtered_run_is_refused(self):
        job = self.job(rows=[(NAMES[0], "MissedMutant", [], FILTERED)])
        with self.assertRaises(C.Stop) as err:
            self.check(job)
        self.assertIn("filtered run covered 3 of the 7", err.exception.msg)

    def test_a_missing_row_in_a_job_that_ran_to_its_end_is_refused(self):
        job = self.job(rows=clean_rows()[:2])
        with self.assertRaises(C.Stop) as err:
            self.check(job)
        self.assertIn("without a row", err.exception.msg)

    def test_a_missing_row_after_a_deadline_is_outstanding(self):
        job = self.job(rows=clean_rows()[:1], status="deadline")
        rows, info = self.check(job)
        self.assertEqual(sorted(rows), [0])
        self.assertEqual(info["missing"], [4, 8])
        self.assertEqual(info["stopped"], "deadline")

    def test_the_same_row_twice_counts_once(self):
        job = self.job(rows=clean_rows())
        rec = [json.loads(l) for l in read(os.path.join(job, "records.jsonl")).splitlines()]
        with open(os.path.join(job, "records.jsonl"), "a") as f:
            f.write(json.dumps(rec[0]) + "\n")
        rows, _ = self.check(job)
        self.assertEqual(len(rows), 3)

    def test_a_conflicting_row_is_refused(self):
        job = self.job(rows=clean_rows())
        with open(os.path.join(job, "records.jsonl"), "a") as f:
            f.write(json.dumps({"name": NAMES[0], "file": "a", "outcome": "MissedMutant", "killers": [],
                                "covered": 7}) + "\n")
        with self.assertRaises(C.Stop) as err:
            self.check(job)
        self.assertIn("two different rows", err.exception.msg)

    def test_the_wrong_source_tools_manifest_toolchain_or_run_is_refused(self):
        cases = {
            "source": {"source": "c" * 40},
            "tools": {"tools": "cargo-mutants 27.0.0 cargo-nextest 0.9.152 (x)"},
            "manifest": {"manifest": "d" * 64},
            "toolchain": {"rustc": "rustc 1.99.0 (x)"},
            "run": {"run": "43"},
        }
        for label, patch in cases.items():
            with self.subTest(label), tempfile.TemporaryDirectory() as root:
                job = make_job(root, rows=clean_rows(), meta_patch=patch)
                with self.assertRaises(C.Stop, msg=label):
                    C.check_job(job, 0, 1, ENTRY, MAN, False)

    def test_a_job_that_ran_another_request_is_refused(self):
        other = dict(REQUEST, shards=[1])
        job = self.job(rows=clean_rows(), meta_patch={"request": other})
        with self.assertRaises(C.Stop):
            self.check(job)

    def test_a_foreign_identity_is_refused(self):
        job = self.job(rows=[("core/src/nowhere.rs:1:1: not in the manifest", "MissedMutant", [], MISSED)])
        with self.assertRaises(C.Stop) as err:
            self.check(job)
        self.assertIn("not in the manifest", err.exception.msg)
        job = self.job(rows=[(NAMES[1], "MissedMutant", [], MISSED)])  # position 1 is shard 1's
        with self.assertRaises(C.Stop) as err:
            self.check(job)
        self.assertIn("foreign identity", err.exception.msg)

    def test_a_record_its_log_does_not_show_is_refused(self):
        job = self.job(rows=[(NAMES[0], "CaughtMutant", ["engine::a t5"], CAUGHT)])
        with self.assertRaises(C.Stop) as err:
            self.check(job)
        self.assertIn("killers differ", err.exception.msg)
        job = self.job(rows=[(NAMES[4], "CaughtMutant", ["engine::a t2"], MISSED)])
        with self.assertRaises(C.Stop):
            self.check(job)

    def test_an_outcome_cargo_mutants_did_not_give_is_refused(self):
        job = self.job(rows=[(NAMES[4], "MissedMutant", [], MISSED)])
        outs = os.path.join(job, "run.x", "mutants.out", "outcomes.json")
        data = jload(outs)
        data["outcomes"][0]["summary"] = "CaughtMutant"
        with open(outs, "w") as f:
            json.dump(data, f)
        with self.assertRaises(C.Stop) as err:
            self.check(job)
        self.assertIn("cargo-mutants says", err.exception.msg)

    def test_a_killer_outside_the_inventory_is_refused(self):
        job = self.job(rows=[(NAMES[0], "CaughtMutant", ["engine::gone t9"], CAUGHT)])
        with self.assertRaises(C.Stop) as err:
            self.check(job)
        self.assertIn("outside the inventory", err.exception.msg)

    def test_a_job_with_no_logs_is_taken_as_its_record_only_when_allowed(self):
        job = self.job(rows=clean_rows(), logs=False)
        with self.assertRaises(C.Stop):
            self.check(job)
        rows, _ = self.check(job, no_logs=True)
        self.assertEqual(sorted(rows), IDS)
        self.assertFalse(rows[0]["checked"])

    def test_an_unrequested_shard_is_refused_by_collect(self):
        self.job(rows=clean_rows())
        make_job(self.root, shard=9, rows=[])
        with self.assertRaises(C.Stop) as err:
            C.collect(ENTRY, self.root, MAN, False)
        self.assertIn("shard 9", err.exception.msg)

    def test_a_job_cut_before_its_baseline_has_no_rows(self):
        job = self.job(rows=clean_rows())
        os.remove(os.path.join(job, "baseline.log"))
        rows, info = self.check(job)
        self.assertEqual(rows, {})
        self.assertEqual(info["missing"], IDS)

    def test_the_summary_reads_a_timed_out_run(self):
        s = C.parse_summary("Summary [ 600.0s] 117/535 tests run: 97 passed, 4 failed, 16 timed out, 7 skipped")
        self.assertEqual(s, {"ran": 535, "skipped": 7, "failed": 20})


class Waves(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.spec = self.tmp.name
        self.patch = mock.patch.object(C, "SPEC", self.spec)
        self.patch.start()

    def tearDown(self):
        self.patch.stop()
        self.tmp.cleanup()

    def rows(self, outcome="MissedMutant", positions=IDS):
        return {p: {"position": p, "name": NAMES[p], "file": "core/src/a.rs", "outcome": outcome, "killers": [],
                    "covered": 7, "build": 1.0, "test": 2.0, "checked": True, "ticket": "t-1", "run": "42",
                    "shard": 0, "attempt": 1} for p in positions}

    def wave_text(self):
        with gzip.open(C.wave_path("main", 1, "jsonl.gz"), "rt") as f:
            return f.read()

    def test_merge_is_idempotent_and_a_conflict_writes_nothing(self):
        history = {"t-1": dict(ENTRY)}
        cfg = {"source": REQUEST["source"]}
        C.merge_rows("main", cfg, MAN, self.rows(), dict(ENTRY), history)
        first = self.wave_text()
        C.merge_rows("main", cfg, MAN, self.rows(), dict(ENTRY), history)
        self.assertEqual(self.wave_text(), first)
        with self.assertRaises(C.Stop):
            C.merge_rows("main", cfg, MAN, self.rows("CaughtMutant", [0]), dict(ENTRY), history)
        self.assertEqual(self.wave_text(), first)
        receipt = jload(C.wave_path("main", 1, "receipt.json"))
        self.assertEqual(receipt["identities"]["done"], 3)
        self.assertEqual(receipt["identities"]["outstanding"][:1], [1])

    def test_next_request_is_a_wave_then_singletons_for_a_partly_done_shard(self):
        total = 8275
        req = C.next_request("main", 0, 47, total, set(), collections_counter())
        self.assertEqual((req["of"], req["shards"]), (512, list(range(16))))
        partly = C.next_request("main", 0, 47, total, {0}, collections_counter())
        self.assertEqual(partly["of"], total)
        self.assertEqual(len(partly["shards"]), 16)
        self.assertNotIn(0, partly["shards"])
        self.assertEqual(partly["identities"], partly["shards"])

    def test_an_identity_with_three_failed_attempts_is_a_fault(self):
        counts = collections_counter({5: 3})
        with self.assertRaises(C.Stop) as err:
            C.next_request("main", 5, 5, 8275, set(), counts)
        self.assertIn("after 3 attempts", err.exception.msg)

    def test_the_request_commit_changes_only_request_json(self):
        git = lambda *a: subprocess.run(["git", "-C", self.spec, *a], capture_output=True, text=True, check=True).stdout.strip()
        git("init", "-q")
        git("config", "user.name", "t")
        git("config", "user.email", "t@example.org")
        write(os.path.join(self.spec, ".github", "workflows", "w.yml"), "name: w\n")
        write(os.path.join(self.spec, "request.json"), "{}\n")
        git("add", "-A")
        git("commit", "-q", "-m", "base")
        parent = git("rev-parse", "HEAD")
        commit = C.make_request_commit(parent, REQUEST)
        self.assertEqual(git("rev-parse", commit + "^"), parent)
        self.assertEqual(json.loads(git("show", commit + ":request.json")), REQUEST)
        self.assertEqual(git("show", commit + ":.github/workflows/w.yml"), "name: w")


def collections_counter(extra=None):
    import collections
    counts = collections.Counter()
    counts.update(extra or {})
    return counts


class Recorder(unittest.TestCase):
    def test_the_recorder_writes_how_many_tests_a_summary_covered(self):
        M = C.M
        with tempfile.TemporaryDirectory() as home, tempfile.TemporaryDirectory() as out:
            M.HERE = home
            os.makedirs(os.path.join(home, "mutants"))
            log = os.path.join(out, "mutants.out", "log", "0.log")
            write(log, CAUGHT)
            write(os.path.join(out, "mutants.out", "outcomes.json"), json.dumps({"outcomes": [
                {"scenario": {"Mutant": {"name": NAMES[0], "file": "core/src/a.rs"}}, "summary": "CaughtMutant",
                 "log_path": "log/0.log", "phase_results": []}]}))
            M.record("rec-test", out)
            row = [json.loads(l) for l in read(os.path.join(home, "mutants", "rec-test.jsonl")).splitlines()][0]
            self.assertEqual(row["covered"], 7)
            self.assertEqual(row["killers"], ["engine::a t2"])
            self.assertEqual(len(M.own_records("rec-test")), 1)


if __name__ == "__main__":
    unittest.main()
