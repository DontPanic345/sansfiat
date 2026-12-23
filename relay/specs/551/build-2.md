# #551 build-2 (easel): horsemen

A third kind of fighter, raised only from a clan that herds. build-1 left `Actor.beasts`, `PACK`, `Unit::eats`, `Unit::stretch` and
`Config.pack`. The page is build-3's; the AI raises none until build-4.

**Port from `relay/specs/551/probe.diff`**: `march`, `eats`, `can_ride`, `raise_horse`. Leave `riders`, `hset` and the planner's changes.

## What to build

1. **`Fighter::Horsemen`**, index 2. `FighterRules` gains `eats` (food a person a turn, in `UNIT.food`s) and `march` (days walked
   for a day's labour): 1 and 1 for warriors and archers, 1.5 and 2 for horsemen. Their strength starts at attack 1.25, defence 0.75: build-4 settles it.
   Every `[f64; 2]` stack becomes `[f64; Fighter::ALL.len()]`. `SAVE_VERSION` bumps with its pins.
2. **`Unit::eats()`** sums the stack by `eats`. A pack holds `Carry.pack` turns of what the unit eats, so a horseman's is bigger.
3. **`Unit::march()`**: the lowest `march` among the kinds it has. `camp_march` walks on `UNIT.labour × march`, and what's left of the
   day after arriving is divided by it, since a day is a day. `line::turns` takes the march as an argument; the planner's calls and the page's `route`/turns pass the unit's.
4. **`core/src/units/mounts.rs`**, the new module: which clans can give a rider, and the raise. A rider's clan is one of
   `givers_at` the store with a `stock()` of `PACK.spare` (2) or more; the biggest herd first, one rider a clan. It gives a person and
   `PACK.mount` (1) animals of its stock. The store fills a pack of 1.5 warriors' food.
   `check_raise` refuses, in this order: `Config.pack` off; no clan of the civ keeps a herd ("none of your clans keeps a herd"); none at that
   store's market has an animal to spare. The food check follows, with the horseman's pack.
5. **Mounts go home**: disbanded horsemen, `give_up` and `surrender` add `mount` each to the clan's `store[ANIMALS]`. The fallen's are lost.
   Riders take no obsidian (`arm`: warriors only).
6. **A civ with two armies works.** `muster` grows the civ's first army with no horsemen in it, not its first army. `civs::keep`'s default is the sum of `cap_of`
   over the civ's armies, not the first's: with one army nothing changes, and with a horse party the store holds back food for both
   (in the sketch, the earliest capital falls at +21 instead of +11, and hungry army-turns outside the ring go from 24.0% to 22.9%). Read every other `units::camp(` caller for the same
   mistake; the scripts and stories that raise one army are fine.
7. **The text view**: horsemen in the army's line and in `view_orders.rs`' raise lines, or the reason there are none.
8. `raise`'s wire form takes `"fighter":"horsemen"`; feed and notes name them. Update `engine/AGENTS.md`.

## Stage test

`ArmySpec` gets `fighter` (default warriors).

- **`horsemen-outmarch-walkers`**: two armies of one civ, equal in people, one of horsemen, sent the same way over open ground. After one turn
  the horsemen are at a mark the warriors aren't, and after some turns with the switches off their packs have lost more food.

## Proof

- `core/tests/horsemen.rs`: refused with a store full of animals and no herding clan; refused with a herd under `spare`; the mount leaves the
  giving clan's stock; a mixed army walks at a warrior's pace; leftover labour after arriving is a day's; mounts and animals conserved
  through a disband; a horseman's ring is narrower by what he eats; `keep` is both packs with two armies and main's with one.
- With `Config.pack` off, the stack's third number is the only change to a retro map's world. Take build-1's off-digests, dropping
  that number and the save version, on small 2, small 9 and medium 9.
- `engine/check.sh` passes. Record in `relay/specs/551/stages.md`.

**Yours from `checks.md`** (the page side is build-3's):

- AC2: On the page, a civ with herds can raise horsemen and a civ without can't, and a stage test shows a horseman marching further in a turn and eating more.
- D2: Horsemen are a kind raised only by a civ with herds. They march further and eat more.

Commit as `#551 build-2: horsemen`.
