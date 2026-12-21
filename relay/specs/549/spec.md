# #549 Clay for herds, beer and trade

**Goal.** The player meets the same game, and a turn on a large map comes faster. Underneath,
the engine gets the seams M6's goods stand on, with no rule changed. The control is main.

The proof is three numbers against main, each settled here as far as running can settle it
(`bench.md`):

- **Digests.** `digests.sh` prints 21 digests: the seven retro maps at turn 400, each watched
  (every civ on the AI), led by the scripted game (`--lead`) and as the state digest
  (`--state`). Main's are `digests-main.txt` (at `a0ce1fd`). Every build leaves all 21 the same.
  A digest that moves is a fault in the build, never a finding. Small 2, small 6 and large 8
  hold settlements at turn 400, so the digests read a settlement's store.
- **The page game.** `node www/play/game.mjs --seed 61288` plays small 61288 on the page (lead
  the first civ, 30 turns, a reload, a save). On main it ends `page: turn 261 digest
  70935a9bbbdc045f`. The branch ends on the same line.
- **The turn.** `sansfiat bench --size large 8 --after 50` against F (`929b84a`, before #156),
  in one session. On this runner main is 0.556 of F, the guard alone 0.490, and the guard with
  the sowers index 0.412 (`bench.md`). Target: at most 0.45.

`sweep --judge` is not the proof: no rule moves, so equal digests already say every score is
main's.

## What the piece delivers

### 1. Jobs as a table (build-1)

`fields::jobs` returns a five-tuple, `Jobs = (gather, field, fk, dug, from)`, and splits three
jobs by hand: `shares = [1 − f − d(1 − f), f − d·f, d]` over `[gy, fy, sy]`, then pops them back
off in reverse. A new job widens the tuple and every `pop`. It becomes `core/src/jobs.rs`, H's
module (PR #418, `relay/342`) rebuilt on main, not rebased:

```rust
/// A job a clan's days go to. Each is a row of `Jobs`.
pub enum Job { Gather, Fields, Dig }

/// One job: its share of the days after the routes, its tiles (indices into the territory),
/// what its days come to on each tile (`actors::split`).
pub struct Row { pub job: Job, pub share: f64, pub tiles: Vec<usize>, pub work: Vec<f64> }

/// A clan's days over its territory, a row a job, in `Job` order.
pub struct Jobs { pub rows: Vec<Row>, pub dug: Basket, pub from: Vec<(usize, usize, f64)> }
impl Jobs { pub fn get(&self, job: Job) -> &Row }
pub fn jobs(w, people, routes, tiles, yearly, fields, gathers, dig, nursing) -> Jobs
```

- Each row is built from the job's tiles and its base share. Gathering's base is `1 − f`, the
  field job's `f` (0 with no field tile), and the source job's `d` (`SOURCE.share`, 0 with no
  source tile). The source job takes its days from the others by their shares: a row's share is
  `base − d × base`. This is bit for bit the expression main writes
  (`1.0 - share - dig * (1.0 - share)` parses as `(1.0 - share) - dig * (1.0 - share)`).
- `actors::split` divides the rows' shares over the rows' walks, as it does now. It already
  takes slices, so it doesn't change. A row with no tiles gets nothing, as now.
- What a job makes stays where it is made: gathering's takes in `clans::reap_within`, the field
  job's grain in `fields::sow`. The source job's goods are made in `jobs.rs`, from data:
  **the `SALT` branch goes into the goods table**, as a column `dig` on `Good` (units a day of
  work at its source gives: salt 0.75, obsidian 0.25, the foods 0). `SOURCE.a_day` and
  `SOURCE.salt_a_day` go, their notes moved beside the column.
- The callers read rows by name: `clans::reap_within` (gathering, fields, dug) and
  `fields::home_toward` (fields). `sources.rs`'s doc names `jobs::jobs`.
- A new job (the herd) is a `Job` variant, a row built from its tiles and share, and what it
  makes. No caller destructures a tuple.

### 2. The turn (build-1)

Both changes are in the code `clans::worth` runs for every candidate territory in `best_add`
and `best_drop`. Prototyped together on main in `turn.diff`: 21 digests the same, 0.412.

- **The guard** (`relay/retro/m5/architecture/guard.diff`): `worth`'s second reap, which values
  what the territory's sources would give, runs only when a tile of the territory has a source.
  Without one, `dug` is 0. With the jobs table, `could` reads the source job's `dug` from
  `jobs::jobs` alone (fields 0), not from a whole `reap_within` at budget 0.
- **The sowers index.** `fields::room(w, id, t)` walks every clan in `w.sowers` to find those
  that sowed `t`, for every field tile of every trial reap. An index from a tile to the clans
  that sowed it last turn (ids ascending, built where `w.sowers` is built at the end of
  `clans::harvest`, `#[serde(skip)]` as `sowers` is) lets `room` read only those. The sum runs
  over the same clans in the same order, so the floats are main's. The index replaces `sowers`
  if nothing else reads it. It is built in a `fields.rs` function that `harvest` calls, so
  `clans.rs` (740 lines) doesn't grow.

### 3. One store (build-2)

A store is the civ's (`Civ.actor`) or a settlement's (`Settlement.store`, `.lots`), chosen by
`capital == tile` in `settle::store`, `store_mut`, `store_market`, `store_name` and
`exchange::store_lots`, at 35 call sites in 10 files (`grep` in build-2's brief), and in two
`match settlement` branches in `civs::levy`, besides the two upkeep loops (`civs::upkeep`,
`settle::upkeep`).

- `Settlement` holds `actor: Actor` with no people, its home its tile, its territory its tile,
  and its market as the actor's `market`. It has `Deref`/`DerefMut` to `Actor`, as `Civ` does, so
  `s.store` and `s.lots` read as before (the tests in `core/tests/stores.rs`, `settle.rs` and
  `lots.rs` build unchanged).
- **The JSON doesn't change.** A settlement is written through a flat form with the keys it
  writes now, in the same order, as `CivFlat` does for the civ. So the world's JSON, and every
  digest, is main's.
- The civ's actor gets `market: Some(civ.market)` where it is made (founding and `From<CivFlat>`).
  `CivFlat` doesn't write the actor's market, so nothing moves.
- **One lookup.** `settle::store(w, civ, tile) -> Option<&Actor>` and `store_mut` are the
  only code that tells a capital from a settlement for a store. `store_market` becomes
  `.market` on the actor, and `store_lots` `.lots`. The cap (`CIV.store_cap` or
  `SETTLE.store_cap`) and the name ("its capital", "its settlement at (q, r)") are read through
  the same lookup: one function returns what the store is. Build-2 chooses the shape, for
  example a `Seat { actor, cap, settlement: Option<u32> }`.
- **The levy** finds its store once, by the market's tile, and pays into the one `&mut Actor`:
  no `match settlement` over stores. Its notes, events and `settle_levied`/`levied` tallies keep
  their order and text.
- **The upkeep**: every store spoils and is capped by one function over an `&mut Actor` and its
  cap, called for the settlements and then the civs, in today's order (settlements first, then
  each civ with its note).
- `markets.rs`' capital row reads its store through the lookup. The clearing's rows are J's,
  out of scope.
- **`SAVE_VERSION` 37 → 38**, once, with its pins: `cli/tests/save.rs`'s `VERSION`,
  `core/tests/save.rs`'s `{"version":37` and its two refusal strings, and `www/check.mjs:489`.
  `www/save.js` reads the version from the rules and needs nothing. The pinned digests don't
  move.

### 4. Carry by the actor (build-3)

`Actor::carry(by: Carrier)` is an associated function. It becomes a method,
`fn carry(&self, by: Carrier) -> Carry`, which reads `CARRY` by kind today and is where a pack
animal will change what one actor carries. Every caller with an actor at hand calls it on that
actor: the clan's festival walkers (`markets::load_to` passes `clan.carry(Carrier::Clan).load` to `load`, which passes it to `actors::carriers`),
a unit's line and pack (`exchange.rs`, `line.rs`'s flow, `forage.rs`, `units::cap_of`). A caller
that sizes what no actor carries yet uses the kind's base, `Carrier::base(self) -> Carry`
(`CARRY` by kind), which `Actor::carry` returns today. These are a raise's pack before the unit
exists (`units::pack_cap(people)`), the ring drawn for any army (`line.rs`' ring), and
`cli/src/story.rs`. Every product keeps its order of operations.

### 5. The map's atlas detail (build-3)

`engine/CLAUDE.md` is one line, `@AGENTS.md`, so the map is `engine/AGENTS.md` (8,179 bytes of
the 8,192 the harness reads). Its `www/` row lists each atlas cell's size and anchor (the wood
cells, the actor study's cells) and `cut.mjs`' ops and keys. That detail moves to
`engine/www/assets/README.md`, beside the atlas. The row keeps one line pointing there.
`engine/AGENTS.md`'s `core/` row names `jobs.rs` (build-1).

## Shape: Henry Ford

As the issue says. Every seam is settled in `relay/retro/m5/architecture.md` §4, and in this
spec to the function. The turn's two changes are prototyped and measured (`turn.diff`,
`bench.md`). Each build's done is exact: the 21 digests, the tests, and its own grep. There are
three fords, by area and in order:

- **build-1, labour:** `jobs.rs`, the `dig` column, the guard, the sowers index, the bench.
- **build-2, the store:** `Settlement`'s actor, the lookup, the levy and the upkeep, the save
  bump.
- **build-3, carry, the map and the evidence:** `Actor::carry` on the actor, the atlas detail,
  `docs/architecture.md`'s rows, and the readings the review gives: the bench five times each,
  the page game, and the page scripts for fields, settlements and armies.

Each build runs `relay/specs/549/digests.sh` from `engine/` after `cargo build --release` and
diffs it against `digests-main.txt` (about a minute on four cores, two maps at a time).

## Settled here, by running

- Main's 21 digests (`digests-main.txt`), the page game on main, main and F on the bench
  (`bench.md`).
- The guard alone doesn't reach 0.45 on this runner (0.490). The guard plus the sowers index
  does (0.412), with all 21 digests the same (`turn.diff`).
- Settlements stand at turn 400 on small 2, small 6 and large 8, so the digests cover the store.

## Settled by the spec-review, by running

- **The turn on the page.** `page-turn.sh` times 20-turn runs on large 8 watched on the page:
  main 3.98 s, main with `turn.diff` 3.78 s (`bench.md`). A page turn is mostly drawing, so the
  engine's 26% shows as about 5%. The page shows the turn no slower; the bench carries
  "faster". build-3 takes the branch's reading beside main's in a worktree.
- **A settlement on the page, on a retro map.** Small 6 watched on the page to turn 400 holds
  settlement 466, whose panel reads `Store 26.8 of 30`, `Levy 2.98 this turn`, and whose
  `inspect` state equals the CLI's. build-2 checks the branch against it, and against the
  CLI's `inspect '#466'` and `'#481'` hashes, before the 21 digests: a seconds-long check of the
  flat form.
- **Three more branches.** `muster.rs:90`, `web/src/lib.rs:233` and `cli/src/view_goods.rs:67`
  choose capital or settlement beside the lookup. build-2 takes them, and AC4's grep covers
  `core`, `web` and `cli`, not `settle.rs` alone.

## Left unsettled

Nothing that matters to the goal. The shape of the store lookup's return (§3) is build-2's
choice within what §3 fixes. The index's container is build-1's, as long as it is read by tile
and never iterated across tiles.

## No play step

`Play:` is none. Nothing a player meets changes, and the page game's digest is the proof that
it doesn't.

## Decisions

1. **Design says `SAVE_VERSION` bumps once.** It does, 37 → 38. Main's comment says a bump goes
   with any change that moves a digest. Here none moves, because a settlement writes the JSON it
   writes now (flat, as the civ does). So the bump only refuses old saves, and the pinned digests
   stay. The other way, nesting the actor in the JSON, would move every digest on a map with a
   settlement, and AC1 could then be checked only by reading.
2. **Design says `engine/CLAUDE.md`.** That file is `@AGENTS.md`. The map, and the atlas
   detail, are in `engine/AGENTS.md`, and the detail moves to `engine/www/assets/README.md`.
3. **The "cheaper valuation" is the sowers index in `fields::room`.** `room` is the code
   `clans::worth`'s reap runs. Measured on this runner, main is 0.556 and the guard alone 0.490,
   over the 0.45 bound. The index takes it to 0.412. Valuing sources from the jobs alone saves
   nothing measurable once the guard is in, and stays only as the natural reading of the table.
4. **The source rate is a `dig` column on `Good`** (units a day of work at its source), not a
   per-good array in `SOURCE`. A good's own row says what a day at its source gives.
5. **`Actor::carry` is a method, and `Carrier::base` sizes what no actor carries yet**: a pack
   before the raise, the ring, the CLI's story.
6. **The civ's actor carries its market.** The settlement's carries its own, so the lookup
   returns the market with the store. Neither is written to the JSON.
7. **None of the milestone's open ideas is taken.** They are the AI's and the page's (raising
   on an empty store, far clans won starving, armies starving on the march, a mutants
   workflow), and none sits in a seam this piece moves.
