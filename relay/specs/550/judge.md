# #550 judge

## The merge verdict: better

The final sweeps, on 58ec31a and on main (517050f, with `--floor`), 331 s for the branch. Everything under "build-3's sweep"
below is the engine before the review's fix.

| Score | Main | Branch | Change | Floor |
|---|---|---|---|---|
| Standing: civs' share of people at +200 | 0.3293 | 0.3415 | +0.0122 | 0.0094 |
| Standing: leader's share at +200 | 0.1717 | 0.1688 | -0.0029 | 0.0006 |
| Doubt: lead changes | 8 | 8 | 0 | 0 |
| Doubt: swings | 13 | 23 | +10 | 0 |
| Doubt: spread at +200 | 0.1274 | 0.1201 | -0.0073 | 0.0098 |
| Decisions: AI orders in 100 turns | 80.3 | 88.3 | +8.0 | 10.6 |
| Motion: clans changing hands | 181 | 302 | +121 | 3 |
| Motion: people changing hands | 1034 | 1524 | +490 | 93 |
| Motion: land changing hands | 899 | 1090 | +191 | 162 |
| Health: panics, digest mismatches | 0, 0 | 0, 0 | 0 | 0 |
| Armies: camps lost | 1 | 12 | +11 | 2 |

The floor is one null run, so a floor of 0 is a weak one.

**The question** (branch, against its own no-herds control):

| | Mean | s.e. | Gaining |
|---|---|---|---|
| Grass civs, mean Standing over +101 to +200 | +0.0123 | 0.0039 | 9 of 12 |
| Grass civs, Standing at +200 | +0.0061 | 0.0074 | 7 of 12 |
| Other civs, +101 to +200 | +0.0004 | 0.0087 | 5 of 9 |

The gain holds over the window build-3 set as the measure. At +200 alone it is inside its error: civ 455 loses 0.059 there
after gaining over the window. Grass civs gain on every map. Animals are 18% and 21% of civs 590's and 592's food.
Herders hold 0.66 tiles a person and reach 1.31 steps; farmers 0.23 and 0.60.
Starving is 1.09 times the control; medium 8 is 2.12 (2.6% against 1.2%), where herders are 24 of the 2,054 starving clan-turns.
A led civ beats the idle one by 0.042 of Standing over 21 led games (16 ahead), and in both of QA's.

# build-3's sweep

One run: `engine/target/release/sansfiat sweep --judge --json`, seven retro maps, every civ on the AI, 331 s.
The JSON was written to `/tmp/judge.json` (not committed). Each map is played with herds on, and again with
`Config.herds` off (the no-herds control). Pairs are matched by map, seed and civ ID. Each civ's Standing is
read at +200 (terminal) and as the mean over +101 to +200 (window). Standard errors are the population
standard deviation over the civs ÷ √n, as `probe-read.py` takes them. Nothing here is tuned.

## Bounds

| Bound | Reading | Holds |
|---|---|---|
| Grass civs' mean window gain above its standard error | +0.0117, s.e. 0.0043 | yes |
| More than half of the grass civs gain | 9 of 12 | yes |
| Herders' reach above farmers' | 1.27 steps against 0.59 | yes |
| No panic, no digest mismatch | 0 panics, 0 digest mismatches | yes |

