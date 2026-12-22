# The worker, hardened

What build-2 changed, what it ran, and the commands and times. Tools commit `37fbac7`; control main at
`517050fc568b6cb6154479eb88afd60f7f29fb04`.

## What a job does now

`worker.sh REQUEST SHARD ENGINE RESULTS` (worker.yml calls it, unchanged):

- Each identity of the shard, the manifest positions `SHARD, SHARD+OF, …` below its length, is measured **alone**:
  `mutants.sh SUITE p/L` with `L` the manifest's length, so cargo-mutants runs one mutant. Its record is copied to
  `records.jsonl` as it ends.
- No identity starts once `deadline` minutes have passed since the script started. `deadline` is read from the
  request and defaults to 125, inside worker.yml's 150. The campaign never sets it; a test does.
- `status.json` says `stopped` (`null` when every identity was tried, `deadline` or `fault`), the seconds taken,
  the identities measured and the ones not started.
- `mutants.py record` deduplicates on the job's own `LABEL.jsonl` alone. It used to read every collected wave, so a
  tools commit that carries earlier waves would have hidden identities the job had not measured.
- A row carries `covered`: the tests its nextest summary ran plus skipped (542 on main, the whole inventory).

## campaign.py

```
python3 campaign.py run SUITE FIRST LAST [--deadline MINUTES]
python3 campaign.py import SUITE RUN DIR --commit SHA [--no-logs]
python3 -m unittest test_campaign                 # the collector on made-up records: 21 tests
```

`run` does one thing per call and returns within nine minutes (it waits at most six on a run):

| Exit | Meaning |
|---|---|
| 0 | shards FIRST to LAST are all recorded |
| 75 | a request is open, or one was just submitted: call again |
| 2 | a fault that needs a person: the line says what |

