# Build 1 · rules and checkpoints

The rule is `engine/core/src/allegiance.rs`, the `allegiance` step after `claim` (before `hold`, `end`, `over`; Standing is
read on demand). Per playing turn: last turn's `freed` markers clear; camps with living people on a civ not fallen are grouped
by home tile into distinct civs; each clan in id order whose home holds exactly one civ gets one transition from its owner at
the start of the step:

| owner | after | event |
|---|---|---|
| none | A | `ClanJoined`, `by: army`, `unit` = the lowest-id camp of A on the tile, `civ.joined += 1` |
| B ≠ A | none | `ClanFreed` (`civ` B, `other` A, `clan`, `unit`); `clan.freed = {by: A, turn}`; `drawn = 0`; leaning and gifts kept |
| A | A | nothing |

Zero or several civs, scouts, zones and tile owners act on nobody. A fall (units step) frees clans with no marker, and a
surviving army on the capital then wins the free residents the same turn. `civs::repair` now also repairs a civ whose own
clan was freed. `leaning::land` and its five routes are gone; `By::Land` became `By::Army`. `leaning::lean` is otherwise
unchanged, so the off-land defection rule, daughters and tie order stand.

Marker: `freed.turn` is the turn counter while the step ran; `allegiance::freed(w, id)` shows it only while `turn + 1 ==
w.turn` (the first post-EndTurn view) and the next `allegiance` step clears it; `come` clears it on a join. `inspect '#ID'`
gives `civ` (the clan's own) and `freedBy`; tile ownership stays `inspect TILE` `.civ`. The web clan row carries `freed_by`.
Save version 34 → 35 (pins in `cli/tests/save.rs`).

Standing: `stats::standing_people` = (per-civ aligned clan people + unit people, all clan + unit people); `standing` divides.
The `land` part, `Parts`, `standing_land`, judge `land_200`/`clans_200`/`on_land_200` and the solo `clans`/`land` parts are gone.

## Tests (fast)
`core/tests/allegiance.rs`: unaligned stack (2 residents) joins once with `By::Army` and an army unit; one tile short wins
nothing; rival freed first then won (marker visible at the first view, gone after one more end; leaning and `drawn` handled);
a gap neither resets nor reserves (another civ wins it); two civs, scout and zone act on nobody; a fallen civ's army cannot act
and a fall leaves no marker; a moved clan is assessed at its new home; a freed clan leans back by the ordinary rule; land and
Raise leave Standing. Adapted: `civs.rs` (ties and first claim), `claim.rs`, `exchange.rs`, `leaning.rs`, `outlook.rs`,
`cli/tests/play.rs`, `cli/tests/judge.rs`, stage `siege-and-fall`, pins.

## Page / text checkpoints (small seed 2, Red #453 `--civ 1`, `raise 1` at the pick, turn 281)
Replay: `sansfiat play --game g.json --seed 2 --size small --civ 1 <<< '{"type":"raise","n":1}'`, then forks by copying `g.json`
and `g.lines.jsonl`.

AC4/AC6/D5 (full precision, Red; clan #429 civ None throughout the claim):

| snapshot | numerator | denominator | Standing |
|---|---|---|---|
| pick | 99.674322947647 (clans 97.674322947647 + units 2) | 771.654598521051 | 0.129169609225 |
| after paint 307 | 99.674322947647 | 771.654598521051 | 0.129169609225 |
| paint + raise 1 (clans 96.674322947647 + units 3) | 99.674322947647 | 771.654598521051 | 0.129169609225 |
| raise only | same | same | same |

Unaligned people 522.863774 are in the denominator only; clan #429 (unaligned, on the painted tile) counts for nobody. Old
baseline: 21.5% before, 22.3% after the click; now 12.9% before and after. The text view's chips read 12.9/12.5/6.9%.
Empty end after paint 13.4% Red / 13.5% Blue / 6.5% Gold, identical to the no-claim fork's end.

AC1 (fork march): `{"type":"move","unit":459,"to":307}` then `end`. End 1: army at 248, #429 civ None. End 2: army on 307
alone, #429 civ 453 (Red), `ClanJoined` turn 282, civ 453, unit 459: "Clan 429 joins Red: Red's army stood alone on its home".
Standing then 17.1% / 16.8% / 4.1%. The control with no march and the claim fork have no join.

AC2/AC3/AC5/D1/D2/D4: pinned by the fast tests above (two stages and the front scripts are build-2's); the front march on
small 6 is not run here.

## Other changes to know
- The text view names 4 unaligned clans in reach (was 8): freed land clans now stay unaligned, and the pick view's 90-line bound holds.
- The claim-in-reach order reads "covers the home of clan N (land alone aligns nobody)"; the reach line likewise. Claim search
  (`outlook::claim_to`) is unchanged for build-3/4.
- `engine/check.sh` passes (exit 0).
