# build-4 · Canvas · Take, defend, or hold for a second turn

The easels provide the four-way judge and current main's `judge-main.json` / `control.md`,
the rule and stage proofs (`rule.md`), and the UI and inspect (`views.md`). Before changing
the planner, run the release `sweep --judge --json` into `relay/specs/547/judge-rule.json`.
It measures the old planner under the new rule. The operator on both rule and final sweeps
is the historical Reach policy, including its timing. You may change the easels to make
the mechanic play and read well. Keep the agreed rules and the comparisons intact.

## The planner's choices

Both watched AI and planner-led `script::Auto` enter `units::ai::plan_with`. Make the
new decisions through its normal order callback so the led player logs and replays them.
Put clan selection and defence in `units/ai_clans.rs` alongside the existing 631-line
`ai.rs`. Every numeric rule belongs in `data/units.rs` with its reason. The method,
weights, force size and priorities are yours to find by playing.

Consider the people at a home (possibly several clans), allegiance, the walk there, the
second turn of occupation, food, hostile camps and what the army leaves exposed. A freed
clan can be retaken by any civ with a sole camp there. Zones alone do not save it. Look at
the priorities ahead of today's `raid`: an otherwise good choice can be pre-empted by
feeding, defence, a capital attack or pillaging. `muster` counts a single camp today.
Account for the whole force if the plan uses more than one. Land expansion may still
serve supply. Change the AI's use of an existing order when warranted; the rules of the
order, combat and capital loss are out of scope. Note actual choices on the army and
exercise predictable choices with short tests.

## What proves it

- Use the seven retro maps and all 21 civs. Compare the final planner against the old
  planner under identical rules and against idle and Reach. Examine individual cases
  while iterating. Finish with `sweep --judge --json --floor` into
  `relay/specs/547/judge-piece.json` and `judge --compare` against main and the
  rule-only run. Report which changes clear the available floor. Aggregate results can
  hide a civ losing its capital on the way to its first clan.
- In `relay/specs/547/evidence.md` give matched main/rule/final Standing and place
  (Reach, planner, idle and watched at each run's own end), mean shares and planner
  ahead-of-idle/Reach counts; watched and led doubt, early ends, motion by cause, and
  health. Include the three Red maps and medium 8's rival combat takes and claimed tiles
  lost. The M5 figures in the issue are historical watched-at-horizon comparisons.
  `probes.md` gives the actual current-main calibration. Compare final with main for
  the piece and with rule-only for the planner; the rule is not the only thing that
  changes between main and final.
- Show real decisions to **take and defend**. Record pre-order turn, available targets,
  people and danger at the homes, army/target ids, orders or an intentional stay, and
  what happened to allegiance and Standing. Compare the same opening/initial position
  under the rule-only planner where practical. If natural play gives few threats, lead a
  retro civ and march a rival onto an AI clan's approach; the defender plays its ordinary
  planner. A scripted threat on a real map is reproducible. A note claiming to defend
  without an order or a hold that protects people is insufficient. Report a missed
  defence with its cost if that is the outcome.
- On the page, lead Red on small 2 and play the mechanic through the controls. The
  rule-only opening in `probes.md` wins an unaligned clan and frees and takes Gold's
  clan in seven turns. Adapt the orders to the final rivals. Inspect the clan and the
  responding army, capture the panel and feed, save the game and run `sansfiat judge FILE`.
  Put the turns, actual orders, shots and judgement in `evidence.md`. The stage proves
  the transitions; the real page game judges whether the player can tell what to do.
- Read the resulting game, including the gaps. No minimum win share, flow of clans or
  doubt delta is a gate. Keep health at seven pre-games by centres, no panics and no
  digest mismatches. If the planner moves the digest, bump the save version and its pins.
  Run `engine/check.sh` once on the final engine.
