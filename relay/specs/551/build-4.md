# #551 build-4 (canvas): what a horseman is worth

The AI raises no horsemen yet. Make it use them well, and settle what one is worth, by watching games. "Who arrive sooner than
anyone expects and need feeding when they get there" is what it should feel like: a raid the player sees coming too late, then a party
that must go home or starve.

## What the easel gives you

- Pack animals on an army's line, already ordered by the planner; an army's own ring (`units::ring_of`); `Unit::eats`, `march`, `stretch`.
- `Fighter::Horsemen` in `data/units.rs`: march 2, food 1.5, attack 1.25, defence 0.75. `units/mounts.rs` raises them. `muster` grows only the foot army.
- The page shows all of it, and `Config.pack` off is main.

You may change any of it, `PACK` included. The design fixes only that horsemen need herds, march further and eat more.

## What to build

`units/ai_riders.rs`: when a civ raises riders, how many, and what they do that a foot army doesn't. `ai.rs` is 675 lines: put nothing new in
it but the call, and move a part out if you grow it. The sketch's `riders` in `relay/specs/551/probe.diff` is a start: a second army of up to four, raised one at a
time once there is a foot army and the levy feeds them, given the same `direct` as any army, skipping a clan home another army of its civ is bound for.

What the sketch showed (`probe.md`, `set0` to `set4`):

- Sent out one by one, riders took capitals at +3, +13 and +14, and one game ended at +15. Losing to a lone rider three turns after the pick
  is no game. Held at their post until four, the earliest fall was +11 (main has one at +7), but fewer claimed tiles changed hands than on main's retro maps.
- With `civs::keep` holding a pack for every army (build-2) and a party held until **three**, every watched bound below passes on both map sets
  (`keep3` in `probe.md`): start there. Horsemen took 151 of the 239 claimed tiles and won 125 clans.
- It is still too hard on a player who does little. Led with two warriors on the capital and nothing more, 5 of 21 civs fall, at +8 to +22; with four,
  3 fall, at +14 to +35. Main: 2 (+8, +51) and 1 (+12).
- Food runs short: stores fall from 27 to 16, and more camps starve out (12 on main, 15 to 32).

So the question is what lets riders move the map without ending games at the start or starving, and gives a player time to see them coming.
Nobody in the sketch sends riders home when the store starves: `muster` only disbands the foot. Reasons (`w.note`) say why they ride, where, and why they turn back.

## Proof

Copy `relay/specs/551/packs.rs` to `engine/core/examples/` (don't commit it there) and read it with `read.py`; its header says how. About 25 s a setting. `led.rs` beside it plays each civ led by an idle player, about 30 s a setting.

| Bound | Main | Where |
|---|---|---|
| More than three quarters of the civs with pack animals gain ring tiles, and claimed ring tiles, on themselves in `off` | | `read.py`'s last lines |
| Claimed tiles taken (`claim`) above main's, or games ended early above main's; aim for both | 178, 0 | `claim`, `ended` |
| Hungry army-turns outside the capital's bare ring (`jfar%`) at least three points under main's, with `far` no lower | 30.7%, 1,332 | `jfar%`, `far` |
| No capital falls sooner after the pick than main's earliest | +7 | `falls` |
| A led civ with four warriors on its capital falls no sooner than main's earliest, and no more than three of 21 do; with two, no more than three | +12, 1; 2 | `led.rs` |
| Horsemen win clans or take tiles on most of the seven maps | | `horsemen` line; `hclaim`, `hwins` a map |
| Both used by most civs that herd | | `beast`, `horse` per civ |

- `claim` on the seven retro maps swings from 62 to 312 between settings, so read it with the twelve too: 261 on main over the 19.
- The first four hold on the seven retro maps and, with `SMALL=12`, on twelve maps you don't tune on (main there: 83 claimed tiles, 0 ended, 35.1%, earliest fall +4).
- Watch one game on medium 9 and one on small 9 through `live.mjs`, following a horse party from raising to its end. Write what it did, turn by turn, in `relay/specs/551/canvas.md`, with the settings you tried and why you kept the last.
  If a party reads as aimless there, it isn't done, whatever the table says.
- A planner test in `core/tests/`: a civ with a herd raises riders and sends them; one without never does. `engine/check.sh` passes; `SAVE_VERSION` and pins as needed.
- No sweep: build-5 runs it.

**Yours from `checks.md`:**

- Goal: Animals carry. A civ puts pack animals on a line, so the line costs less and carries further and the ring widens. A civ with herds can raise horsemen, who march further in a turn. The AI uses both.
- AC3: Against the control, the sweep with animals carrying nothing, civs with pack animals hold more ring tiles (decisions), and more tiles are taken or more games end before the limit (doubt).
- AC4: R's hungry army-turns outside the capital's ring fall from main's 32%.
- D4: The planner uses both.

Commit as `#551 build-4: what a horseman is worth`.
