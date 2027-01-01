# #549 build-3 (ford): carry by the actor, the map's atlas detail, and the evidence

Read `relay/specs/549/spec.md`, §4 and §5. build-1 made the jobs table and the turn, and build-2
the one store. Read their summaries, `bench-build-1.md` and `store.md`. No rule moves. Your done
is:

- the 21 digests of `relay/specs/549/digests.sh` byte for byte `digests-main.txt`;
- the readings below, in their files;
- `engine/check.sh` passing.

## 1. `Actor::carry` reads the actor

`actors.rs:61`, `pub fn carry(by: Carrier) -> Carry`, is an associated function reading `CARRY`
by kind. Make it a method, `pub fn carry(&self, by: Carrier) -> Carry`. Its doc says it is what
one person of this actor carries, by kind today, and that a pack animal the actor holds will
change it. Add `impl Carrier { pub fn base(self) -> Carry }`, returning `CARRY` by kind, for
what no actor carries yet. `Actor::carry` returns `by.base()` today.

The callers (`grep -rn "Actor::carry\|carriers(" engine --include=*.rs`):

- With an actor at hand, call it on that actor:
  - `markets.rs:113-114`, a clan's festival walkers. `markets::load(m, basket, people, walk)`
    has no clan at hand, and the tests call it with a bare basket (`core/tests/markets.rs`). Give
    it the walker's load: `load(m, basket, people, walk, unit: f64)`, which `load_to` passes as
    `clan.carry(Carrier::Clan).load`. `actors::carriers(brought, by)` becomes
    `carriers(brought, unit: f64)`, a walker's load, and `load` passes `unit`. The tests in
    `core/tests/markets.rs` and `actors.rs` pass `Carrier::Clan.base().load`;
  - `exchange.rs:138` and `186`, the unit that pays. If `186` has no unit at hand, read it as
    the next bullet does;
  - `units/line.rs:148`, the unit's line;
  - `units/forage.rs:55`;
  - `units/mod.rs:403`, `cap_of`'s scout arm (`u`).
- With no actor yet, use `Carrier::…base()`:
  - `units/mod.rs:395`, `pack_cap(people)`, a raise's pack before the unit exists. Its callers
    stay;
  - `units/line.rs:227`, the ring drawn for any army;
  - `cli/src/story.rs:117`.

Every product keeps its order of operations (`people * UNIT.labour * load / cost` stays
exactly that), so the floats are main's. Fix each doc that says `Actor::carry` where it now
means `Carrier::base`. Add a short test in `core/tests/` (beside the carry tests: `grep -rln
"Carrier" engine/core/tests`) that a clan's actor, a warrior's and a scout's carry what `CARRY`
says for their kind.

## 2. The atlas detail beside the atlas

`engine/CLAUDE.md` is `@AGENTS.md`, so the map is `engine/AGENTS.md` (about 8,179 bytes; the
harness reads 8,192). Its `www/` row (line 41) lists, after "`assets/` is the atlas:", each file's
detail: `cut.mjs`' region kinds, ops and keys, and the wood and actor-study cells with their sizes
and anchors.

- Create `engine/www/assets/README.md`, headed "The atlas". Give it that detail **word for
  word**, as a short list a file and a cell kind: `placeholders.js`, `sources.js`, `cut.mjs` with
  its ops and keys, `png.mjs`, `draw-atlas.mjs`, then the wood cells and the actor study's cells
  with their sizes and anchors, and the `.mask` rule.
- The `www/` row keeps one clause for the atlas: "`assets/` is the atlas (`assets/README.md`:
  its files, and each cell's size and anchor)".
- Check: `wc -c engine/AGENTS.md` is at least 600 bytes under 8,179, and `grep -n "anchor"
  engine/AGENTS.md` finds nothing. `node engine/www/assets/draw-atlas.mjs --check` passes.

## 3. `docs/architecture.md`

Bring the rows this piece changes up to the code, a line each, in the file's own words:

- Labour across jobs: a table of named jobs in `jobs.rs`, the source rate a `GOOD` column.
- Actors: a settlement holds an `Actor`, and one lookup goes from a tile to its store. `carry`
  reads the actor.
- Scale: the ratio of §4's bench.

Don't add a section.

## 4. The evidence

The review reads these files and gives their numbers in the PR. Run each once.

1. **The digests**: `relay/specs/549/digests.sh > relay/specs/549/digests-branch.txt` (from
   `engine/`, release build), then `diff` against `digests-main.txt`. Empty.
2. **The bench**: F (`929b84a`, before #156) built in its own worktree and target dir (as
   `bench-build-1.md` says), and the branch. Run `sansfiat bench --size large 8 --after 50`
   five times each, alternating F and branch, in one session. Write each run, each median and
   the ratio of the medians into `relay/specs/549/bench-branch.md`, beside the spec's main
   reading (`bench.md`: main 0.556 of F on the spec's runner). Target: at most 0.45.
3. **The page game**: `cd engine && ./build-web.sh && node www/play/game.mjs --seed 61288 --out
   ../relay/specs/549/game`. Main's run ends `page: turn 261 digest 70935a9bbbdc045f` and the CLI
   `261 70935a9bbbdc045f` (`bench.md`). Copy the script's output into
   `relay/specs/549/page-game.txt`. Keep the save it writes and drop the screenshots, if any.
4. **The turn on the page**: `relay/specs/549/page-turn.sh` (after `./build-web.sh`) on the
   branch, then on main: `git worktree add /tmp/m a0ce1fd && (cd /tmp/m/engine && ./build-web.sh)` (main as the digests were taken)
   and `relay/specs/549/page-turn.sh /tmp/m/engine`. Each times three runs of 20 turns on large 8
   watched on the page (about 2 minutes, most of it the pre-game). Write both into
   `relay/specs/549/page-turn.txt` with each mean. The spec-review measured main 3.98 s and main
   with `turn.diff` 3.78 s (`bench.md`): the page's turn is mostly drawing, so expect about 5%,
   and "met" is the branch no slower than main beyond the runs' spread.
5. **The page scripts** for each seam: `node www/play/fields.mjs`, `node www/play/settle.mjs`,
   `node www/play/army.mjs`. Each must pass. Put their last lines in `page-game.txt` under a
   heading each.

If a digest moves, or the page game ends elsewhere, that is a fault in a build. Find it, fix it
at its cause, and say which build it came from.

The lines of `checks.md` you own, word for word:

- **D4:** `Actor::carry` reads the actor, so a pack animal can change what one actor carries.
- **D5:** `engine/CLAUDE.md` keeps the map. The atlas cell sizes go beside the atlas.
- **AC2:** A game played on the page on small 61288 reaches the same digest as main at the same turn.
- **AC3** (its five-run reading): Large 8 runs at no more than 0.45 of the turn before #156. Main is at 0.53, and the guard alone gives 0.47 (`relay/retro/m5/architecture/guard.diff`, `guard.txt`).
- **Goal:** The player meets the same game, and a turn on a large map comes faster. Underneath, the engine gets the seams M6's goods stand on, with no rule changed: a clan's days are a table of named jobs that `actors::split` divides; a settlement's store is an `Actor`, read by one lookup from a tile to its store; `move` skips the source reap when a territory has no source; `Actor::carry` reads the actor. The atlas detail moves out of `engine/CLAUDE.md`. The control is main.

Their checks are in `relay/specs/549/checks.md`.
