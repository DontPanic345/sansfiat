# #552 notes

## spec → builders
- `live.sh DIR` runs `live.mjs` commands from stdin and prints only what changed. It escapes one `#` a line; without it bash reads `#310`
  as a comment and the driver looks for its page in `/tmp/sansfiat-live`.
- `Sim.lineFrom(unit, tile)` already gives a unit's line from any tile: cost, carry and what it eats.
- `gift_reach` is now, `given` is last turn: main shows both in one row, which reads as a contradiction.
- After the pick, `click` a unit cycles the tile's stack; `select '#ID'` is quicker.
- `probe/*.live.jsonl` are the spec's own presses on main, save version 44.

## What build-1 leaves build-2 (the view)

- `Sim.view()`: a civ row has `gift_places` (`{market, tile, clans, given}`), `gift_near` (`{market, tile, from, steps, clans}`, or null) and `ledger` (the capital's store); a settlement row has its own `ledger`. A ledger is `{levy, market, gift, armies, scouts, pay, raises, animals, spoiled, over}`, each a basket in `goods()` order; their sum is the store's change last turn.
- An army row has `attack`, `defence` (whole strength, entrenchment out) and `pays` (`{market, wares}` or `{none}`). A scout's `plan.known` and `plan.possible` have `turns`.
- `Sim.raiseAdds(JSON.stringify(theRaiseAction))`: `{people, armed, attack, defence, obsidian_attack, obsidian_defence}` or `{error}`.
- `engine::gifts::reach_words` is the text view's wording of the gift row; `gift.mjs` can hold the page to the same words.
- The ledger is derived and empty after a load until a turn ends (a loaded game replays its log, so it has the last turn's).
- `web/src/lib.rs` is at 602 lines: put new rows in `web/src/stores.rs`.
- `gift_reach` (civ row) now counts clans at every store's market; the page's Gift row still words it as the capital's.
