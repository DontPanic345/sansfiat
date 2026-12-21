# #558 build-1: the dependency rules and their check

Read `relay/specs/558/spec.md` first: it gives the four rules exactly, the breach on main, and
why. This brief says what to make.

## Make

1. **`docs/architecture.md`**: a new section `## 4. What may depend on what` after `## 3. Rules
   that hold`, rules numbered `4.1`–`4.4` as the spec words them: each a bold one-line rule,
   then one or two sentences on what it forbids, as the check checks it. Say that
   `engine/rules.sh` checks them and `engine/check.sh` runs it first.
2. **`engine/rules.sh`** (new, executable, bash, `set -euo pipefail`, `cd "$(dirname "$0")"`):
   checks each rule and prints every breach as
   `rule 4.N (<the rule's words>): <path>:<line>: <the line>` to stderr, then exits 1 if any.
   No allow-list of files or lines. Only `grep`/`awk`/`sed`; it runs in well under a second.
   - 4.1 over `core/src/data/*.rs`.
   - 4.2 over `core/src/judge*.rs` and `core/src/inspect.rs`. Watch the false hit:
     `inspect.rs:105`–`107` pass `&mut w.clans.values()…` iterators to a helper and only read;
     the pattern looks for `&mut World`, the world itself lent mutably, and the mutator calls,
     not `&mut` on an iterator.
   - 4.3 over `www/**/*.js` except `www/main.js` and `www/pkg/` for `pkg/`; over
     `www/map/**/*.js` for a code line naming the identifier `sim` (skip lines that are
     comments: `//`, `/*`, ` *`).
   - 4.4 over the three `Cargo.toml`s for the crate names, and over `cli/src/*.rs` and
     `web/src/*.rs`, each file only up to its first `#[cfg(test)]`, for world writes.
3. **`engine/check.sh`**: run `./rules.sh` first, before `cargo fmt`, with a comment that the
   rules are `docs/architecture.md` §4.
4. **The breach**: add `pub fn roll(&mut self, draws: u32)` to `World` in
   `core/src/world.rs`: it calls `rng::rand(&mut self.rng)` `draws` times; its doc says it is
   the sweep's null perturbation, taken after the pick, and that a save does not replay it.
   Replace the loops in `cli/src/sweep_judge.rs` (`played`) and `cli/src/sweep_led.rs`
   (`led_run`) with `w.roll(draws)`. Digest-safe: no pin or `SAVE_VERSION` moves.
5. **`relay/specs/558/plant.sh`** and its output **`plant.md`**: for each rule, from a clean
   tree, plant the breach (the ones under AC2 below, at least), run `engine/check.sh`, record
   the exit code and the `rule 4.N` line, then `git checkout` the file. A breach fails at
   `rules.sh`, so each run takes seconds. Also add one false-positive guard: show `rules.sh`
   passes on main's tree (that's AC1's start).

Leave `engine/AGENTS.md` alone: it is at 8179 of its 8192 bytes.

If a rule's grep turns up a breach the spec missed, fix it at its root the way the spec fixed
the sweep's, and record it as a decision; if it can't be fixed within a few lines, stop and
say so in `result.json` rather than add an exemption.

## The lines you own (from `checks.md`, word for word)

- **Goal:** A change that breaks the code's dependency rules fails the checks, and the failure names the rule it breaks: `data/` depends on nothing; `judge*.rs` and `inspect.rs` read the world and never change it; the page draws from the view model; the CLI and the page are front ends over `core`.
- **AC1:** `engine/check.sh` passes on main.
- **AC2:** A planted breach of each rule fails `engine/check.sh`, and the message names the rule.
  Plantings, at least: 4.1 `use crate::world::World;` added to `core/src/data/goods.rs`; 4.2 a
  `fn f(w: &mut World)` added to `core/src/judge_goods.rs`; 4.3 `const x = sim.view();` added
  to a file in `www/map/layers/`; 4.4 `w.turn = 0;` added to a non-test function in
  `cli/src/` (and the old `rng::rand(&mut w.rng)` put back in `sweep_judge.rs`).
- **AC3:** The rules are numbered in `docs/architecture.md`.
- **D1:** The rules are written in `docs/architecture.md`, numbered, and the check names the rule a breach breaks.
- **D2:** A breach on `main` today is fixed at its root in this piece, or named as a rule to change.

## Done

`rules.sh` passes on your branch; `plant.md` shows all plantings fail `check.sh` naming their
rule; `engine/check.sh` passes whole once on your final commit.
