# #550 qa

## Verdicts

| Line | Verdict | Evidence |
|---|---|---|
| Goal | met | Herds give 19% of civ 590's and 592's food and 11% of 175's; they breed, are eaten and traded (ware in 17% and 31% of market-turns, medium 9 and small 3); herders hold 2.5 to 3.6 times a farmer's tiles a person (`qa/watch-medium-9.md`, `watch-small-3.md`). Two bugs below. |
| D1 | partly | Row, store, no farm-and-herd clan-turn, no farmer past 2 steps all hold. But one turn with no herding days slaughters the whole herd, and the clan stays a herder with no stock, for up to 193 turns (`qa/emptied.md`, `emptied-clans.md`). |
| D2 | met | `cargo test --test herds`: 12 pass, including the steady-herd notch test. |
| D3 | met | Same tests (start and its debit); the flap below shows the cost of the free wild start. |
| D4 | met | `wc -l`: clans.rs 569, reap.rs 289. |
| D5 | met | `gh`: PR 418 and issue 342 both CLOSED. |
| D6 | met | Page, medium 9: beasts drawn (`qa/page-herds-map.png`), Herd row equals `inspect`; `www/play/herds.mjs` passes with the View toggle. |
| AC1 | met | Page: clan 15 reads 5.0 animals at turn 299 and 0.0 at 300 (`qa/page-clan15-empty.png`), clan 119 16.2 at 324. |
| AC2 | met | `qa/stages.md`: herder-holds-wide-land passes in wasm; all-AI games have 0 farmer clan-turns past 2 steps and herders at 3. |
| AC3 | met | `qa/stages.md`: herd-grows-to-its-grass passes, field share 0. |
| AC4 | met | `judge.md`: grass civs +0.0117 (s.e. 0.0043, 9 of 12). Rerun: 590 +0.019, 592 +0.009, 175 +0.026, 174 -0.004 (window). |

## Checklist (numbers set before the proving runs)

Maps: medium 9 (civ 590, 592) and small 3 (civ 174–176), pick to +200. Control: the same build with herds off where a
harness can switch it, and `main` on the same seed. Every line starts unmet.