All four hold. The window gain is the support for AC4 ("civs on grass gain Standing against the no-herds
control"). Terminal gain is weaker: +0.0102, s.e. 0.0049, 7 of 12 gaining.

## The grass civs' line

- **Grass civs** (farming share under 0.1 at +200 in the no-herds control): 12 of 21.
- **Window gain** (mean Standing over +101 to +200, herds on less off): mean **+0.0117**, s.e. **0.0043**, **9 of 12** gain.
- **Terminal gain** (Standing at +200): mean **+0.0102**, s.e. **0.0049**, 7 of 12 gain.
- **The rest** (9 civs that farm at +200 in the control): window **+0.0008** (s.e. 0.0084, 5 of 9 gaining); terminal **+0.0028** (s.e. 0.0090, 4 of 9 gaining).
- Probe (`probe.md`, `m3`, retro): **+0.016 (s.e. 0.006), 9 of 12**. Same civs and same count; the mean is 0.004 lower, inside the probe's s.e.

## Per civ

Control share is the farming share at +200 with herds off. "Run" and "ctl" are Standing at +200. The last two
columns are `probe.md`'s on and off values.

| Map (seed, pick) | Civ | Grass | Control share | Herding clans at +200 | Animals at +200 | Animal share of food | Gain window | Gain +200 | Run +200 | Ctl +200 | Probe on | Probe off |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| small (2, 281) | 453 | G | 0.084 | 5 | 40.4 | 0.009 | +0.0111 | +0.0068 | 0.312 | 0.305 | 0.337 | 0.305 |
| small (2, 281) | 454 | G | 0.096 | 4 | 35.4 | 0.008 | +0.0100 | −0.0076 | 0.276 | 0.284 | 0.239 | 0.284 |
| small (2, 281) | 455 | G | 0.000 | 11 | 104.7 | 0.134 | +0.0061 | +0.0117 | 0.070 | 0.059 | 0.082 | 0.059 |
| small (3, 179) | 174 | G | 0.044 | 5 | 36.2 | 0.044 | −0.0042 | −0.0056 | 0.175 | 0.181 | 0.174 | 0.181 |
| small (3, 179) | 175 | G | 0.038 | 6 | 58.7 | 0.115 | +0.0255 | +0.0245 | 0.114 | 0.089 | 0.126 | 0.089 |
| small (3, 179) | 176 | G | 0.000 | 0 | 0.0 | 0.026 | +0.0000 | +0.0000 | 0.000 | 0.000 | 0.000 | 0.000 |
| small (6, 250) | 410 | | 0.117 | 7 | 71.8 | 0.059 | +0.0037 | −0.0064 | 0.158 | 0.164 | 0.173 | 0.164 |
| small (6, 250) | 411 | G | 0.026 | 5 | 41.6 | 0.070 | −0.0129 | −0.0138 | 0.086 | 0.100 | 0.101 | 0.100 |
| small (6, 250) | 412 | | 0.153 | 7 | 70.5 | 0.038 | +0.0359 | +0.0333 | 0.216 | 0.183 | 0.167 | 0.183 |
| small (9, 249) | 347 | G | 0.000 | 10 | 115.4 | 0.099 | +0.0458 | +0.0497 | 0.128 | 0.078 | 0.004 | 0.078 |
| small (9, 249) | 348 | | 0.157 | 6 | 43.8 | 0.055 | +0.0371 | +0.0394 | 0.114 | 0.075 | 0.120 | 0.075 |
| small (9, 249) | 349 | | 0.107 | 7 | 78.7 | 0.050 | +0.0019 | +0.0281 | 0.178 | 0.150 | 0.213 | 0.150 |
| medium (8, 280) | 744 | | 0.126 | 2 | 25.4 | 0.009 | +0.0009 | −0.0012 | 0.116 | 0.117 | 0.106 | 0.117 |
| medium (8, 280) | 745 | G | 0.060 | 6 | 85.7 | 0.088 | +0.0247 | +0.0249 | 0.063 | 0.038 | 0.038 | 0.038 |
| medium (8, 280) | 746 | | 0.179 | 0 | 0.0 | 0.001 | −0.0016 | −0.0016 | 0.068 | 0.069 | 0.070 | 0.069 |
| medium (9, 294) | 590 | G | 0.000 | 14 | 148.1 | 0.189 | +0.0191 | +0.0206 | 0.077 | 0.057 | 0.087 | 0.057 |
| medium (9, 294) | 591 | | 0.185 | 4 | 53.6 | 0.030 | −0.0078 | +0.0012 | 0.117 | 0.116 | 0.098 | 0.116 |
| medium (9, 294) | 592 | G | 0.000 | 9 | 107.3 | 0.187 | +0.0091 | +0.0111 | 0.050 | 0.039 | 0.058 | 0.039 |
| large (8, 309) | 1599 | | 0.107 | 2 | 17.7 | 0.004 | −0.0094 | −0.0133 | 0.038 | 0.051 | 0.034 | 0.051 |
| large (8, 309) | 1600 | | 0.128 | 6 | 57.6 | 0.008 | −0.0539 | −0.0540 | 0.096 | 0.150 | 0.069 | 0.150 |
| large (8, 309) | 1601 | G | 0.000 | 0 | 0.0 | 0.023 | +0.0058 | +0.0000 | 0.000 | 0.000 | 0.038 | 0.000 |

Civs 590 and 592 get 0.189 and 0.187 of their food from animals (probe: 0.19 and 0.20), and farm 0.000 at +200 in the control.

Discrepancies at the terminal Standing: most civs sit within about 0.03 of the probe's on values. Four are larger:
civ 347 (0.128 against 0.004; the probe's note says it recovers under `g18`, at 0.146), civ 1601 (0.000 against 0.038), civ 412 (0.216 against 0.167)
and civ 1600 (0.096 against 0.069). Each is one draw, and I have not separated the cause. The build-2 larder decision
(a clan moving on or a daughter looking for a site scores the larder, not the whole store) is the likely candidate.

## Control reproduces the probe

Herds off is main's economy. Its terminal Standing for each of the 21 civs is within **0.0004** of `probe.md`'s "off" column (mean difference +0.0000).

## Herders, farmers and gatherers

Pooled before division over the seven maps, from the totals (unaligned clans included).

| Kind | Clans at +200 | Tiles a person | Reach (steps, mean over clans) | Probe |
|---|---|---|---|---|
| Herders | 121 | 0.66 | 1.27 | 0.71 tiles; reach 1.27 |
| Farmers | 293 | 0.23 | 0.59 | 0.23 tiles; reach 0.60 |
| Gatherers | 1471 | 0.50 | 0.96 | |

By map (tiles a person; reach, steps):

| Map | Herders | Farmers | Gatherers |
|---|---|---|---|
| small 2 | 0.60; 1.10 | 0.13; 0.53 | 0.40; 0.77 |
| small 3 | 0.67; 1.15 | 0.30; 0.69 | 0.61; 1.10 |
| small 6 | 0.64; 1.20 | 0.32; 0.83 | 0.70; 1.23 |
| small 9 | 0.63; 1.35 | 0.25; 0.77 | 0.44; 0.89 |
| medium 8 | 0.53; 1.13 | 0.24; 0.64 | 0.50; 0.98 |
| medium 9 | 0.79; 1.52 | 0.21; 0.58 | 0.77; 1.19 |
| large 8 | 0.70; 1.20 | 0.22; 0.47 | 0.44; 0.89 |

Herders hold more land a person and reach further than farmers on every map.

## Animals' share of food, and festival-turns

Share of food harvested from the pick to +200, pooled over the aligned civs of each map. The all-maps figure
is 0.0325 for civ rows. Including unaligned clans, the all-maps share is 0.0094, as the total includes gatherers.

| Map | Civs' animal share | Festival-turns with animals traded |
|---|---|---|
| small 2 | 0.016 | 937 |
| small 3 | 0.071 | 954 |
| small 6 | 0.051 | 1256 |
| small 9 | 0.062 | 1197 |
| medium 8 | 0.022 | 1090 |
| medium 9 | 0.108 | 1466 |
| large 8 | 0.009 | 1618 |
| **All** | **0.033** | **8518** |

Animals traded on every map. The probe has no festival-turn figure.

## Starving

Starving clan-turns over clan-turns, herds on against the no-herds control.

| | Starving | Clan-turns | Rate |
|---|---|---|---|
| Herders | 550 | 25,968 | 2.1% |
| Other clans | 17,172 | 449,909 | 3.8% |
| Control | 15,669 | 466,420 | 3.4% |

- **Overall ratio** (herds on ÷ control): **1.11**. Probe: 1.05 on the retro maps.
- **Worst map**: medium 8, 2.12 (run 2.6% against control 1.2%). The others are between 0.87 and 1.18.

## Farming civs' gain against no fields

Herds on, the fields group (`fields_vs_control`): 8 of 21 civs farm at +200 (share 0.1 or more).
Their terminal gain against no fields is **+0.052**, with 6 of the 8 gaining. The other 13 civs
gain −0.010. Farming over others is +0.063. Aligned Standing at +200 rises +0.040.

Probe: farmers gain +0.022 with herds on (main +0.029). This does not match. The probe's farmer
classification probably differs from the sweep's, since the sweep classifies on the herds-on share.
I haven't resolved the difference; it is flagged for the review.

## Health

- Panics: 0.
- Digest mismatches: 0.
- `pregame_by_centres`: 7 of 7 maps. The same count is in `relay/specs/151/judge.md`, so this is main's value and not new.

## Not run

Only `--json` was run. The text view (`print_herds`) compiles and passes clippy, but I haven't read its output.
