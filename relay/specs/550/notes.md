# #550 notes

## spec → builders
- `probe.diff`'s harness runs seven retro maps in under a minute because it runs each pre-game once and only the
  settings asked. `sweep --judge` runs ten games a map, and the led games besides, and takes 7 minutes.
- One civ's Standing swings by up to 0.2 between settings that differ by a hair (small 6, 410 and 412). Read
  means with their standard error, never one civ.
- `digests-main.txt` is `4b32547`'s, run in this session.

## build-2 → later steps
- One departure from the sketch: a clan moving on, and a daughter looking for a site, are scored on the larder,
  not the whole store (spec item 8). Expect small differences from `probe.md` in build-3's readings.
- No retro map was run in build-2. `engine/check.sh` and the two stages are what has run.
- `win.mjs` pins the AI's small 2 game, which herds moved: clan 29 is now freed at +6 and won back by Gold at +7.
- A clan's Store row on the page still counts its breeding stock as food: build-4's to take out (`Clan::stock`).
- A clan that drops below `HERD.herder` keeps its 3-step tiles until its next move trims them.
- The goods are 8 (`[f64; 8]`): animals at 5, salt 6, obsidian 7. Page scripts that index a store by number move.

## build-3 → build-4 and review
- The judge's herds group is `Scores.herds` (`core/src/judge_herds.rs`): per civ and total `HerdCiv` (herding clans, animals, carry at +100 and +200; animal and food harvest to +200; herders, farmers and gatherers as `Group`s at +200; starving clan-turns), `standing_window` per civ, and `festival_animal_turns` (market-turns with `ware[ANIMALS]` above 0; not per civ).
- The sweep's herds control is `MapJudged.no_herds` and `herds_vs_control` (`cli/src/sweep_herds.rs`), printed by `print_herds` beside the fields block. `judge.md` holds the readings; `/tmp/judge.json` is not committed.
- The no-herds control's terminal Standing matches `probe.md`'s "off" column to 0.0004 per civ. Herds-on terminal values differ per civ (civs 347, 1600, 1601, 412 by 0.03 to 0.13); the cause is not separated.
- The fields group's farming gain with herds on is +0.052 (8 civs farming at +200), against the probe's +0.022. The two classify farmers differently; the review should settle which is the right reading.
- Medium 8 starves at 2.12 times its control, the only map above 1.2. The others sit between 0.87 and 1.18.
- Test setup: a herd test needs a stage with six people (fourteen starve before the herd can hold), three claimed grass tiles, grain on each, and `config.ai = false`; the AI's camps take the capitals in three turns otherwise.

## build-4 → review
- Page and text readings: `page/readings.md`.
- A clan near the herding margin takes it up and drops it again within a few turns, and each take-up is a feed line:
  on medium 9 from the pick, clan 632 "takes up herding" on turns 304, 308 and 310.
- A stage with a market in reach of a lone clan sends it to the festival, where it spends the turn walking and starves
  (8 and 13 steps both did). `www/play/herds.mjs` puts its clan on an island.

## review → later pieces
- A clan with no animals left gives up its share (`herds::notch`). Flapping remains, from the free wild start: `review.md`.
- Medium 8 starves at 2.12 times its no-herds control, and nearly all of it is clans that don't herd. Nobody has traced why.
- `review/herdless.mjs MAP SEED` reads herdless herders and flapping on one map in under half a minute; run the seven at once.
