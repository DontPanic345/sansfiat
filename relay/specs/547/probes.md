# What spec-review ran

The engine on relay/547 matches main at fe5fe53. The historical Reach games in
`relay/retro/m5/game/play/` predate #546. All percentages below are Standing.

## The control

Lead Red, with a fresh game file per run. For example, from the repository root on the runner:

```sh
(cd engine && cargo build --release -p sansfiat)
python relay/retro/m5/game/reach.py /tmp/reach-6.json 6 small 1 200
engine/target/release/sansfiat judge /tmp/reach-6.json --json
```

The other two arguments sets are `2 small 1 200` and `8 medium 1 250`. Judge the saved game,
as the first line printed by the Python script can describe the turn before the last End turn.

| Map | M5 Reach / watched at Reach's horizon | Current main Reach / watched at Reach's horizon | Current main Reach rank / lead changes | Current main if only the latest view is read |
|---|---|---|---|---|
| small 2 | 89.5 / 33.8 | 89.02 / 36.96 | 1 / 0 | 90.92 |
| small 6 | 51.7 / 26.7 | 49.97 / 24.83 | 1 / 6 | 57.55 |
| medium 8 | 51.9 / 16.3 | 51.93 / 15.53 | 1 / 0 | 55.42 |

The session ran the script's selections against live CLI views. To measure the last column,
it read only the output of End turn for the next decision. The difference starts at the second
claim on small 2. The script searches the **whole previous call**. That call prints its initial
view, a view after each accepted order, and the view after End turn. The first claim on offer
can therefore be last turn's claim, even when it was already sent. The first legal reinforcement
anywhere in the batch takes precedence over any new-army offer. Even the guard count is the
first positive guard line, rounded to one decimal by the view. A stale order can be refused.
On all three maps the original player raises five warriors. The latest-view player raises four.

Use the original script's logs as an oracle for the build-1 port. The hash below is SHA-256
of the UTF-8 bytes of Python `json.dumps(save["log"], sort_keys=True, separators=(",", ":"))`,
with no trailing newline. This includes the pick and End turns. The log records accepted actions.

| Map | Accepted raises / claims | Refusals | Log SHA-256 |
|---|---:|---:|---|
| small 2 | 5 / 198 | 2 | ef4ec5a03b2a4e5d68a5e257156315b6e31087c6fb67fd68c9a6538466ea7055 |
| small 6 | 5 / 106 | 4 | a166a49c57c7e3b04b73bb1ef88e1250a3cef4076b316b4298b8f233c335c5df |
| medium 8 | 5 / 250 | 0 | 8b6eb704a42d785cbc109d8562cbbedf16dc2aeaf833bf8ae973ffb4921c94ee |

The watched column needs its own end. The small 6 Reach game lasts 200 turns. Judging it
through +35 gives watched Red **23.74%, first, conquest +35**. The same watched world at +200
gives 24.83%. The planner-led Red falls at +10 with 0%, idle Red at +4 with 0%.
`sweep_led::led_run` already stops each led game at its end. The watched world plays on for
the +200 readings. Use its `standing[over.turn]` for the four-way row.

The latest seven-map sweep with main's rules is #546's `judge-wear.json.gz`. Watched lead
changes are 9, spread at +200 is 0.2172, the planner beats its idle self on 13/21 civs, and
all seven pre-games reach centres. The historical 14, 0.2609 and 15/21 belong to an earlier
engine. The Reach game on medium 8 still has zero rival fight tiles taken and zero claimed
tiles lost through capture.

## Two stage pictures

These readings use a scratch copy of main with the founding-only land call, home-only army
alignment after claim, Standing from allegiance and units, and the freed clan's existing
leanings retained. The old planner, pathing, food and combat run normally. For the fixtures
use `StageTest` and `Run` (AI off). Only the observations below are needed as holds.

Both are radius 7 with plains inside a sea rim, capital clan size 12, each capital store 60
grain, and food 40 of each of the five foods on the capitals and added clan homes. Each added
clan starts with six people holding its home tile. Packs start full. Coordinates are axial.

1. **Take and keep.** Red capital (−4,0), Blue (4,0). Red's eight warriors start on (−2,0).
   N (−1,0) and P (−2,1) are unaligned. R (0,0) is Blue's. Before T1 Red claims
   (−3,0), (−2,0), P, and moves to N. Before T2 it orders the march to R. End after T3.
   Assert Red really holds P, the clan at P remains unaligned, and the army stands where named.

   | Completed turn | Army | N | R | Red Standing |
   |---|---|---|---|---:|
   | T1 | N | Red | Blue | 50.95% |
   | T2 | R | Red | unaligned, freed by Red | 50.05% |
   | T3 | R | Red | Red | 62.13% |

   A T1 Standing hold between 50% and 52% distinguishes the measured share from including
   P or omitting Red's soldiers. Read the actual score through a stage fact. A separate quick
   test can compare the numerator and denominator exactly before and after a raise.
2. **Nobody wins.** Keep those two capitals, add Gold at (0,4). An unaligned clan lives at X
   (0,0) and another at S (0,2). Start both Red's and Blue's armies of eight at X and Gold's
   scout at S with 20 grain. Give no orders. At T1 the armies at X have 6.40 and 6.24 people,
   at T2 5.152 and 4.704. Both still stand at X even though combat assigns a holder. The scout
   still stands at S. Both clans survive unaligned on both turns. End here. A retreat or an
   order to walk away from a lost combat tile is unnecessary for this proof.

## Small 2 with the rule

With the scratch rules above and main's planner, lead Red (453) at the ordinary small 2 pick.
Raise one warrior at capital 166. Before the first End turn send
`{"type":"move","unit":459,"to":155}`. Give no further orders through +7.

| Completed turn | Army tile | What to inspect |
|---|---:|---|
| +4 | 228 | Clan 189, 6.52 people, becomes Red's. |
| +5 | 179 | The army leaves 228. |
| +6 | 155 | Gold's clan 29, 6.87 people, becomes unaligned under Red's army. Gold also frees Red's clan 472 at 286. |
| +7 | 155 | Red wins 29. Gold wins 472. |

The short play witnesses both an attack and the cost of sending the army out. A march from
166 to the nearest neutral home (300) wins clan 10 at +2 but does not by itself show the
two-turn capture. Use the longer march for the UI and inspect checks. The canvas changes
rivals' orders, so record the encounter actually played on its final planner.