| Line (owner's words) | Claim | Number accepted | Observable: holds / fails | Proving step | Put off |
|---|---|---|---|---|---|
| **Goal**: A civ on grass has a second way to feed itself: its clans keep herds. A herd is a store that walks and breeds. Animals graze the clan's land, breed by what it carries, and are eaten or traded, and herding clans hold wide, thin land. It is rebuilt on main, on C's jobs table, from #342's spec and probe (on branch `relay/342`, `relay/specs/342/`). | herds feed a grass civ | ≥0.10 of a grass civ's food | `harvest` animals > 0 over turns / herds nobody eats | qa/watch.py | — |
| | walks | stock is kept across a home change | animals after a move / lost | inspect over turns | — |
| | breeds by what land carries | K differs by land, stock ≤ K | logistic rise / flat | qa/watch.py | — |
| | eaten and traded | harvest > 0 and market `ware` > 0 on ≥ half of turns | — / never traded | qa/watch.py | — |
| | wide, thin land | herders' tiles a person ≥ 2× farmers' | — | qa/watch.py | — |
| | rebuilt on main, jobs table | a `Job::Herd` row | — | source | — |
| **D1**: #342's spec stands: animals are a good, the herd is the clan's breeding stock in its store, herding is a job row, and the herd grows by the logistic rule toward what the clan's days and grass carry. A clan farms or herds, not both. A herder holds land to a wider radius, and its herd goes where it goes. | good, store, row | present in inspect | — | inspect | — |
| | farms or herds | 0 clan-turns with fields>0 and herds>0 | — | qa/watch.py | — |
| | wider radius | no farmer past 2 steps, some herder at 3 | — | qa/watch.py | — |
| | herd goes with it | moves and daughters keep animals | — | qa/watch.py | — |
| **D2**: The notch weighs a herd by its steady yield, not this turn's increase (#342 spec item 8, probe p4). | steady yield | a new herd with take 0 keeps its share; paired test passes | — | test, inspect | — |
| **D3**: A herd starts from the game on the clan's tiles, and from the wild beyond them where that isn't enough. | debit | game on claims falls by min(want, game); start = 0.5 a person | — | inspect at pick | — |
| **D4**: `clans.rs` splits when herds touch it. | split | clans.rs < 600 lines, reap.rs holds reap | — | wc | — |
| **D5**: PR #418 closes, and #342 closes with it. | closed | both CLOSED | — | gh | — |
| **D6**: The page draws herds, and the clan panel counts them. | drawn; counted | beasts on screen; Herd row = inspect | — | live.mjs | — |
| **AC1**: On the page, a clan on grass herds: the map draws its herd, the clan panel counts its animals, and the count changes across turns. | as D6 and count changes | ≥2 different counts over 30 turns | — | live.mjs | checks.md: clan 566 rests at half K (builder) |
| **AC2**: On the page and in a stage test, a herding clan holds land to a wider radius than a farming clan. | page; stage | herder 3 steps, farmer ≤2; test passes | — | Tests screen, inspect | — |
| **AC3**: A stage test shows a herd growing toward what the clan's days and grass carry, and a clan that herds doesn't farm. | grows toward K; no farm | rises to ≥ K/2, never past K; field share 0 | — | stage test, watch.py | — |
| **AC4**: Civs on grass gain Standing against the no-herds control, the sweep with herds off. On main, 11 of 21 civs don't farm, and they gain +0.012 of Standing against no fields where farmers gain +0.049. | grass civs gain | mean window gain > s.e., more than half gain | — | judge.md; two maps re-run | — |

## What the proving steps showed

The tables are in `qa/`: `watch.mjs` (two maps, herds on and off), `emptied.mjs` and `flap.mjs` (seven maps),
`clan.mjs` (one clan turn by turn), `stages.mjs`. The control is `Config.herds` off; main has no herds.

## The two games

Turns and Standing from `sansfiat judge`: game / every civ on the AI / idle led civ.

- **Feature** (medium 9, civ 590, +100): 18.6% / 7.3% / 6.5%. All 11 Red clans herded from the pick. The player had
  no order that touches a herd, and saw no clear effect of claim, army or gift on one. It saw clans 63 and 66 give up
  herds when starving, and clan 71 flap (confirmed below). It used `inspect`, outside its rules.
- **General** (small 3, civ 175, won by conquest at +49): 41.4% at +50 / 11.9% / 7.3%.

Play findings by kind:

- no choice: herding has no order; clans choose it (by design).
- reason: the general player's later notes are one per batch, written by a script (from about +16).
- no result: feature, the gift "reaches no clan at your market" for most of the game; general, the same.
- idle: feature had 69 turns of 100 with no order, the longest run 32.
- missed line: none shown by the evidence.
- never tried: general, the gift, guard and scout; feature, the guard and pillage.

## The page

`live.mjs` on medium 9, watched, pick at 294: clan 15 and clan 119 selected, map and panel shot, game saved. CLI
`inspect` of the save equals the page's state for clan 15 at turn 304. No page errors. `herds.mjs` and `tests.mjs` pass.

## Bugs, most serious first

1. **A herder can be left with no herd for good.** Where a turn's routes eat all its days, the herd's land carries 0,
   `herds::take` gives the whole stock to the harvest (spec item 5), and `breed(0)` is 0 ever after. The share stays
   above 0, so no new herd starts (`start` needs a rise from 0), the notch still values an imaginary steady herd,
   and the clan can't farm. All-AI, pick to +200: small 2 223 herder clan-turns with no animals, small 6 214,
   medium 9 17. Repro: `node relay/specs/550/qa/emptied.mjs`; page `?size=medium&seed=9&run=1`, watch, clan 15 at turn
   300: "Lives by herding, Herd 0.0 animals". Not on main (no herds).
2. **Herds flap and each take-up hands out free animals.** A starving clan drops its share, eats the herd, is fed,
   takes it up again with 0.5 animals a person from the wild, and starves again. Feature game, clan 71, turns
   325-334: fed 0.78, 1.20, 0.73, 1.16 (`qa/flap-clan71.txt`). Over seven maps 195 of 632 take-ups are given up the
   next turn and hand out 465 animals (`qa/flap.md`). Rules: `herds::notch` (drop when starving), `herds::start`.

## The hunt

- `run` on seeds 11 (small), 12 (medium), 13 (large) to turn 600: no panic. `digest --game` replays both led games.
- The piece adds no order, so there is none to push to its edges.
- Not done: a scan for units stuck on one reason for 50 turns.
- The player report of a festival worth 15711.9 did not reproduce; clan 75's values match main.

