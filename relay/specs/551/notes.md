# #551 notes

## spec → builders
- `led.rs` also needs build-1's `Config.pack`; build-2 isn't needed for it.
- `probe.diff` applies to `a116fd3`. Its off row equals main in every column of `probe.md`, checked by building the harness on main without it.
- `packs.rs` compiles only once build-1 and build-2 are in: it reads `Config.pack`, `beasts`, `stretch` and `Fighter::Horsemen`.
- The sketch counts a rival's `outweighs` on an empty capital as true whatever the army's size. That is main's rule, and why a lone rider takes one.
- "Catching a wild herd costs days" stays with the owner: the catch is the herd's rule, not carrying's.

## build-1 → later steps
- `Unit::eats()` is the hook for a horseman's food; `stretch()` and `cap_of` already read it. `units::ring_of(w, unit)` is the army's ring.
- A clan's off switch is in `markets::walker_load` (`Clan::carry` has no `Config`). An army's is `pack::load` and the order.
- `load` needs the line to a **store** (`units::store_line`) to carry a turn's food; a stall gives no animals. Keeping reads the animals before the turn's wear.
- Stage facts `armyBeasts` and `armyInRing` take `civ`, as the other army facts do. `StoreSpec.animals` puts animals in a capital's store.
- The text view gives every refused raise on one line, and lists a disband by kind only where an army has two kinds: the view at the pick has a 90-line bound (`cli/tests/play.rs`) and sits at 89. build-2's horsemen lines must fit it.
- With pack animals on, AI armies reach further: the scripted lead on small seed 2 loses its capital near +27, so `core/tests/script.rs`'s order-coverage test uses seed 8 (seed 4 stopped giving a Zone after build-4: see build-5). build-4's led-civ bound is the rule for this.
- `www/play/win.mjs` plays the same opening against Gold's clan 60 (home 111, the army on its way wins clan 19): Gold's army now stands on clan 29's home. A later AI change may move it again.

## build-2 → later steps
- build-3: the page's Raise… lists are hard-coded to warriors and archers (`panels.js`, `panels-land.js`; `check.mjs` pins the
  labels), and the army panel has no Horsemen row (`u.stack[2]`). Disband by kind already reads `rules.fighters`.
  The "Move here" tip passes the unit to `sim.path`, so its turns are a horseman's.
- build-4: `units::can_raise_fighter` and `units::riders` say who can ride; `units::foot_army` is the army the planner grows.
  `muster` sizes and feeds only the foot army (its `armed` leaves a horse party out of `PLAN.army`, and a hungry horse party
  sends nobody home). A horse party stands, takes and packs animals like any army.
- A stage army takes `"fighter":"horsemen"`; `armyAt` and `armyPack` take `fighter`; an order names it `{"horsemen": k}`.
- A horseman who starves goes home with his mount, as any disband; only one killed in a fight loses it.
- `engine/check.sh` whole now runs past ten minutes on a cold-ish runner.

## build-3 → later steps
- Page: the army's panel is `www/panels-army.js`; the army's ring is `Sim.ringOf`; the feed has `packAnimals` (an army taking
  animals from none), so SAVE_VERSION is 42. A settlement's Raise… offers horsemen since the review.
- A horse party's cut-off and hunger texts still say "warriors" (the engine's note "a turn's food for its warriors", the
  panel's "loses a warrior"): for whoever next touches them.
- `check.sh` whole runs past ten minutes: run `www/play/all.mjs` as its own call.

## build-4 → later steps
- The AI's riders are `units/ai_riders.rs` (`RIDERS` in `data/units.rs`); `ai_land.rs` holds the claim and signposts moved out of `ai.rs`.
  `canvas.md` has the settings and the two watched games.
- `packs.rs` counts horsemen `off the post` as away from the post and from every store, since that is where they wait.
- `paths::within_march` takes the turns and the march. Clan homes are looked at only inside it: without that, a turn on large 8 took ten times as long.
- `SAVE_VERSION` is also pinned in `www/check.mjs`.
- An idle player with two warriors falls more often on the held-out maps than on main (7 of 36 against 3): read it again after any planner change.
- Red's party on medium 9 is called home for its capital five times in 20 turns: rule 2 of `direct` sends whichever army is asked first, so
  riders and foot both answer one threat. Letting one answer is the next thing to try.
- Horse parties' cut-off note still says "for its warriors".

## build-5 → later steps
- `judge.rs` has the pack group (`judge_pack.rs`, `Scores.pack`): per civ every ten turns to +200 the ring at the best army's
  stretch and its claimed tiles, the animals and horsemen; each turn the horsemen's army-turns away from the post and the stores;
  the claimed tiles horsemen took and the clans they won. `sweep --judge` runs each map with `Config.pack` off (`sweep_packs.rs`,
  `no_pack`, `packs_vs_control`) and prints a `packs` block. Its readings: `judge.md`.
- The pack-off control matches 550's Branch column on every general score it has, so the control is the tree without animals or horsemen.
- `script.rs`'s order-coverage test is on seed 8 now. On seed 4 the scripted civ's army is down to one person by about +10, its
  camp dies and is raised again, so its turn-45 Zone has no tile to take (people less one). Seeds 8, 11 and 12 give all seven orders.
- `core/tests/save.rs` pinned the version as 42 after build-4 made it 43; it now reads `SAVE_VERSION`, so the next bump won't stale it.
- A held-out led civ with two warriors still falls more with packs on (7 of 36 against 3): see `judge.md`.
- The text view's `packs` block lists the pairs and the counts beside their control, with no verdict.

## review → later steps
- A branch's page is at `https://dontpanic345.github.io/sansfiat/b/<branch>/engine/`: `tools/pages.sh` puts each site folder under
  the branch, so the address in `relay/prompts/review.md`, without `engine/`, gives a 404.
- Combat losses take the fallen's share of the pack animals (`units/fight.rs`), so SAVE_VERSION is 44.
