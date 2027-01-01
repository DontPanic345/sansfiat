# #549 review

Same vendor as the builds. `origin/main` is still `a0ce1fd`, the piece's base, so there was nothing to merge.

## Fixed

- **An army's pack read the kind's base, not the actor (D4).** `units::cap_of` for a camp went through
  `pack_cap(people)`, and so did five readers holding a unit: `civs.rs` (the fill at a fallen capital,
  `keep`), `ai.rs` (the full pack), the page's `pack_cap`, `view.rs` and `story.rs`. A pack animal would
  have changed an army's line and not its pack. All read `cap_of(u)` now, which reads `Actor::carry`.
  `pack_cap(people)` stays for a pack before its unit exists and for the judge's yardstick.
- **The job table's base share was not used (D1).** `jobs.rs` listed each job's base and then wrote the
  shares by hand beside it, so a new job was a row and a term in a second list. The shares come from the
  rows now: the dig job keeps its base, and every other job gives up `d` of its own.
- `docs/architecture.md`'s Labour row said each job has a `dig` rate. The rate is the good's.

## Read after the fixes

- The 21 retro digests equal `digests-main.txt`.
- 16 digests on four maps no step ran, at turn 400, equal a fresh build of main's: medium 21, small 41,
  small 42 and small 61288, each on the AI, `--lead`, `--state` and `--no-exchange`.
- The page game on small 61288: `page: turn 261 digest 70935a9bbbdc045f`, and the CLI the same.
- `bench --size large 8 --after 50`, three rounds, alternating, in one session (ms a turn):

| Round | F `929b84a` | main | branch |
|---|---|---|---|
| 1 | 64.480 | 36.512 | 27.291 |
| 2 | 64.880 | 37.379 | 27.916 |
| 3 | 65.585 | 36.531 | 27.389 |
| **median** | 64.880 | 36.531 | 27.389 |
| **of F** | 1.00 | 0.563 | **0.422** |

## What still names a capital

`capital == tile` stands in the lookup (`settle::locate`) and in checks of whether a tile is a capital
(claims, the outlook, the judge, a stage). None picks a store. The levy and the stage's `LevyPaid`
still branch on `Seat.settlement` to pick a tally (`Civ.levied` or `World.settle_levied`), not a store.
