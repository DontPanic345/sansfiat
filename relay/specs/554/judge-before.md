# #554 build-4 · Count what crosses, before tuning

Every reading here is the assembled job as build-1 to build-3 left it, with the one kiln fix below. The rules are
not tuned. The review reruns the sweep on the tuned code with the same command.

## Commands

- The sweep and its report (the review's command, text; `--json` for `judge --compare`):
  `cargo run --release -p sansfiat -- sweep --judge` (run from `engine/`; 256 s on 4 cores). Saved as
  `judge-before-sweep.txt`; the per-map table is `judge-before-maps.md`.
- The hand-counted trade judge: `cargo test -p engine --test judge_trade`.
- Parity: `relay/specs/554/digests.sh BINARY [--no-trade]`, the spec 340 digest set (7 maps × AI, `--lead`, `--state`
  at turn 400). Saved as `parity.txt`.
- Bench: `sansfiat bench --size large 8 --after 50` (and `--no-trade`, added this step). Saved as `bench.txt`.
- The replay for build-5 (a 220-turn saved game, 4 KB, `small2-kiln.json`):
  `sansfiat run --size small --seed 2 --turns 220 --save relay/specs/554/small2-kiln.json --no-events`, read back with
  `sansfiat digest --game relay/specs/554/small2-kiln.json` (prints `220 785f914e4da20f74`) or
  `sansfiat inspect relay/specs/554/small2-kiln.json '#ID' --turn N`. Clan 278, the clan build-2's notes name, holds no
  route at turn 220 in this game, so build-5 needs `--turns` or a different clan to watch a route.

## Counts

Definitions (`engine/core/src/judge_trade.rs`):

- **Trade (denominator)**: a clearing row with any absolute net above `MOVED` (1e-9), the existing definition.
- **Crossing (numerator)**: a row whose sold salt or obsidian (positive sold amount) traced, through its lots' last
  market (`exchange::crossed`), to a market other than this one, by more than `MOVED`. Each row is one owner at one
  market, so each seller counts once per clearing. First sales, lots last sold here and unsold returns trace to
  nothing and count zero.
- **Ware sellers**: rows that sold salt or obsidian over `MOVED`. **Volume sold**: that salt and obsidian. **Cross
  volume**: the part of it that traced elsewhere (no threshold, so the total can include sub-`MOVED` traces).
- Shares are pooled by summing counts over every map before dividing. A zero denominator shows as `0/0 = n/a`.

Pooled over the seven retro maps, watch = +1…+200, at = +200 itself:

| | trade on | trade off (control) |
|---|---:|---:|
| crossing over the watch | 13,327 / 348,934 = **3.82%** | 1,439 / 335,053 = 0.43% |
| crossing at +200 | 55 / 1,795 = **3.06%** | 1 / 1,708 = 0.06% |
| ware sellers, watch (at +200) | 59,535 (280) | 36,666 (161) |
| volume sold, crossing | 109,897.4, 9,551.8 | 89,607.4, 2,852.9 |

The larger pooled share is the watch's, 3.82%; the share at +200 is 3.06% on 1,795 trades.

Hand-counted fixture (`core/tests/judge_trade.rs`, four tests pass): one clearing with food-only trades, a seller
whose lots last sold here, a seller whose sold salt traced elsewhere, a first sale, an obsidian seller traced by 1e-12
(under `MOVED`), a buyer and an empty row gives trades 6, ware sellers 4, crossing 1, volume 4.5, cross volume 0.5.
A second clearing at the same market adds 1, 1, 1, 0.5, 0.5. Both together: 7, 5, 2, 5.0, 1.0.

### Per map

Each map's run beside its no-trade control. Steps are `judge_goods`' mean steps from a store to its nearest source at +200.

| map | side | salt steps +200 | obsidian steps +200 | crossing over watch | crossing at +200 | starving / clan-turns | clans joined | routes begun | cuts | Standing +200 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| small 2 | trade | 2.64 | 1.23 | 1114/34036 = 3.27% | 2/176 = 1.14% | 2563/35335 | 110 | 855 | 2 | 0.444 |
| small 2 | no trade | 2.14 | 2.55 | 176/33606 = 0.52% | 0/181 = 0.00% | 1992/35953 | 108 | 0 | 0 | 0.353 |
| small 3 | trade | 2.65 | 3.75 | 355/18332 = 1.94% | 4/97 = 4.12% | 1095/21178 | 59 | 147 | 2 | 0.596 |
| small 3 | no trade | 2.83 | 3.05 | 89/17997 = 0.49% | 0/102 = 0.00% | 922/21274 | 64 | 0 | 0 | 0.648 |
| small 6 | trade | 3.03 | 3.38 | 668/25729 = 2.60% | 0/130 = 0.00% | 1884/27318 | 91 | 529 | 4 | 0.289 |
| small 6 | no trade | 3.24 | 3.23 | 230/25052 = 0.92% | 0/133 = 0.00% | 1758/27295 | 69 | 0 | 0 | 0.309 |
| small 9 | trade | 3.38 | 3.12 | 1093/28725 = 3.81% | 5/154 = 3.25% | 2075/30355 | 92 | 752 | 3 | 0.350 |
| small 9 | no trade | 3.03 | 3.45 | 135/29290 = 0.46% | 0/141 = 0.00% | 1446/31897 | 90 | 0 | 0 | 0.316 |
| medium 8 | trade | 3.07 | 3.76 | 1607/58618 = 2.74% | 18/305 = 5.90% | 4407/78325 | 58 | 1185 | 1 | 0.170 |
| medium 8 | no trade | 2.60 | 3.15 | 98/57095 = 0.17% | 0/291 = 0.00% | 2996/80273 | 60 | 0 | 0 | 0.210 |
| medium 9 | trade | 3.87 | 3.11 | 977/42045 = 2.32% | 5/216 = 2.31% | 2728/58165 | 74 | 267 | 0 | 0.194 |
| medium 9 | no trade | 2.88 | 2.64 | 105/39451 = 0.27% | 0/192 = 0.00% | 2594/56956 | 42 | 0 | 0 | 0.180 |
| large 8 | trade | 4.96 | 4.10 | 7513/141449 = 5.31% | 21/717 = 2.93% | 15248/229728 | 125 | 6380 | 1 | 0.085 |
| large 8 | no trade | 4.33 | 4.28 | 606/132562 = 0.46% | 1/668 = 0.15% | 8241/227112 | 159 | 0 | 0 | 0.085 |

Equal-map means over the seven maps at +200: salt **3.37 against 3.01** (farther on 5 of 7 maps: small 2, 9,
medium 8, 9, large 8; nearer on small 3 and 6). Obsidian **3.21 against 3.19**, which is flat (farther on 4 of 7:
small 3 and 6, medium 8 and 9; nearer on small 2, 9 and large 8).

## Routes (`sweep_routes.rs`, the trade-off control)

Totals over the seven maps, trade on against off:

- Trading clans over the watch: 2,513; true full-time traders (every working day to trade) at any turn: **0** on
  every map. Clans walking a route at +200: 43.
- Routes begun: 10,115 (7 after a cut, 2,289 switches). Ended: 13 cut, 2 rival host, 0 market gone, 377 festival
  changed, 7,280 no longer paying. Closed spells 9,888 (12,342 turns, longest 55); 227 open at +200 (censored).
- Route-turns (a route whose clan gave it days that turn): 12,875; offering nothing 3,333; returning stock unsold 9,069;
  gaining food 5,194. Realised food **−1,007.5 over 21,386 route-days, −0.047 a day**. The realised figure is what a
  trip bought less what it sold, at its festival's prices (`trading::record`); a negative total is a reading for
  the glaze, not a sign error.
- Stores holding salt or obsidian at +200: 929 with trade on, 821 off. Civ stores: salt 1 and obsidian 11 off; salt 1
  and obsidian 11 on. Camps carrying obsidian in the pack during the watch: 7 with trade, 6 off. Armies ever armed: 15
  with trade, 11 off. Foreign-market army-turns over the watch: 63 with trade, 56 off.
- Starving clan-turns: 30,000 of 480,404 (6.24%) with trade, 19,949 of 480,760 (4.15%) off. Clans joined: 609 against
  592. People at the end: 11,038 against 10,950. Capitals fallen: 4 against 3. Standing at +200 (mean of the civs'
  top): 0.304 against 0.300.
- Historic AC3 readings, quoted not targets: main had 2 civ stores, 7 armies and 21 army-turns in 1,400. This sweep's
  no-trade control holds 12 civ store-goods at +200, 11 armies armed and 56 foreign army-turns over the watch. The
  measures differ (per-store counts, the watch, not 1,400 army-turns), so these are shown beside each other, not as a
  test.

Small 2 (one run, the diagnostic): 855 routes begun, 519 no longer paying, 31 festival changes, 2 cuts,
303 switches, 2,563 starving of 35,335 clan-turns. These are the numbers build-2's smoke recorded.

Not recorded: examples of hunger and far-market lean (the page and the glaze need them, and clan 278 holds no
route at turn 220 in the saved game); the per-spell lifetime distribution (only the closed count, total and longest).

## Parity and health

Digests (`parity.txt`, the spec 340 set at turn 400, 21 runs per binary):

- Build-1's refactor-only commit `7d7ab80` against `263a1d2` (main): **21 of 21 equal**, AI, `--lead` and `--state`.
- HEAD with `--no-trade` against `263a1d2`: **21 of 21 equal**, so the no-trade world is main's world.
- HEAD with trading on differs from main on all 21, as the trade rule says it should. After the lazy route search
  below, the trade-on digests are unchanged (checked against the digests taken before that change).

Sweep health, separate from parity: panics 0, digest mismatches 0 (the army runs read twice), pre-games by centres 7 of 7.

## Bench (large 8, `--after 50`, release, 4 cores, five alternating runs)

- Main (`263a1d2`): median **25.59 ms a turn** (25.51 to 25.73).
- HEAD: median **32.85 ms a turn** (32.79 to 32.89), +28%. **Not within 5%.**
- HEAD with `--no-trade`: 25.76 to 25.83 ms, so the cost is the trade step, not the other build-1 to build-3 changes.

Cause, measured with temporary timers in `trading::go` (reverted; the timers were not committed): over the watch, the
per-festival route search (`trading::near`) took about 2.5 ms a turn, the walk to each chosen route (`take`) about
1.1 ms, `choose` about 0.7 ms, and `broken` nothing. The rest of the 7 ms is the clearing's repeat rounds and the
visitors' rows. The route search runs for every festival each turn because every clan weighs its routes each turn
(the rule, `TRADING`), and a route takes a walk each turn it is kept.

Fix made: `trading::go` searches a festival only when a clan there holds a route or weighs one this turn (`weighs`,
shared with `choose`). The output is unchanged. It saves about 0.3 ms a turn (33.0 → 32.7 in three runs after it), so
the target is still missed. The rest needs a rule decision, not a smaller fix: cache a festival's reach while its land
holds, or weigh routes less often. That choice belongs to build-5 or the owner, so it is recorded, not made.

## Replay and checks

- The build-5 replay and its invocation: above (`small2-kiln.json`).
- `engine/check.sh` ran once on the finished change: rules, fmt, clippy, all 616 Rust tests, build-web, cross-build,
  `check.mjs`, `check-map.mjs` and the atlas check passed in one run. Its last step, `www/play/all.mjs` (286 s), was
  cut at the ten-minute limit, so it was run on its own afterwards and passed (every touch point `pass`).
