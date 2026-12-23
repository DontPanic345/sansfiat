# #552 notes

## spec → builders
- `live.sh DIR` runs `live.mjs` commands from stdin and prints only what changed. It escapes one `#` a line; without it bash reads `#310`
  as a comment and the driver looks for its page in `/tmp/sansfiat-live`.
- `Sim.lineFrom(unit, tile)` already gives a unit's line from any tile: cost, carry and what it eats.
- `gift_reach` is now, `given` is last turn: main shows both in one row, which reads as a contradiction.
- After the pick, `click` a unit cycles the tile's stack; `select '#ID'` is quicker.
- `probe/*.live.jsonl` are the spec's own presses on main, save version 44.
