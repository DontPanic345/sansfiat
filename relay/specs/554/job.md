# #554 build-2 · The trading job

The rule is `engine/core/src/trading.rs`, its numbers `data/trading.rs`. It keeps the clay's shape: the `go` step chooses,
the harvest charges `Job::Trade`, `markets::trade` passes `trading::visits` to `clearing::trade_with` and reads the trips
back (`trading::record`). Added to the clay: `Market.want`/`supply` (saved, written only with trade on).

## Stage tests (`core/stage/`)

- `rival-land-cuts-a-route`: a sale at turn 1; Blue claims three tiles, and at turn 2 the route is cut at (-1, 0), with no days
  or load. `core/tests/trading.rs` runs it without the claim in both market id orders: the route goes on.
- `route-walks-round-rival-land`: the same claim with a second row of land. The walk takes it and no cut fires.
- `trading-makes-no-goods`: a full-share clan on fed land harvests nothing and buys food others sold. One turn only:
  what it buys does not feed eight people for long.

A stage can now open a plain market (`markets`), give a clan salt (`salt`) and start it on a walked route (`route`:
`to`, `share`, `rate`), which also sets both markets' figures so wares sell from the first turn.

## For the page (build-3)

- `Clan.trading` (`Trading`): `path` starts on the festival's tile; `offer`, `back`, `days`, `cost`, `estimate`, `learned`,
  `realised`, `rate` (food a day). `Clan.trade` is the share. `Clan.route_end`: why a route ended (`cut` has `tile`, `by`).
- `inspect` on a clan adds `worked` (days by job name) and `trader`. `Clan.worked` is derived, so the view JSON needs its own.
- The `routeCut` event is in the feed, with `line-cut.ogg`.
- `www/play/win.mjs` now leads Blue (clan 478 at tile 220): trade changes the game Red led, and its release never happens.

## Smoke: small 2, watched, +1 to +200 from the pick (281)

| | trade off | trade on |
|---|---:|---:|
| Clans / people at +200 | 189 / 1104 | 186 / 1087 |
| Starving clan-turns | 1992 / 35953 (5.5%) | 2563 / 35335 (7.3%) |
| Clan-turns on a route | 0 | 1161 |
| Routes opened | 0 | 855 |
| Ended: unprofitable / festival changed / cut | 0 | 519 / 31 / 2 |
| Longest route, turns; largest share | - | 23; 0.65 |
| Full-time trader clan-turns | 0 | 0 |

The first sizeable sale is at +3: clan 306 gives a tenth of its days, sends 0.18 salt to market 451 and nets 0.50 food.

**Trade off is main's world**: the digests of `cli/tests/save.rs`'s five games with `--no-trade` equal the version 47 pins.

**For build-4 and build-5.** Most routes last a turn or two, and starving is up 1.8 points: both are worse than the probe's
reading on this map (664 routes). `bench --size large 8 --after 50` reads 25.2 ms a turn here, one run; the spec's note has
main at 19.8 on another machine. Each trading clan weighs its land up to five times a turn (`trading::choose`).
