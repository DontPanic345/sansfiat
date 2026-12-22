# #551 build-3 (easel): animals and horsemen on the page

build-1 and build-2 left the rules: `Order::Pack`, `units::ring_of`, `pack::saves` and `keeping`, `Fighter::Horsemen`. Show them. Change no rule.

## What to build

1. **The ring** (`web/src/lib.rs`, `www/screens/play.js`). `Sim.ring_of(unit)` beside `Sim.ring(civ)`. Selecting an army draws its own ring; selecting a civ
   draws the civ's bare one. The tile tooltip reads whichever is drawn.
2. **The army's panel** (move `campShape` and its helpers from `www/panels.js` to `www/panels-army.js`, as `panels-clan.js` was):
   - a **Horsemen** row, after Archers;
   - a **Pack animals** row: "2.0 of 2, save 4.2 days a turn, take 0.1", with a tip saying they come from the store its line ends at and carry two loads each. At 0, "none";
   - a **March** row where there are horsemen: "two days' walk a turn", or, mixed, "at a walk: its horsemen keep pace with the rest";
   - the button **`Pack animals: off`/`on`**, beside the two switches; the order's refusal as its greyed reason.
3. **Raise…**: horsemen in both steppers (into an army, and the civ's new army), greyed with the engine's reason. Disband… already reads the kinds.
4. **A herding clan's Herd row** adds what its animals carry to its festival, from the engine: "its animals carry 4.0 of the 6.0 food it takes to its festival".
5. **The map** (`www/map/layers/units.js`): an army with pack animals has a small laden beast beside its figure, and one with horsemen a horse's head over the shoulder
   opposite the bow. Draw them as the bow is drawn, in code, dark with a pale edge; no atlas cell, and nothing generated. The number becomes `6+2+3` for warriors, archers, horsemen, with zeros at the end left off and a zero between kept.
   They read at the laptop's default zoom.
6. **The feed**: a line when an army first takes pack animals, and horsemen raised by name.

## Proof

- **`www/play/packs.mjs`**, in `all.mjs`, on a stage: press `Pack animals: off`, end a turn, and the ring has more tiles than the civ's; press it again, end a turn, and it's back. Raise a horseman with a herding clan;
  on a stage without one the option is greyed with its reason. The herdless stage keeps refusing after some turns. Move him, and he goes twice as far as a warrior.
- `check.mjs`, `units.mjs`, `buttons.mjs`, `ring.mjs` and `army.mjs` updated. The Tests screen runs both new stage tests to their pass.
- **Medium 9** through `live.mjs`, leading Red from the pick: every Page item under Goal's first sentence, AC1, AC2, D1, D2 and D3 in `relay/specs/551/checks.md`.
  The sketch, led with two warriors, had horsemen refused at the pick and allowed at +1, the first animals at +4, and a ring of 150 tiles against 41 from +9.
  Your turns may differ. Then **small 9** leading civ 349, for AC2's refusal from +1 to +10 (its herds have no animal to spare). Write them in `relay/specs/551/page/readings.md`, with screenshots of the ring both ways, a horse party and a loaded army.
- Look at each screenshot at full size and redraw what doesn't read. `engine/check.sh` passes.

**Yours from `checks.md`:**

- AC1: On the page, a line with pack animals draws a wider ring than the same line without them.
- AC2: On the page, a civ with herds can raise horsemen and a civ without can't, and a stage test shows a horseman marching further in a turn and eating more.
- D1: A pack animal changes `carry` through the actor, and with it the festival walk, the pack and the line.
- D2: Horsemen are a kind raised only by a civ with herds. They march further and eat more.
- D3: An animal is priced in days: what it carries, and the days it saves a walk.

Commit as `#551 build-3: animals and horsemen on the page`.
