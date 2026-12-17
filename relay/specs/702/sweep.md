# Sweep, once (supporting evidence only): `sansfiat sweep --judge`, this branch vs `origin/relay/702-base`

Full output: `sweep.txt` (this piece), `sweep_base.txt` (base). 7 retro maps, every civ on the AI.

| reading | base | this piece |
|---|---|---|
| top Standing at +200 | 0.257 | 0.170 |
| aligned Standing at +200 (all civs summed) | 0.405 | 0.237 |
| led by the planner, mean end Standing / idle | see sweep_base.txt | 0.0756 / 0.0357, gain +0.040, ahead of idle in 13 of 21 |
| led civ won (planner / idle) | 6 / 1 | 6 / 2 |
| ends before the limit (planner) | 8 of 21 | 6 of 21 |
| warriors starved | 124 | 228 |
| armies surrendered | 0 | 1 |
| digests differ / panics | 0 / none | 0 / none |

Aligned Standing falls because land no longer aligns a clan: people are counted only once an army has won their clan. The
planner's armies win clans (21 clans freed and 51 joined by army on small seed 2 in 450 turns). More warriors starve (228
vs 124): armies march to clan homes beyond their line as parties, a cost the next piece may tune (`PLAN.party`, the
`clan_target` reach). The led-games block now prints, per civ, the planner's run beside the AI's Standing and place, the
idle run and the Reach player's run: e.g. small seed 2 Red: planner 0.201 #2, AI 0.460 #1, idle 0.169 #2, reach 0.313 #1.
Capitals fall within a few turns of the pick in several idle runs on both branches (base too): a pre-existing reading.
