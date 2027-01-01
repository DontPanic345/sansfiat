# #551 QA

Binary: this branch's release build. Control: `Config.pack` off (the same tree). On the seven retro maps it
equals `main` (a116fd3): my `sweep --judge --json` on `main` reads claimed tiles taken 178, clans changing
hands 302, land 1,090 and hungry far army-turns 456 of 1,525, the same as the branch's control in `judge.md`.

## Verdicts

| Line | Verdict | Evidence |
|---|---|---|
| Goal | met | Page, medium 9: a packed army's ring is 150 tiles against 41, its line saves 4.4 days a turn, a horse party raises at +1 and rides 6 tiles to the warriors' 4; in `qa/ai-tables.md` the AI's civs pack and ride. |
| D1 | met | Page: pack 10 to 15, line carries 8.4 food, clan 63's Herd row "its animals carry 4.0 of the 6.0 food it takes to its festival" (`qa/herd-row.png`); `core/tests/pack.rs` passes. |
| D2 | met | Page: "none of your clans keeps a herd" at the pick, raised at +1; one rider's 7.5 food is 5 turns, as 10 food is for two warriors. |
| D3 | met | Army row "Pack animals 2.0 of 2, save 4.4 days a turn, take 0.1" (turn 312). |
| D4 | met | `qa/fresh.txt`, 12 maps nobody had run: riders win 406 clans and take 498 claimed tiles; 30 civs keep pack animals; on four retro maps 10 of 12 civs both pack and ride. |
| D5 | met | `gh issue view 343`: CLOSED. |
| AC1 | met | `qa/ring-civ.png` 41 tiles, `qa/ring-army.png` 150 tiles, same turn (310); animals sent home, 42. |
| AC2 | met | Page as D2; `qa/march.png`; stage `horsemen-outmarch-walkers` passes (`cargo test --test stage_list`). |
| AC3 | met | `qa/fresh.txt`: ring 41.7 to 120.5 (30 of 30 civs), claimed ring 36.1 to 65.2 (28 of 30), claimed tiles taken 217 to 686. Games ended by conquest: 0 and 0. |
| AC4 | met | `qa/fresh.txt`: hungry army-turns outside the capital's ring 43.4% to 21.9%, with those army-turns up from 1,734 to 4,129. Retro 30.7% to 21.1% (`judge.md`). `main` now reads 29.9%, not 32%. |

## Checklist

The thresholds are the spec's bounds. This table was written up after the runs, so it was not fixed before looking.

| Line (verbatim) | Claims and number | Holds / fails looks like | Proving step | Put off by a step |
|---|---|---|---|---|
| **Goal**: Animals carry. A civ puts pack animals on a line, so the line costs less and carries further and the ring widens. A civ with herds can raise horsemen, who march further in a turn. The AI uses both. | days for a turn's food fall; ring up; riders go further; more than half of herding civs use both | page rows and ring move / don't | page; `qa/ai-tables.md`, `qa/fresh.txt` | build-3: AI not riding (build-4 did it) |
| **D1**: A pack animal changes `carry` through the actor, and with it the festival walk, the pack and the line. | all three rise with animals | rows move / stay | page; `tests/pack.rs` | none |
| **D2**: Horsemen are a kind raised only by a civ with herds. They march further and eat more. | refused with no herd; more tiles a turn; 1.5 food | as said / raised without a herd | page; `tests/horsemen.rs` | none |
| **D3**: An animal is priced in days: what it carries, and the days it saves a walk. | a days-saved figure above 0 off the store | days / food price | page army row | none |
| **D4**: The planner uses both. | more than half of herding civs; riders win clans on most maps | riders stand / win | `qa/ai-tables.md`, `qa/fresh.txt` | none |
| **D5**: #343 closes into this piece. | CLOSED | open | `gh issue view 343` | none |
| **AC1**: On the page, a line with pack animals draws a wider ring than the same line without them. | army ring above civ ring, back when sent home | 150 vs 41 / equal | page | none |
| **AC2**: On the page, a civ with herds can raise horsemen and a civ without can't, and a stage test shows a horseman marching further in a turn and eating more. | refusal, raise, stage passes | as said | page; stage | none |
| **AC3**: Against the control, the sweep with animals carrying nothing, civs with pack animals hold more ring tiles (decisions), and more tiles are taken or more games end before the limit (doubt). | over 3/4 of civs gain; tiles above control | gain / mean only | `packs_maps.rs` | build-5: no early endings (the "or" covers it) |
| **AC4**: R's hungry army-turns outside the capital's ring fall from main's 32%. | 3 points under control, far army-turns not down | fall / armies stay home | `packs_maps.rs` | none |

