# #549 build-1 (ford): jobs as a table, and the turn

Read `relay/specs/549/spec.md`, §1 and §2. You build exactly those. No rule moves. Your done is:

- the 21 digests of `relay/specs/549/digests.sh` (from `engine/`, after `cargo build --release`)
  byte for byte `relay/specs/549/digests-main.txt`;
- the bench under 0.45 of F;
- `engine/check.sh` passing.

`SAVE_VERSION` stays 37: build-2 bumps it.

## 1. `core/src/jobs.rs`

Move `fields::jobs` and its `Jobs` type into a new `core/src/jobs.rs` (add `pub mod jobs;` in
`lib.rs`), shaped as the spec's §1 writes it:

```rust
pub enum Job { Gather, Fields, Dig }
pub struct Row { pub job: Job, pub share: f64, pub tiles: Vec<usize>, pub work: Vec<f64> }
pub struct Jobs { pub rows: Vec<Row>, pub dug: Basket, pub from: Vec<(usize, usize, f64)> }
impl Jobs { pub fn get(&self, job: Job) -> &Row }
pub fn jobs(w: &World, people: f64, routes: &[Route], tiles: &[usize], yearly: &[f64],
            fields: f64, gathers: &[bool], dig: bool, nursing: f64) -> Jobs
```

- `Row.tiles` are indices into `tiles`, as `gk`, `fk` and `sk` are now. Gathering's `work` may
  stay per row tile (`gather[k]` is rebuilt over the whole territory today: keep that as a
  helper, or have `reap_within` read the row; your choice).
- Build each row from its job's tiles and **base** share: gathering `1.0 - f`, fields `f` (`f`
  is 0 with no field tile), dig `d` (`SOURCE.share`, 0 with no source tile). A non-dig row's
  share is `base - d * base`, and the dig row's is `d`. This is bit for bit what main computes:
  `1.0 - share - dig * (1.0 - share)` parses as `(1.0 - share) - dig * (1.0 - share)`. Don't
  write `base * (1.0 - d)`: it rounds differently and the digests catch it.
- One call to `actors::split` over the rows' shares and walks, in `Job` order, with labour
  `(people * CLAN.work - nursing).max(0.0)` as now. `split` itself doesn't change.
- `dug` and `from` are made in `jobs.rs` from the dig row: `days * GOOD[g].dig` (below), summed
  into `dug[g]` in tile order as now.
- The module doc says what a job is and that a new job is a `Job` variant, a row and what it
  makes. Name H's PR #418 nowhere in code: the commit carries the history.

### The `SALT` branch into data

`fields.rs:128` picks `SOURCE.salt_a_day` or `SOURCE.a_day` by `g == SALT`. Add a column to
`Good` in `core/src/data/goods.rs`:

```rust
/// Units of it a day of work at its source gives (`jobs::jobs`): 0 for a good with no source.
pub dig: f64,
```

The values are salt 0.75 and obsidian 0.25, the foods 0 (the `food()` const fn). Remove
`SOURCE.a_day` and `SOURCE.salt_a_day`, and move their notes beside `GOOD` (the paragraph above
`SOURCE` says why a pan gives three times a hill: keep its sense where the numbers now live).
`grep -rn "a_day" engine` lists every reader. `fields::yield_a_day` is a different thing and
stays.

### Callers

- `clans::reap_within` (`clans.rs:278`) reads `jobs.get(Job::Gather)`, `get(Job::Fields)`,
  `dug` and `from`.
- `fields::home_toward` (`fields.rs:157`) reads `get(Job::Fields)`.
- `sources.rs`'s doc names `jobs::jobs`. So do `clans.rs:226`'s doc and any other doc naming
  `fields::jobs` (`grep -rn "fields::jobs" engine`).

`fields.rs` keeps `open`, `room`, `ground`, `yield_a_day`, `sow`, `farmer`, `home_toward`,
`notch` and the rest.

### A test

