# #558 build-1: the dependency check (ford)

Read `relay/specs/558/spec.md` first: it holds the four rules, how each is read, and the
breach candidates already looked at on main.

## Deliver

1. `docs/architecture.md`: a new `## 4. What may depend on what`, rules 4.1–4.4 numbered, one or
   two sentences each, in the spec's words. Leave sections 1–3 alone.
2. `engine/check-deps.sh` (executable, bash, `set -euo pipefail`): one check per rule. Every
   hit prints `rule 4.N (<short rule>): file:line: text` to stderr; the script exits 1 if any
   rule fired, after reporting all of them. Skip Rust test code: `#[cfg(test)] mod` blocks
   (an awk that stops reading a file at `#[cfg(test)]` is enough, since test modules sit at
   the end of files; check that holds for the files you scan) and `core/tests/`, `stage*.rs`.
3. `engine/check.sh`: run `./check-deps.sh` first, after the AGENTS.md size check.
4. One line for it in `engine/AGENTS.md` (mind its 8 KB budget).
5. Run it on main. Every hit goes in `relay/specs/558/breaches.md`: fix it at its root, or,
   when only a module move would fix it, narrow the rule in the doc with its reason. Never
   exclude a file silently.
6. Plant each breach below, run `engine/check-deps.sh`, and once `engine/check.sh` (it must
   stop at the deps check), record the line, exit code and message in
   `relay/specs/558/plants.md`, then revert. Plants: 4.1 `use crate::world::World;` in
   `core/src/data/game.rs`; 4.2 `pub fn f(w: &mut World) {}` in `core/src/judge_goods.rs`;
   4.3 `sim.view();` in `www/map/view.js`; 4.4 `w.clans.clear();` in non-test code in
   `cli/src/run.rs`.
7. Run `engine/check.sh` whole once at the end.

## Lines you own (from `checks.md`)

- Goal: A change that breaks the code's dependency rules fails the checks, and the failure names the rule it breaks: `data/` depends on nothing; `judge*.rs` and `inspect.rs` read the world and never change it; the page draws from the view model; the CLI and the page are front ends over `core`.
- AC1: `engine/check.sh` passes on main.
- AC2: A planted breach of each rule fails `engine/check.sh`, and the message names the rule.
- AC3: The rules are numbered in `docs/architecture.md`.
- D1: The rules are written in `docs/architecture.md`, numbered, and the check names the rule a breach breaks.
- D2: A breach on `main` today is fixed at its root in this piece, or named as a rule to change.

## Done

`check.sh` exits 0; the four plants each fail with their `rule 4.N`; `plants.md` and
`breaches.md` written. Watch false hits: `inspect.rs:105` passes `&mut` iterators and only reads.
No module moves.
