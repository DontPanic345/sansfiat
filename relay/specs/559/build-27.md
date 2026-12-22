# Build 27 — Measure the minutes and answer

On this one machine, with nothing else running, time four commits in worktrees with their own target directories: main at
`517050fc568b6cb6154479eb88afd60f7f29fb04`, **salt-only** and **repaired, old suite** from `salt.md`, and the final SHA in `floor.md`. For each, build the
dependencies first, then clean `engine`, `sansfiat` and `web`, then time `cargo test --workspace --no-run`, `cargo test
--workspace`, and `cargo nextest run --workspace` (0.9.152). Take the last two twice, alternating commits, and give both. On main and final keep
every test's time and status. Run them one after another: two at once would spoil the numbers.

Write `timing-branch.md` with the commands, machine, versions and readings. Give salt-only against main (what the repaired game
costs), final against repaired (what the tests cost), and final against main.

For CI, compare the PR's latest green `ci` run with main's at the control: the engine job, `cargo test` in it, and the Relay
job. Name both runs and whether each had its cache.

Write `answer.md`, under a page: build, run and CI minutes before and after, tests and lines added and removed, the floor's
counts, main's survivors the properties now catch, and the hours the campaign took apart from CI. A rise is an answer: say it plainly.

Your line of `checks.md`:

> The question is the checks' cost: the minutes `cargo test` and CI take, with the mutants caught held within the floor. The control is `main`.
