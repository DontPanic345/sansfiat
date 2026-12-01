# #556 the balance: the routing cases

The cases `relay/balance.test.mjs` covers, one row each. Readings are `5-hour / week` in percent,
on a week's seventh day (its line is 95%) with the 5-hour window's reset an hour on, so a stop's
`until` is an hour off unless the row says otherwise. `C` is Claude, `X` is Codex. A step's `until`
is the earliest lift the wait run sleeps to.

| # | Case | Readings | Step (piece) | Vendor chosen | Why |
|---|---|---|---|---|---|
| 1 | A spec stays on Claude while Codex has more room | C 10/40, X 5/10 | spec | claude | M6 role rule |
| 2 | A build goes to the vendor with more room | C 10/50 (room 45), X 10/20 (room 75) | build-1 | codex | most room under its line |
| 3 | A tie at whole-percent room goes to the lower week | C 10/40.4, X 10/40 (both room 55) | build-1 | codex | lower week (40 < 40.4) |
| 4 | The same tie, swapped | C 10/40, X 10/40.4 | build-1 | claude | lower week |
| 5 | A build with Codex not signed in runs on Claude | C 10/40 | build-1 | claude | only vendor read |
| 6 | A spec-review crosses from a Claude spec | C 10/40, X 10/40; spec ran claude, $0.50 | spec-review | codex | cross from judged claude |
| 7 | A review crosses from Codex-heavy builds | C 10/40, X 10/40; spec claude $0.20, build-1 and build-2 codex $2 and $1 | review | claude | cross from judged codex |
| 8 | The judged vendor is the one with the most List $, not the most steps | C 10/40, X 10/40; build-1 claude $3, build-2 and build-3 codex $1 each | review | codex | judged claude ($3 > $2), cross codex |
| 9 | `**Review:** same` keeps the review on the work's vendor | C 10/40, X 10/40; build-1 codex $2 | review | codex | `Review: same`, judged codex |
| 10 | A review waits for the other vendor at five hours | C 10/40, X 80/10; build-1 claude $2; crossSince five hours ago | review | wait for codex (until 1 h) | six-hour wait, not yet due |
| 11 | The same review runs on the judged vendor at seven hours | as 10, crossSince seven hours ago | review | claude, `sameVendor` | six hours passed; judged has room |
| 12 | A review's first wait stamps `crossSince` now | as 10, no crossSince | review | wait for codex; stamps now | first wait |
| 13 | With Codex not signed in, a review runs on Claude at once | C 10/40; build-1 claude | review | claude, `sameVendor` | cross unavailable |
| 14 | A `**Vendor:** codex` line pins a build | C 10/40, X 10/40; body `Vendor: codex` | build-2 | codex | piece pin |
| 15 | The same line does not pin the review | as 14; spec claude $0.20, build-1 codex $1 | review | claude | cross from judged codex |
| 16 | A Codex pin with Codex not signed in falls back to Claude | C 10/40; body `Vendor: codex` | build-2 | claude | Codex not available |
| 17 | `/relay vendor build-1 claude` pins a step to Claude | C 10/60, X 80/10 | build-1 (pinned claude) | claude | step pin |
| 18 | `/relay vendor build-1 codex` pins to a full vendor, so it waits | C 10/60, X 80/10 | build-1 (pinned codex) | wait for codex (until 1 h) | pin beats the balance |
| 19 | A twin and its pick run on the spec's vendor | C 10/10, X 10/60; spec ran codex $1 | spec-twin, spec-pick | codex, codex | the twin follows the spec |
| 20 | A whole step waits at 60% on Claude, against its 50% stop | C 60/10 | whole | wait for claude (until 1 h) | whole stop 50% |
| 21 | The same whole step takes Codex at 30% | C 60/10, X 30/10 | whole | codex | Codex has room |
| 22 | A build on Claude at 60% runs (75% stop) | C 60/10 | build-1 | claude | build stop 75% |
| 23 | With Codex not signed in, every step runs on Claude | C 10/40 | spec, build-1, play, whole | claude | one vendor |
| 24 | With Codex not signed in, a spec-review runs on Claude | C 10/40; spec claude | spec-review | claude, `sameVendor` | cross unavailable |
| 25 | A step whose only vendor is full waits for its lift | C 80/10 | build-1 | wait for claude (until 1 h) | rule 7 |
| 26 | Walk: an older spec waiting on Claude doesn't stop a younger build on Codex | C 80/10, X 10/10 | spec (p1), build-1 (p2) | p2 build → codex; p1 waits | walk |
| 27 | Walk: on Claude alone at 60%, an older whole waits and a younger build runs | C 60/10 | whole (p1), build-1 (p2) | p2 build → claude; p1 waits | walk, 50% vs 75% |
| 28 | Walk: a start ahead of a waiting step runs at once | C 80/10 | build-1 (p1), start (p2) | start p2 | non-session actions run |
| 29 | Walk: both vendors over, the run stops with the earliest until | C 80/10 (until 3 h), X 80/10 (until 1 h) | spec (p1), build-1 (p2) | none; wait until 1 h | `stopUntil` |
| 30 | An After line still holds a piece | — | piece with After #31 unmerged | none (held) | `holdReason` |

The run log's windows line, with Claude at 55% of the 5-hour window and 60% of the week and Codex
not signed in, reads `claude: 5-hour 55%, week 60% of the 95.0% day 7 allows; codex: not read (not signed in)`.
