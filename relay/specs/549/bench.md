# #549 spec: the turn on large 8, and the digests, measured on main

All on the Relay runner in the spec's session, `sansfiat bench --size large 8 --after 50`, ms a
turn past the pick. F is `929b84a`, the turn before #156. Main is `a0ce1fd`.

| Build | Runs (ms a turn) | Mean | Of F |
|---|---|---|---|
| F `929b84a` | 54.575, 54.766 | 54.67 | 1.00 |
| main | 30.598, 30.255, 30.115, 30.553 | 30.38 | **0.556** |
| main + the guard (`relay/retro/m5/architecture/guard.diff`) | 26.812, 26.812 | 26.81 | 0.490 |
| main + the guard + the sowers index (`turn.diff`) | 26.664, 26.946 before the index; 22.594, 22.482 with it | 22.54 | **0.412** |

Main has grown since the M5 retro (0.53 there): on this runner it is 0.56, and the guard alone
gives 0.49, still over 0.45. So the "cheaper valuation" is needed, and it is found:

- `prof.rs` (`relay/retro/m5/architecture/prof.rs`), per step, ms a turn, 50 turns:
  main `move` 12.28, `go` 8.68, `ai` 2.92, `eat` 2.14, total 30.15; with the guard and the
  jobs-only `could`, `move` 9.50, total 27.82.
- What is left in `move` is mostly `fields::room`, which every trial reap calls for every field
  tile and which walks every clan that sowed last turn (`w.sowers`) to find the few that sowed
  that tile. An index from a tile to the clans that sowed it, built where `sowers` is built
  (`clans::harvest`) and read only by `room`, takes the turn from 26.8 to 22.5 ms.
- Valuing the sources from the jobs alone (no takes, no sowing; `turn.diff`'s `could`) saves
  nothing measurable once the guard is in (26.81 against 26.81). It is kept only because the
  jobs table makes it the natural reading.

`turn.diff` is the prototype on main (guard, jobs-only `could`, the index). Its 21 digests
(`digests.sh`) are byte for byte main's (`digests-main.txt`).

The page game on main: `node www/play/game.mjs --seed 61288` (small 61288, the first civ led,
30 turns past the pick, a reload and a save) ends `page: turn 261 digest 70935a9bbbdc045f`, and
`sansfiat digest --game` gives the same.

At turn 400 small 2, small 6 and large 8 hold settlements (`inspect --list settlements`) and
medium 8 none, so the digests read a settlement's store on three maps.

## The turn on the page (spec-review)

`page-turn.sh`: the page on large 8, all three civs watched from the pick (turn 309), `end 20`
three times, seconds for 20 turns. Wasm built by `./build-web.sh` from main, and from main with
`turn.diff`, in the spec-review's session.

| Build | Runs (s for 20 turns) | Mean |
|---|---|---|
| main | 3.89, 3.90; then 4.10, 3.88, 4.12; then 3.89, 4.09 | 3.98 |
| main + `turn.diff` | 3.96, 3.60, 3.77 | 3.78 |

A turn on the page on large 8 is about 0.2 s, most of it the page drawing and its waits, so the
engine's 26% shows there as about 5%, inside the runs' spread. The page shows the turn no slower;
the engine bench carries "faster".

## A settlement on the page, small 6 at turn 400 (spec-review, main)

`live.mjs start '?size=small&seed=6&run=1'`, `lead watch` at the pick (turn 250), `end 150`, then
`inspect '#466'`: its `state` (store, lots, lost) equals `sansfiat inspect --seed 6 --size small
--turn 400 '#466'`'s. `select '#466'` shows the panel:

    Red's settlement at (5, 4) — Founded turn 266: 0 clans, 0 people live here
      Store 26.8 of 30
      Levy 2.98 this turn

On main the CLI's JSON hashes (`sha256sum`): `#466` 009f21c5…bebb56832, `#481` c07a26ba…4713d2e1.
