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

## build-2 (the page)

- The new rows: `panels-store.js` (Store, Came in, Spent, wares, Gift), `panels-army.js` (Attack, Defence, Pay, Food in,
  cut-off words), `screens/tip.js` (the tooltip), a raise option's `preview` in `panel.js`.
- View fields added: a civ's `gift_words` (the engine's wording when the gift reaches nobody, `gifts::near_words`, which
  the text view shares); an army's `eats`, `came`, `near_store`, `no_beasts`; `Sim.signpost(tile)` (`{worth}` or `{error}`).
- Fixed in the engine: a rival's army that won a clan on the led civ's land took the tile in the same turn, so the join
  never alerted (`World::on_my_land`); a staged game's setup raise showed in its first turn's ledger.
- A built route's line gives its days and turns now, not the days before the trail: the engine keeps no such figure.
- `raise.mjs`'s paid Pay case stands on medium 9's salt and obsidian market: a change to that map's pre-game moves it.
- Screenshots of the three panels: `page/`. The open Legend covers much of the map at laptop and phone, and the civ's button
  row is still under the panel's fold at laptop and phone: build-3's to judge.
- The bottom panel's height follows its content, so the map resizes and rezooms under the pointer when a row wraps (seen
  painting a zone: the army panel grows a line on the first click). The new army rows make this likelier. For build-3's
  look at the panel as a whole.

## build-3 (the page, played)

- `play/count.py NAME…` counts a game in `play/` for `decisions.md`; the play step adds its small 2 row with it. It needs `cargo build --release`.
- New: `core/src/threat.rs` (`CapitalThreatened`; numbers `THREAT` in `data/game.rs`), `settle::sites` and `Sim.sites()`, `units::to_trail`, `web/src/rules.rs`
  (the free functions out of `lib.rs`), `www/screens/paint.js` (pure parts out of `play.js`). Scripts: `sight`, `route`, `threat`, `posts`, `words`.
- None of it moves the digest: events, notes and outlook words are derived. `SAVE_VERSION` stays 45.
- `units::turns` never returns on a path no walker can take. Give it a walkable path (`path_between`), never a route plan's.
- Keep −1 and Keep +1 are gone from the page: `stepper Keep… N go`. Labels with brackets need quotes in `live.sh`; `key P` and `key U` paint.
- After `load` nothing is selected: press the civ's chip first. Look at each command's answer: a refused `select` leaves the old panel up.
- An army wins a clan by ending its turn on its home, two turn ends when a rival holds it. Two turns past its pack it should be on its way or disbanded.

## review

- An army row has `rests`: the turn ends after this one its tile gives nothing. A button with `idle` is greyed with it when the rules allow the order but it would do nothing.
- `list units` works in `live.mjs`; `list army` and `list camps` fail with a bare `Uncaught`.
- A marching army's line brings little or nothing (its days go to the road), while the Line row says what all its labour would carry: read Food in beside it.