It reads the request history `mutants/SUITE/requests.jsonl`, and the open request is the one at the head of
`measure/559` that the history does not hold yet. A wave is the next run of whole shards in one 16-shard group, sent with
`of` 512. A shard partly done goes as singletons: its outstanding identities, `of` 8275, at most sixteen to a request.
Three attempts with no row is a fault. A request names the tools commit (this checkout's HEAD, pushed first if need be)
and the control, and is committed to `measure/559` as `request.json` alone, with the tree the branch had.

Each collected row is checked before it is written. From the job's `meta.json`: the request it ran, the source, the
manifest hash and length, the cargo-mutants and nextest versions, the toolchain, the run id and the shard. From its
`tests.txt` and `baseline.log`: the unmutated run covers the whole inventory and none failed. From its `records.jsonl`
and `run.*/mutants.out`: each row's outcome matches cargo-mutants' `outcomes.json`, its killers match the log's FAIL
lines, its names are inside the inventory and its shard, and a caught or missed row's nextest summary covers all of the
inventory. A row twice counts once; two different rows for one identity are a fault. A job that ran to the end
without a row for one of its identities is a fault; one cut short by its deadline leaves that identity outstanding.

The waves are `mutants/main/wave-NN.jsonl.gz` (one row an identity, in position order) and `wave-NN.receipt.json` (the
run links, source, manifest, tools and toolchain, the expected, done and outstanding identities, and the requests).
`mutants.py matrix` reads them with the rest of `mutants/main/`.

## The tests on made-up records

`test_campaign.py` builds a job's artifacts in a folder and checks what the collector takes and refuses:

- taken: a clean job (caught, missed, timed out, with logs); a deadline-cut job's outstanding identities; the same row
  twice; a job with no logs when `--no-logs` allows it; a summary of `117/535 tests run` read as timed out.
- refused: a filtered run (3 of 7 tests); a missing row in a job that ran to its end; two different rows for one
  identity; the wrong source, tools, manifest, toolchain, run id; a job that ran another request; a foreign identity (not
  in the manifest, or in another shard); a record its log doesn't show (killers, outcome); a killer outside the inventory;
  an unrequested shard; a conflicting record in a wave, which writes nothing.
- the request commit changes only `request.json`; a wave written twice is the same file; the recorder writes `covered`.

All 21 pass: `python3 -W error::ResourceWarning -m unittest test_campaign`.

## Smoke wave, imported

| Run | Request commit | Identities | How it was checked |
|---|---|---|---|
| [50974485960](https://github.com/DontPanic345/sansfiat/actions/runs/50974485960) (`spec-review-smoke-2`, 9b961c9, three timeouts and an unviable) | `9b961c97acdeade5c162fadfbadd88190a087293` | 2670, 2671, 3176, 3237 | against its logs in the artifacts: killers re-derived and equal |
| [50972994671](https://github.com/DontPanic345/sansfiat/actions/runs/50972994671) (`spec-review-smoke-1`, 16 singletons) | `70047ea06f694003308786461fec85b2d7d18799` | 16 positions | `--no-logs`: its artifacts keep no logs (the logs went to `/tmp` in that version), so the rows are taken as recorded |

`import` put them in waves 1, 7, 11–14, 16, 17, 25, 28–32. Run 50972994671's 11 caught and 5 missed rows are not
re-checked against a nextest summary: that is the one gap in the record, and the first smoke run is the only job
without logs.

## The live requests

Both ran on the worker as it stands, with `tools` `37fbac7`. Times are UTC, from GitHub and the collector.

| Request | Shards | Deadline | Run | Submitted | Run completed | Collected |
|---|---|---|---|---|---|---|
| `main-20261222060734-38da76` | `[1]`, of 512 | 8 min | [50987226401](https://github.com/DontPanic345/sansfiat/actions/runs/50987226401) | 06:07:34 | 06:16:24 (8 m 47 s) | 06:19:26 |
| `main-20261222061926-cedc1a` | 16 singletons of shard 1, of 8275 | default 125 | [50989125719](https://github.com/DontPanic345/sansfiat/actions/runs/50989125719) | 06:19:27 | 06:28:33 (9 m 03 s) | 06:28:39 |

The first was cut short as designed: the shard job stopped at its deadline with one of its 17 identities measured
(`CaughtMutant`, covered 542 of 542, build 92.3 s, test 146.3 s), and 16 outstanding. The collector submitted those as
singletons; all 16 ran to their end (`stopped: null`), each with one row: 11 caught and 5 missed. Shard 1 reconciled
(`campaign.py run main 1 1` exits 0, "all 17 identities recorded, waves 1-1").

Per mutant on the runner, the 17 live rows: build a median 75.5 s (up to 95.8 s), test a median 111.1 s (89.1 to 150.1 s). Three builds took 0.5 to 11 s, all in `cli/` or `web/`, where the rebuild is short.
A singleton job is about nine minutes: setup, its own unmutated run, then one mutant. The smoke runs took 9 m 17 s
(50972994671) and 16 m 33 s (50974485960, three of its four mutants timed out at 600 s).

## The matrix on what came back

37 rows: the smoke wave's 20 and shard 1's 17. `python3 mutants.py matrix main` and `python3 mutants.py matrix main --drop sansfiat::save`:

| | |
|---|---|
| Outcomes | 23 caught, 10 missed, 3 timeout, 1 unviable |
| Caught by a test outside the pins | 23 |
| Without `sansfiat::save` (the pins set aside) | 23, lost none |

The second view is the pins' view: `save` catches 9 of the 37 rows, and each of them is caught by something else too.
The "alone" column is the one a cull reads; on this sample the CLI's `inspect` alone catches one.

## Not yet

- `branch` needs `branch-target.md` and `mutants/manifest-branch.txt.gz`; build-15 adds them. `verify` isn't wired.
- A timeout row counts as caught in the floor by its named tests (the floor's rule, build-26); `matrix`
  counts only caught rows.
- The campaign reads artifacts with `gh run download` into a temporary folder; they keep 14 days, and the records
  stay in git without the logs.
