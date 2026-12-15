# Build 3 · Four-way judge rows (D8)

Revision measured: relay/694 (build-3 head) on fe5fe53 + builds 1-2. Reference: origin/relay/639-base at 0bebbea (Standing there still counted land, so its numbers are not comparable in size).

Sources, per civ per map, one column each: **AI** = the watched all-AI game read at its frozen end (`Over`, no continuing past it); **idle** = led, no orders; **piece** = led by `script::Auto` through `act`; **Reach** = led by the two-rule policy (`cli/src/sweep_reach.rs`, `outlook::reach_claim`, guard `data::REACH.guard`). All use the same seed, config, pick, extra null draws (0 here) and `rank_of`. Cell: `Standing #place (end why +turn)`; end why l=limit, f=fell. A led game can end at the led civ's fall (f), a watched one at its limit, so horizons differ and are printed.

Captured: `judge-sweep.json` (one `sweep --judge --json`), `judge-sweep.txt` (the text run of the same sweep, deterministic: same rows), traces `trace-small2-red.txt`, `trace-small6-red.txt`, and the Reach lines `reach-small2-red.lines`, `reach-small6-red.lines` (feed to `play --game F --seed N --size small --civ 1`).

Coverage: 7 maps (small 2,3,6,9; medium 8,9; large 8) x 3 civs = 21 rows, all four sources measured in each (no missing, none copied: ids and values differ per source; see JSON `led[].{ai,idle,auto,reach}`). Pre-games ended by centres: 7 of 7 (`pregame_by_centres` 1 each). Digest mismatches: 0 on all 7. Panics: none (`panics` is empty).

| map | civ | AI | idle | piece | Reach |
|---|---|---|---|---|---|
| small 2 | 453 | 0.228 #1 (l+200) | 0.169 #2 (l+200) | 0.188 #2 (l+200) | 0.158 #2 (l+200) |
| small 2 | 454 | 0.000 #3 (l+200) | 0.000 #3 (f+6) | 0.209 #1 (l+200) | 0.195 #2 (l+200) |
| small 2 | 455 | 0.073 #2 (l+200) | 0.000 #3 (f+49) | 0.000 #3 (f+28) | 0.050 #3 (l+200) |
| small 3 | 174 | 0.196 #1 (l+200) | 0.000 #3 (f+3) | 0.173 #1 (l+200) | 0.094 #2 (l+200) |
| small 3 | 175 | 0.062 #2 (l+200) | 0.065 #2 (l+200) | 0.133 #1 (l+200) | 0.060 #2 (l+200) |
| small 3 | 176 | 0.000 #3 (l+200) | 0.000 #3 (f+3) | 0.000 #3 (f+4) | 0.000 #3 (f+13) |
| small 6 | 410 | 0.167 #1 (l+200) | 0.000 #3 (f+4) | 0.000 #3 (f+10) | 0.110 #2 (l+200) |
| small 6 | 411 | 0.000 #3 (l+200) | 0.000 #3 (f+4) | 0.169 #1 (l+200) | 0.105 #3 (l+200) |
| small 6 | 412 | 0.093 #2 (l+200) | 0.090 #2 (l+200) | 0.111 #2 (l+200) | 0.091 #2 (l+200) |
| small 9 | 347 | 0.117 #2 (l+200) | 0.000 #3 (f+5) | 0.000 #3 (f+69) | 0.094 #3 (l+200) |
| small 9 | 348 | 0.100 #3 (l+200) | 0.108 #2 (l+200) | 0.114 #1 (l+200) | 0.099 #2 (l+200) |
| small 9 | 349 | 0.145 #1 (l+200) | 0.000 #3 (f+94) | 0.164 #1 (l+200) | 0.000 #3 (f+162) |
| medium 8 | 744 | 0.102 #1 (l+250) | 0.097 #1 (l+250) | 0.097 #1 (l+250) | 0.089 #1 (l+250) |
| medium 8 | 745 | 0.030 #3 (l+250) | 0.023 #2 (l+250) | 0.027 #2 (l+250) | 0.023 #3 (l+250) |
| medium 8 | 746 | 0.032 #2 (l+250) | 0.013 #3 (l+250) | 0.028 #3 (l+250) | 0.010 #3 (l+250) |
| medium 9 | 590 | 0.038 #2 (l+250) | 0.025 #3 (l+250) | 0.032 #2 (l+250) | 0.025 #3 (l+250) |
| medium 9 | 591 | 0.127 #1 (l+250) | 0.108 #1 (l+250) | 0.122 #1 (l+250) | 0.104 #1 (l+250) |
| medium 9 | 592 | 0.035 #3 (l+250) | 0.029 #3 (l+250) | 0.037 #2 (l+250) | 0.031 #3 (l+250) |
| large 8 | 1599 | 0.040 #2 (l+300) | 0.042 #2 (l+300) | 0.033 #2 (l+300) | 0.037 #2 (l+300) |
| large 8 | 1600 | 0.083 #1 (l+300) | 0.000 #3 (f+15) | 0.000 #3 (f+10) | 0.072 #1 (l+300) |
| large 8 | 1601 | 0.000 #3 (l+300) | 0.000 #3 (f+4) | 0.000 #3 (f+4) | 0.000 #3 (f+65) |

