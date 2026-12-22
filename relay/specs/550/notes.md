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
