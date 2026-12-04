# #547 build-1: the Reach control on main's rules

Revision: the rules of fe5fe53 (no rule changed here). The sweep is `relay/547`'s build-1 commit, which
adds `script::Reach` and the fourth comparison to `sweep --judge`. Source: `judge-main.json`, from
`sansfiat sweep --judge --json --floor` on the release build, 127 s on the runner.

## Parity with the M5 script

The Rust Reach player, run through the same retro maps as the sweep (lead civ 1 in id order, no
draws), gives the same accepted-action log as the Python script on all three named games. SHA-256 of
`json.dumps(log, sort_keys=True, separators=(",",":"))`:

| Map | Log SHA-256 | Matches `probes.md` |
|---|---|---|
| small 2 | ef4ec5a03b2a4e5d68a5e257156315b6e31087c6fb67fd68c9a6538466ea7055 | yes |
| small 6 | a166a49c57c7e3b04b73bb1ef88e1250a3cef4076b316b4298b8f233c335c5df | yes |
| medium 8 | 8b6eb704a42d785cbc109d8562cbbedf16dc2aeaf833bf8ae973ffb4921c94ee | yes |

The one-off dump was removed from the tree after the hashes matched.

## Four columns, every civ

Standing at each game's own end, with its place and end turn. Watched is the base world (every civ on
the AI) at its own end, which is the same turn for every civ on a map: conquest +35 on small 6, the
limit on the other six maps.

| Map | Civ | Planner | Reach | Idle | Watched |
|---|---|---|---|---|---|
| small 2 | 453 | 34.18% #1 +200 | 89.02% #1 +200 | 28.75% #2 +200 | 36.96% #1 at +200 |
| small 2 | 454 | 0.00% #3 +155 fell | 57.52% #1 +200 | 0.00% #3 +6 fell | 0.00% #3 at +200 |
| small 2 | 455 | 10.64% #3 +200 | 48.50% #1 +200 | 0.00% #3 +51 fell | 7.79% #2 at +200 |
| small 3 | 174 | 0.00% #3 +20 fell | 26.42% #1 +200 | 0.00% #3 +3 fell | 54.51% #1 at +200 |
| small 3 | 175 | 27.94% #2 +200 | 47.84% #1 +200 | 5.58% #2 +200 | 18.63% #2 at +200 |
| small 3 | 176 | 0.00% #3 +4 fell | 0.00% #3 +13 fell | 0.00% #3 +3 fell | 0.00% #3 at +200 |
| small 6 | 410 | 0.00% #3 +10 fell | 49.97% #1 +200 | 0.00% #3 +4 fell | 23.74% #1 at +35 |
| small 6 | 411 | 0.00% #3 +24 fell | 17.08% #3 +200 | 0.00% #3 +4 fell | 0.00% #2 at +35 |
| small 6 | 412 | 0.00% #2 +76 fell | 35.73% #2 +200 | 8.88% #2 +200 | 0.00% #2 at +35 |
| small 9 | 347 | 0.00% #3 +51 fell | 18.21% #1 +200 | 0.00% #3 +5 fell | 19.80% #1 at +200 |
| small 9 | 348 | 16.29% #3 +200 | 25.05% #2 +200 | 10.33% #2 +200 | 16.96% #2 at +200 |
| small 9 | 349 | 34.99% #1 +200 | 62.40% #1 +200 | 16.39% #2 +200 | 16.92% #3 at +200 |
| medium 8 | 744 | 15.54% #1 +250 | 51.93% #1 +250 | 9.77% #1 +250 | 15.53% #1 at +250 |
| medium 8 | 745 | 3.51% #3 +250 | 35.97% #1 +250 | 3.17% #3 +250 | 3.20% #3 at +250 |
| medium 8 | 746 | 7.48% #2 +250 | 32.04% #1 +250 | 6.94% #2 +250 | 8.74% #2 at +250 |
| medium 9 | 590 | 8.56% #3 +250 | 19.89% #1 +250 | 5.51% #3 +250 | 7.84% #3 at +250 |
| medium 9 | 591 | 14.19% #2 +250 | 59.71% #1 +250 | 12.04% #2 +250 | 15.69% #2 at +250 |
| medium 9 | 592 | 19.17% #1 +250 | 28.51% #1 +250 | 4.83% #3 +250 | 20.06% #1 at +250 |
| large 8 | 1599 | 8.29% #1 +300 | 35.03% #1 +300 | 4.19% #2 +300 | 8.35% #2 at +300 |
| large 8 | 1600 | 8.32% #1 +300 | 13.65% #1 +300 | 0.00% #3 +121 fell | 8.47% #1 at +300 |
| large 8 | 1601 | 0.00% #3 +4 fell | 44.56% #1 +300 | 0.00% #3 +4 fell | 0.00% #3 at +300 |

## Means over the 21 civs

| | Planner | Reach | Idle | Watched |
|---|---:|---:|---:|---:|
| Standing at the end | 9.96% | 38.05% | 5.54% | 13.48% |

The planner is ahead of its idle self in 13 of 21 games. Reach ends first in 17 of 21 and wins
17 games; the planner wins 6 and idle 1.

## Doubt

| Reading | Planner | Reach | Idle |
|---|---:|---:|---:|
| Games whose led place changed | 15 of 21 | 16 of 21 | 14 of 21 |
| Place changes | 42 | 33 | 24 |
| Lead changes | 44 | 32 | 18 |
| Ends before the limit | 8 | 1 | 9 |
| Ends by the led civ's fall | 8 | 1 | 9 |

Watched world (all AI): lead changes 9 across 5 of 7 maps, spread at +200 0.2172, the same as #546's
figures for this main.

## Medium 8 tile counts

The Red game of medium 8 (civ 744), Reach run: rival tiles taken by fighting 0, claimed tiles lost to
a rival's unit 0. The planner and idle Red runs take 0 and lose 0 as well. This matches `probes.md`.

Across all 21 Reach runs: rival tiles taken by fighting 10. Claimed tiles lost to rivals' units 307, by
taker (summed over the runs, the civ whose unit took them): 454 156, 410 32, 349 23, 453 23, 1600 15,
175 13, 174 12, 455 8, 411 7, 176 9, 347 4, 412 3, 744 2. The two counts measure different things.

## Health

Seven pre-games reached centres (7 of 7 maps); zero panics; zero digest mismatches.

## Historical context: the M5 figures

Red's Reach shares in the M5 record were 89.5%, 51.7% and 51.9%, with 33.8%, 26.7% and 16.3% watched at
the played game's horizon. Current main's Reach reads 89.02%, 49.97% and 51.93% on the same three games
(the M5 script leads civ 1 by index, the lowest id: 453, 410 and 744). The watched small 6 Red reads
23.74% at its own conquest +35; the +200 reading of 24.83% is the wrong end.
