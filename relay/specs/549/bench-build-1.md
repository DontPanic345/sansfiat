# #549 build-1: the bench

`sansfiat bench --size large 8 --after 50`, F (929b84a, built in `/tmp/f` with its own target dir)
and the branch (`relay/549` after build-1), alternating, twice each, on this runner. The number is
ms a turn past the pick, the mean of the 50 turns.

| run | F (ms a turn) | branch (ms a turn) |
|---|---|---|
| 1 | 74.193 | 30.258 |
| 2 | 74.332 | 30.135 |
| mean | 74.262 | 30.197 |

Ratio of the means: 30.197 / 74.262 = **0.407**, under the 0.45 bound (AC3).

F ran at 74 ms a turn here, not the 54.7 ms the spec recorded on an earlier runner; the ratio is
what the bound reads. The spec's prototype measured 0.412.

The 21 digests (`digests.sh`) equal `digests-main.txt` on this branch.

## Checks

- `grep -rn "type Jobs\b\|parts.pop()" engine/core/src`: nothing.
- `grep -rn "SALT" engine/core/src/jobs.rs engine/core/src/fields.rs`: nothing.
- `core/tests/jobs.rs` (the rows' shares make one within 1e-12; the dig row digs its days times `GOOD[SALT].dig`; dig off digs nothing): passes in 0.00 s.
- `engine/check.sh`: every step passes (fmt, clippy `-D warnings`, `cargo test` with no file over a minute, wasm and cross builds, `www/check.mjs`, `check-map.mjs`, atlas `--check`, and `www/play/all.mjs`, exit 0). Run whole once in the foreground it hit the ten-minute limit inside `all.mjs`, so `all.mjs` was run alone to completion after the earlier steps passed.
