# #547 review: the judge

Sources: `judge-main.json` (main), `judge-piece.json` (build-4's final), `judge-review.json` (this
review's commit: build-4 plus the planner's pack-wait fix). All `sweep --judge --json --floor`.
`compare-review-main.txt` and `compare-review-piece.txt` are `judge --compare` on them; `*` = past
the floor.

## Verdict: not shown

The claim exploit is closed and races are closer, but a led player doesn't beat idle by more than
the floor, and the watched game's lead changes hold rather than rise.

| score | main | review | floor | |
|---|---|---|---|---|
| Reach (the M5 two-rule claim player) Standing, mean of 21 | 0.381 | 0.091 | 0.061 | * claim no longer wins |
| Reach wins | 17/21 | 4/21 | 2 | * |
| led planner Standing | 0.0996 | 0.1087 | 0.047 | |
| led planner over idle | 0.0442 | 0.0428 | 0.043 | |
| planner ahead of idle | 13/21 | 14/21 | 2 | |
| led early ends (fell) | 8 | 3 | 2 | * |
| led lead changes / rank changes | 44 / 42 | 13 / 21 | 14 / 10 | * fewer (fewer early falls) |
| watched lead changes | 9 | 8 | 0 | * |
| watched maps with a lead change | 5 | 3 | 0 | * |
| watched spread @200 | 0.217 | 0.127 | 0.013 | * closer |
| watched top share @200 | 0.257 | 0.172 | 0.015 | * |
| clans changed (main counts land joins) | 346 | 181 | 32 | count's meaning changed |
| army wins / releases | — | 107 / 24 | — | the lever fired |
| camps lost / warriors starved | 27 / 124 | 1 / 108 | 3 / 104 | |
| capitals fallen (watched) | 5 | 2 | 1 | * |
| health: centres / panics / digest | 7/0/0 | 7/0/0 | — | in band |

Build-4's final vs this review (the pack-wait fix): army wins 35 → 107, clans joined 68 → 133,
watched lead changes 3 → 8, spread 0.104 → 0.127, led planner Standing 0.0960 → 0.1087 (floor
0.0043), camps lost 1 → 1, warriors starved 107 → 108.

Medium 8 Red's Reach game: rival tiles taken by fighting 0 → 0, claimed tiles lost to takers 0 → 29.

## Every civ: Standing and place at each run's own end (main → review)

| map | civ | Reach main→final | planner main→final | idle main→final | watched main→final |
|---|---|---|---|---|---|
| small 2 | 453 | 89.0% #1 → 28.8% #1 | 34.2% #1 → 31.7% #1 | 28.7% #2 → 29.7% #1 | 37.0% #1 → 30.5% #1 |
| small 2 | 454 | 57.5% #1 → 27.2% #2 | 0.0% #3 (fell +155) → 28.6% #2 | 0.0% #3 (fell +6) → 26.2% #2 | 0.0% #3 → 28.4% #2 |
| small 2 | 455 | 48.5% #1 → 4.4% #3 | 10.6% #3 → 4.3% #3 | 0.0% #3 (fell +51) → 4.7% #3 | 7.8% #2 → 5.9% #3 |
| small 3 | 174 | 26.4% #1 → 10.9% #2 | 0.0% #3 (fell +20) → 14.9% #1 | 0.0% #3 (fell +3) → 1.2% #3 (fell +3) | 54.5% #1 → 18.1% #1 |
| small 3 | 175 | 47.8% #1 → 7.3% #2 | 27.9% #2 → 17.3% #1 | 5.6% #2 → 5.5% #2 | 18.6% #2 → 8.9% #2 |
| small 3 | 176 | 0.0% #3 (fell +13) → 0.0% #3 (fell +12) | 0.0% #3 (fell +4) → 0.0% #3 (fell +8) | 0.0% #3 (fell +3) → 0.0% #3 (fell +92) | 0.0% #3 → 0.0% #3 |
| small 6 | 410 | 50.0% #1 → 18.5% #1 | 0.0% #3 (fell +10) → 0.0% #3 (fell +173) | 0.0% #3 (fell +4) → 0.0% #3 (fell +4) | 23.7% #1 → 16.4% #2 |
| small 6 | 411 | 17.1% #3 → 10.3% #3 | 0.0% #3 (fell +24) → 20.4% #1 | 0.0% #3 (fell +4) → 0.8% #3 (fell +63) | 0.0% #2 → 10.0% #3 |
| small 6 | 412 | 35.7% #2 → 10.0% #2 | 0.0% #2 (fell +76) → 16.3% #1 | 8.9% #2 → 8.8% #3 | 0.0% #2 → 18.3% #1 |
| small 9 | 347 | 18.2% #1 → 10.2% #3 | 0.0% #3 (fell +51) → 9.6% #3 | 0.0% #3 (fell +5) → 0.0% #3 (fell +5) | 19.8% #1 → 7.8% #2 |
| small 9 | 348 | 25.0% #2 → 9.7% #2 | 16.3% #3 → 11.0% #2 | 10.3% #2 → 9.2% #3 | 17.0% #2 → 7.5% #3 |
| small 9 | 349 | 62.4% #1 → 0.0% #3 (fell +148) | 35.0% #1 → 19.7% #1 | 16.4% #2 → 0.0% #3 (fell +194) | 16.9% #3 → 15.0% #1 |
| medium 8 | 744 | 51.9% #1 → 9.2% #1 | 15.5% #1 → 11.2% #1 | 9.8% #1 → 9.8% #1 | 15.5% #1 → 11.5% #1 |
| medium 8 | 745 | 36.0% #1 → 3.1% #3 | 3.5% #3 → 3.2% #3 | 3.2% #3 → 3.1% #3 | 3.2% #3 → 3.7% #3 |
| medium 8 | 746 | 32.0% #1 → 6.8% #2 | 7.5% #2 → 7.1% #2 | 6.9% #2 → 7.1% #2 | 8.7% #2 → 7.2% #2 |
| medium 9 | 590 | 19.9% #1 → 5.8% #2 | 8.6% #3 → 5.9% #2 | 5.5% #3 → 5.6% #2 | 7.8% #3 → 5.6% #2 |
| medium 9 | 591 | 59.7% #1 → 12.6% #2 | 14.2% #2 → 10.7% #1 | 12.0% #2 → 11.1% #1 | 15.7% #2 → 11.9% #1 |
| medium 9 | 592 | 28.5% #1 → 3.8% #3 | 19.2% #1 → 3.7% #3 | 4.8% #3 → 3.3% #3 | 20.1% #1 → 3.9% #3 |
| large 8 | 1599 | 35.0% #1 → 4.1% #2 | 8.3% #1 → 4.4% #2 | 4.2% #2 → 4.7% #2 | 8.3% #2 → 4.8% #2 |
| large 8 | 1600 | 13.7% #1 → 7.4% #1 | 8.3% #1 → 8.1% #1 | 0.0% #3 (fell +121) → 7.4% #1 | 8.5% #1 → 15.1% #1 |
| large 8 | 1601 | 44.6% #1 → 0.0% #3 (fell +28) | 0.0% #3 (fell +4) → 0.0% #3 (fell +119) | 0.0% #3 (fell +4) → 0.0% #3 (fell +4) | 0.0% #3 → 0.0% #3 |