Civ column is the civ id (ids in order on each map).

## Independent replay of one Reach row (small 2, Red 453)

The native Reach run's lines were recorded (`reach-small2-red.lines`) and replayed through `play --game` with `judge FILE`, which reads the save, not the sweep code: Standing at +200 15.8% rank 2 (limit +200). The sweep row: 0.158 #2 limit +200. They agree. The digest of the game is the engine's own; the judge row lists 'game 15.8% rank 2'.

## Page opening and matched orders

Lead Red on small 2 from the pick (`play --seed 2 --size small --civ 1`). Reach's first orders (test `sweep_reach::opening_on_small_2`, trace `+0`): `raise n=1` (new army at the capital: no army yet) then `claim` = the 43 current tiles plus tile 307 (-3,-5). Sent through `play`: both accepted; the civ note reads 'the claim adds 1 ((-3, -5)): its land is 44 tile(s)', an army 459 is raised at 166 (-8,-6) (the capital); end; turn 282 shows Red 13.4% rank 2 (Blue 13.5%). The trace's first line gives the same two orders, and the next turn's plan raises `into 459`, the capital army. Not a browser run: the page was not driven here.

## Reference (origin/relay/639-base)

The original `relay/retro/m5/game/reach.py` on the base binary (path swapped, scratch copy), small 2 civ 1, 200 turns: Standing 89.0% rank 1 at +200 (idle 28.7% rank 2, AI 37.0% rank 1; those pre-date build-1's Standing, which dropped land). New revision: Reach 15.8% rank 2, AI 22.8% rank 1, idle 16.9% rank 2. No cached measurements were used. Only this one row was run on the base: the script takes about 4 minutes a game.

## Pre-canvas traces (bounded, 200 turns)

`trace-small2-red.txt` and `trace-small6-red.txt`: per turn the orders (ok flag), then every turn's line with claim size, own clans, own people, armies (id@home:people), competing non-capital rival homes (clans of other civs not on their capital), and own homes with a rival army on them.
- small 2, Red: claim 43 to 151 tiles; clans stay 16, people 129 to 164; one army of 4.0 at the capital; own homes under a rival army: 0 all through; rivals' non-capital homes 24 to 36. No wins, frees or losses of clans or armies in 200 turns.
- small 6, Red: claim 47 at +10, 69 at +30, 152 at +200; own clans 6 early, 13 at +200, people 72.0 at +200; one army of 4.0 at the capital (416@472); own homes under a rival army 0 throughout; rivals non-capital homes 22 to 26. No wins or losses of armies.
Quick forks for the canvas: `play --game F --seed 2 --size small --civ 1 < reach-small2-red.lines` (and seed 6); every `end` line is a turn, so truncating the file after the k-th `end` is a fork at +k. Regenerate with `REACH_TRACE=seed,civ,turns,out cargo test --release -p sansfiat --bin sansfiat trace -- --ignored --nocapture`.

## Not done

- The page opening was driven through the CLI `play`, not in headless Chrome (`www/play.mjs`), so it is a CLI proof of the same engine door.
- The traces count homes and armies but not wins/frees/losses by event: no free, loss or army order reasons were printed beyond Reach's own two orders (Reach gives no marches). Small 6 beyond +30 is read from the file, not summarised here.
- The reference ran one row on the base, not all 21.