`qa/packs_maps.rs` is `packs.rs` taking `MAPS=size:seed,…`. `qa/fresh.txt` is
`MAPS=small:40,…,small:47,medium:1,medium:2,medium:3,large:2 qa_packs off on`, read with `read.py`.

## AI games (`qa/watch.rs`, pick to +200)

`qa/ai-tables.md` has medium 9, small 6, small 9 and large 8 beside the control; `ai-watch*.txt` the rows.
Eight more maps to +350 (`ai-watch-more.txt`): no army's stack stopped summing to its people. Two AI armies on
small 3 stand 50+ turns on a clan's home against a rival, by their own notes. Five 600-turn runs
(small 11, medium 3, large 2, small 48, medium 5) replay to the same digest as a fresh run; no panic.

Worse on the twelve new maps: camps lost 12 against 4, starving clan-turns 4.35% against 3.74%, capitals fallen 3 against 2.

## The two games

Civ 3 (551 mod 3, plus 1), sonnet players.

| Game | Led at end | Every civ on the AI | Idle led civ |
|---|---|---|---|
| Feature, medium 9, Gold (won by conquest, +78) | 44.6% | 10.1% | 4.6% |
| General, small 6, Gold (won by conquest, +18; 51.5% at +100) | 51.5% | 23.0% | 11.0% |

**Feature game** (`qa/feature-judge.txt`). Reached and used: horsemen (51 raise orders, 49 of them horsemen, 45 accepted), the pack
switch (5), animals in the army row, the win by two packed riders on Red's capital. Stopped by: the store (6 raises
refused), pack switches on parties away from a store loading nothing, far parties cut off.

- no choice: turns 295-372, the same order repeated (one rider, nearest clan), sent by the player's own script.
- reason: the scripted notes are policy text, not a reason per decision (the player's report).
- no result: turns 298-307, pack on for parties 616, 620, 668: the player read 0 animals away from the store. Turns 305-346, claims refused.
- idle: none; longest run without an order 5 turns.
- missed line: the gift, never set; packing at the store before marching was found late.
- never tried: gift, zone, forage and supply, pillage, disband, scout, archers.

**General game** (`qa/general-judge.txt`).

- no choice: nothing found.
- reason: turn 350, the player calls a finished game that keeps running a defect; the engine lets the world run on in `Over`.
- no result: turns 250 and 260, pack on for 416 and 448; neither loaded (448 cut off; 416 hungry and gone by 262).
- idle: turns 268-350, the game was over.
- missed line: nothing found; won at +18.
- never tried: gift, zone, forage and supply, pillage, scout, archers.

## The page

`live.mjs` on medium 9 as Red: raise horsemen (refused, then raised), raise warriors, pack on and off, ring of civ
and army, march both, army rows, a herding clan's Herd row. At turn 317 the page's `inspect` and the CLI's on the
saved game agree for all 12 units and civs (state, place, notes). The page shows no digest, so none was compared.
No page error; the only `FAILED` lines are my own mistyped option and selector. Screenshots, in `qa/`: `ac2-pick.png`,
`ring-civ.png`, `ring-army.png`, `march.png`, `army-panel.png`, `qa/herd-row.png`.

## Bugs and problems, most serious first

1. **A lone cut-off rider wins clans and takes capitals** (ask). Rule: war.md ledger 10, a capital with no army of
   its own falls to a rival army standing on it; a march has no supply condition. Gold's one-rider parties won the
   feature game against an AI that leaves its capital empty. Repro: `judge qa/feature-medium-9.json`; lines turns
   310-372. One warrior did the same in the general game (turns 265, 267), so `main` allows it; riders do it sooner.
2. **An army keeps more than one animal a person after losses** (fix, small). `pack::load` only tops up
   (`moved.max(0)`), so animals above `PACK.each` a person stay and charge keeping days until they wear out.
   Repro: `watch.rs small:48` counts 22 army-turns with over half an animal too many. `main` has no animals.
3. Not filed (wording): a party of horsemen is called warriors in its starve feed line and cut-off note
   (`notes.md` already says so).