In `jobs.rs` (a `#[cfg(test)]` module), or in `core/tests/` beside the fields tests if a world is
easier to stage there: a territory with a gathered tile, a field tile that yields and a source
tile. Read each row by name, check the three shares sum to 1 (within 1e-12), and check the dig
row's `dug` equals its days times `GOOD[g].dig`. Keep it a second or less.

## 2. The turn

`relay/specs/549/turn.diff` is the spec's prototype on main of all of this. Apply its sense on
top of your jobs table; don't paste it blind.

- **The guard** in `clans::worth` (`clans.rs:342`): value the sources only when a tile of
  `territory` has a source (`w.tiles[t].source.is_some()`). Read `could` from
  `jobs::jobs(w, people, routes, territory, &yearly, 0.0, &gathers, dig, nursing).dug`, with
  `dig` and `nursing` as `reap_within` reads them. This replaces a whole `reap_within` at budget
  0, and the floats are the same: `dug` is made before any budget.
- **The sowers index.** `fields::room(w, id, t)` walks every clan in `w.sowers` for every
  field tile of every trial reap. Give `World` a `#[serde(skip)]` index from a tile to the ids of
  the clans that sowed it last turn, ascending: a `Vec<Vec<u32>>` by tile, or a map read only by
  `get`, never iterated across tiles. Build it in a `fields.rs` function that `clans::harvest`
  calls where it sets `w.sowers` now (`clans.rs:484`). `room` reads the clans for `t` from it,
  with its other filters unchanged, so it sums the same clans in the same order. Remove
  `w.sowers` if nothing else reads it (`grep -rn sowers engine`), and fix its doc in
  `world.rs`. `clans.rs` is 740 lines: it must not grow, so the index's code lives in
  `fields.rs`.

## 3. The map

`engine/AGENTS.md`'s `core/` row names `jobs.rs` in a few words (a clan's days as a table of
named jobs). Keep the file under 8,192 bytes: it is at 8,179, so trim a word elsewhere in that
row if you must. build-3 moves the atlas detail out.

## Proof

1. `cargo build --release`, then `relay/specs/549/digests.sh > /tmp/d.txt` from `engine/`, and
   `diff relay/specs/549/digests-main.txt /tmp/d.txt` (paths from the repo root), empty. It takes
   about two minutes. A moved digest means a float reordered or a row's tiles changed: find it.
   Don't explain it away.
2. The bench. Build F into its own target dir:
   `git worktree add /tmp/f 929b84a && (cd /tmp/f/engine && CARGO_TARGET_DIR=/tmp/tf cargo build --release -p sansfiat)`.
   Then run `sansfiat bench --size large 8 --after 50` for F and the branch, alternating, twice
   each. Write the runs and the ratio of the means into `relay/specs/549/bench-build-1.md`.
   The spec measured 0.412 with the prototype, and F at about 54.7 ms on this runner.
3. `engine/check.sh`, once, at the end.

The lines of `checks.md` you own, word for word:

- **D1:** Jobs are a table of named jobs (gather, fields, dig), each a share, its tiles and its product. A new job is a row, not a wider tuple. H's `jobs.rs` (PR #418) is the start. The `SALT` branch goes into the table's data.
- **D3:** The `move` guard from `guard.diff`, then a cheaper valuation in `clans::worth` if the turn is still over 0.45.
- **AC3:** Large 8 runs at no more than 0.45 of the turn before #156. Main is at 0.53, and the guard alone gives 0.47 (`relay/retro/m5/architecture/guard.diff`, `guard.txt`).
- **AC4, its first half:** A new job is a row in the jobs table, not a wider tuple.

Their checks: `grep -rn "type Jobs\b\|parts.pop()" engine/core/src` finds nothing, and
`grep -rn "SALT" engine/core/src/jobs.rs engine/core/src/fields.rs` finds nothing. The test
passes, the digests are main's, and the bench is at most 0.45.

build-2 relies on nothing from you but green digests. build-3 relies on `bench-build-1.md`.
