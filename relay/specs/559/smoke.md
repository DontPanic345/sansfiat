# The first wave through the worker

Run [50972994671](https://github.com/DontPanic345/sansfiat/actions/runs/50972994671), 2026-12-22: 16 single mutants on the
control, main at 517050f, `suite` main, tools at the commit in its request. The records are `mutants/smoke-517050f.jsonl`, on the
full suite (535 run, 7 skipped, in every job), so build-2 imports them.

| Asked | Seen |
|---|---|
| Does Relay's push start a run? | Yes, within seconds |
| Do 16 jobs run at once? | Yes: all started within ten seconds |
| Does the inventory match on a hosted runner? | Yes, 8,275 with the same hash |
| Cold start | About a minute of setup, then three to four of build and baseline |
| A mutant | 62-97 s to rebuild and up to 189 s to test. The runners come in two speeds: about 180 s a mutant on one, 240 s on the other |
| A shard of 17 | 55 minutes on the fast runner, 75 on the slow. A wave takes as long as its slowest, so plan on 75 |
| The pilot's 15 mutants | The same outcome and the same killers, every one. One gained a killer, a test main has added since |

After that run the tools changed in three ways that no hosted job has run yet: a hung test is stopped at 120 s and fails alone
(`nextest.toml`), a whole run stops at 600 s in place of 900, and cargo-mutants' output goes to `MUTANTS_OUT`, since the tests'
own temporary files had landed in the results through `TMPDIR`.
