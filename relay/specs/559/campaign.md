# Running the full matrix

Every mutant outside `core/src/data/` meets every test, on main and on the culled branch, with fail-fast off. One run gives
the whole table of files against mutants, for one rebuild a mutant.

| | |
|---|---|
| Control | main at `517050fc568b6cb6154479eb88afd60f7f29fb04` |
| Branch target | the commit in `branch-target.md` |
| Inventory | 8,275 mutants, `mutants/manifest-main.txt.gz` (order matters; SHA-256 5f3d99d3…) |
| Shards | 512, round-robin: shard i holds positions i, i+512, … from zero. The first 83 hold 17, the rest 16 |
| Waves | 32 a pass, 16 consecutive shards each |
| Tools | Rust 1.100.1, cargo-mutants 27.1.0, nextest 0.9.152 |

## The worker

`measure/559` holds only the workflow (`worker.yml`, installed by the owner) and `request.json`. A push that changes
`request.json` starts one run, which runs one hosted job a shard, at most 16. Each job calls `worker.sh` from the
request's `tools` commit on the request's `source` commit and uploads its results. Relay's own token starts it. A request:

```json
{"ticket": "unique", "suite": "main", "tools": "<40 hex>", "source": "<40 hex>", "of": 512, "shards": [0, 1]}
```

`suite` is `main`, `branch` or `verify`. To run single mutants, `of` is the manifest's length and `shards` their
positions. The account runs 20 jobs at once, so keep one wave in flight: 16 for the campaign leaves four for Relay, CI
and the site.

## What a row is worth

- A row counts when its source, tools, manifest and full test inventory match the baseline of its own job.
- **Caught**: at least one test failed. `nextest.toml` stops a hung test at 120 s and fails it alone, by name.
- **Survivor** (`MissedMutant`): the whole suite passed.
- **Timeout**: the whole run passed 600 s and stopped part way. A test it names ran past its own 120 s, so the row counts as
  caught in the floor. The tests it never reached are unknown, so leave the row out of what a file alone catches.
- **Doesn't build**: no evidence either way.
- A `verify` run may name fewer tests. It can prove a catch, and nothing about survivors or what a file alone catches.
- The floor counts every catch, the digest pins' too. What a file alone catches is read with `sansfiat::save` set aside.
- When several files go, work out what is lost for all of them together.
