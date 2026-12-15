# Build 1 · rules and readings

Engine built at the end of this step: `engine/core/src/allegiance.rs`, the `allegiance` step
after `claim` in `TURN`, `SAVE_VERSION` 35. `engine/check.sh` passes whole.

## The rule as built

- Each playing turn, after `units` and `claim`, `allegiance::step` reads every camp with people,
  of a civ that has not fallen, on its own tile (`occupiers`). For each clan in id order whose
  home has exactly one civ on it: unaligned joins that civ (`ClanJoined`, `By::Army`, normal
  `come` bookkeeping, `civ.joined += 1`); the civ's own stays; another civ's is freed
  (`ClanFreed` civ = lost, other = freer, `civ` None, `drawn` 0, `freed = {civ, turn}`,
  leaning and gifts kept, no join counted). One transition per resident per end.
- Zero or two civs on the tile, a scout, a zone, and the tile's owner change nothing.
- A fall (`civs::fall`) runs inside `units`: its clans go unaligned with no marker, and the
  taker's army on that tile then wins the now-free residents in the same end.
- `freed` is cleared by the next `step` once `turn < w.turn`, by any join (`come`), and is never
  set by a fall or inherited (`new_clan`). `allegiance::freed_by` shows it only while
  `freed.turn + 1 >= w.turn` and the clan is unaligned: first view after the end shows it, one end
  later it is gone. Reload replays the log, so the same turn shows the same marker.
- The five routes to `leaning::land` are gone (lean, claim order, claim step, settlement
  founding, founding's initial claims); `leaning::land` and `By::Land` are removed. The initial
  reach joins and own-clan selection in `civs::found` stay. `civs::repair` now also hands a
  civ's own-clan role on when that clan has been freed.
- The aligned off-land defection rule, daughters and the lean threshold/tie logic are unchanged.
  Consequence: an aligned clan's own-civ leaning now fades like any (it was held at `join` while
  its home was on its land); the defection rule only reads it for clans off their land.
- Standing: `stats::standing_people` gives per-civ numerator (aligned clans + every unit,
  scouts included) and the all-people denominator; `standing_parts`/`Parts` are gone. Judge
  `clans_200`, `land_200`, `on_land_200`, solo `clans`/`land` are gone. The page row gets
  `standing_people` and `freedBy`; `standing_clans`/`standing_land` are gone.
- Inspect: a clan's top-level `civ` is `clan.civ`, `freedBy` is the nullable civ id, a tile's
  `civ` still reads land. `--list clans` rows also carry `civ`.

## Tests that carry it (all fast)

`core/tests/allegiance.rs`: free clan won, two clans at one home, approach wins none; same-civ
stack acts once, two civs act not; mixed ownership at one home (free / rival / own) takes one
step each with leaning, gifts and `drawn` as stated; a gap neither resets nor reserves
(Blue can win it first); scout, zone, fallen civ's army and a moved home; scout on a rival clan
on Red's own land; marker at the first view after `end_turn` and gone one end later, and a fall
sets none; a freed clan leans to Blue by the ordinary rule (gift cause) and a join forgets the
marker; save replay with occupation; small 2 Standing sums. `leaning.rs`, `claim.rs`,
`civs.rs`, `outlook.rs`, `exchange.rs` land-join tests were rewritten to the new rule;
`stage/siege-and-fall.json` now expects the army on the fallen capital to win that clan.

## Standing arithmetic, small 2, Red #453 at the pick (turn 281)

From `cargo test --test allegiance on_small_2 -- --nocapture`; the same sum by clan civ and unit
civ equals `stats::standing` exactly at every line.

| Point | Red numerator | Denominator | Standing | Red units | clan 429 civ | tile 307 owner |
|---|---|---|---|---|---|---|
| pick | 99.674322948 | 771.654598521 | 0.129169609225 | 2.000 | none | none |
| after painting 307 (the reach claim) | 99.674322948 | 771.654598521 | 0.129169609225 | 2.000 | none | Red |
| after Raise one warrior | 99.674322948 | 771.654598521 | 0.129169609225 | 3.000 | none | Red |
| after an empty end (turn 282) | 107.136929806 | 801.412931779 | 0.133685052433 | 3.000 | none | Red |

Old rule (baseline.md): the same paint made #429 Red's and Standing 21.5% → 22.3% in the page's
old two-part reading. The text view at the pick now reads Red 12.9%, Blue 12.5%, Gold 6.9%
(the old view counted land people). The reach line and the claim order in the text view now say
the border reaches clan 429 and only an army alone on the home or the market wins it.

## Page and field orders (replayable; CLI only this step, build-2 stages them)

Fresh game each time: `sansfiat play --game F --seed 2 --size small --civ 1`, then lines.

AC1 (arrival): raise one camp, `{"type":"move","unit":459,"to":307}`, `end` ×2 and
`inspect F '#429'`:
`end 1: army at 248 (-5,-5), clan 429 civ null`; `end 2: army at 307, clan 429 civ 453`, feed
`Clan 429 joins Red: Red's army stands alone on its home`.
Control, `move` to 277 (-4,-5) one tile short: ends 1-4: army at 248, then 277; clan 429 civ
null throughout, no military join (clan 338, which lives at 277, is won, as the rule says).

AC4/AC6/D5: the unit test above plus `play` of the reach claim order: clan 429 stays null, Standing
unchanged at 1 decimal.

AC2/AC3/D1/D2/D3/D4/AC5: no small-2 or small-6 front march was run: Red's nearest aligned
rival clan is 13 steps off (Gold clan 67 at 107 (-11,7); a three-warrior march there reached (81) in three ends,
then clan 67 no longer existed to inspect: it was merging and starving), so the sequences are pinned by `core/tests/allegiance.rs`
(rival → unaligned → occupier on the same ID, leave after the first end, return after a gap,
contested home, scout, zone, mixed residents, fall) and by `siege-and-fall`. Build-2's two
stages should stage them on the Tests screen; `inspect F '#ID'` now carries `civ` and `freedBy`
at the top level for every check, and `inspect F --list clans` gives each clan's `civ`.

## Left for build-2

Display copy (the page's Reach tooltip still says "a claim that joins a clan's home"), the clan's
panel reason for a freed clan beyond one line, the feed's text for `clanFreed`, and the two
stages. `cli/tests/play.rs`'s pick-view bound is now 100 lines (was 90): there are more unaligned
clans in reach at the pick since land no longer joins them.
