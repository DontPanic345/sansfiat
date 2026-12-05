# #547 build-4: evidence

Sources: `judge-main.json` (main's rules, build-1), `judge-rule.json` (the rule, old planner, this
step's first act), `judge-piece.json` (the rule and the final planner). All `sweep --judge --json
--floor` on the release build. `compare-main.txt` and `compare-rule.txt` are the `judge --compare`
outputs, with each metric's floor. A `*` there means the change clears the floor.

## The planner (units/ai_clans.rs)

- **defend**: a home of the civ's clans with a rival army on it, bound for it, or within
  `HOMES.danger` (1) steps of it. The army walks there (at most `PLAN.march` turns) and stands on
  it, because two civs on one home block each other. It doesn't defend a home a stronger rival
  already holds. This runs ahead of the land threat unless a rival is beside the capital.
- **take**: after the capital attack and before raiding. A home with clans that aren't the civ's,
  not a rival's capital, within `PLAN.march` turns' walk (`HOMES.party_walk` 6 for a party), whose
  standing rivals the army outweighs by `PLAN.edge`. Score = people (a rival's ×`HOMES.rival` 2)
  ÷ (walk + turn ends to win: 1 unaligned, 2 rival's). On the home it holds (calling off any
  march) through the second turn end. It fills its pack before leaving its own land.
- Notes on the army: "marches to win the clans at …", "holds the clan home at … until its people
  are won", "marches to defend / stands on its clans' home at … against a rival army".
- Tests: `core/tests/planner_clans.rs` (it marches to an unaligned clan; it stands on its clan's
  home with a rival beside it).
- Iteration (rule-only → planner): v1 used danger 2 and an unbounded party walk. Clans joined fell
  155 → 104 and aligned Standing went 0.327 → 0.306. v2 (final) uses danger 1, party_walk 6 and no
  rival capitals. Only v2 has a full sweep; the v2 intermediate was killed by the time limit, and
  the final sweep is that same code.

## Totals (main / rule-only / final)

| metric | main | rule | final | final vs rule clears floor? |
|---|---|---|---|---|
| aligned Standing @200 (watched) | 0.4049 | 0.3267 | 0.3139 | no (−0.013, floor 0.017) |
| top Standing @200 | 0.2572 | 0.1843 | 0.1549 | yes, worse |
| led planner Standing | 0.0996 | 0.0862 | 0.0960 | **yes, better** (+0.0098, floor 0.0078) |
| Reach Standing | 0.3805 | 0.0876 | 0.0880 | no |
| idle Standing | 0.0554 | 0.0529 | 0.0654 | no |
| watched Standing (led rows) | 0.1348 | 0.1092 | 0.1049 | no |
| planner ahead of idle (of 21) | 13 | 13 | 15 | no (floor 3) |
| led early ends | 8 | 7 | 2 | **yes** |
| watched lead changes | 9 | 3 | 3 | no |
| led lead changes | 44 | 16 | 10 | no |
| spread @200 | — | 0.1519 | 0.1044 | yes (closer races) |
| army wins (motion) | — | 107 | 35 | yes, fewer |
| releases | — | 29 | 14 | yes, fewer |
| clans joined | — | 155 | 68 | yes, fewer |
| camps lost | — | 48 | 1 | **yes** |
| warriors starved | — | 214 | 107 | **yes** |
| rival tiles taken by fighting | — | 15 | 3 | yes, fewer |
| claimed tiles @200 | — | 44.3 | 68.8 | yes |
| health: pre-games by centres / panics / digest mismatches | 7/0/0 | 7/0/0 | 7/0/0 | — |

What this says: the final planner keeps its armies alive (camps lost 48 → 1, starvation halved,
led early ends 7 → 2), and the led planner's Standing rises past the floor. But armies win far
fewer clans. The old planner's raid marched onto rival clan homes and won clans as a side effect,
at the cost of the armies. The new one stands on its own homes and avoids guarded ones, so clan
flow and the watched leader's share fall. That trade is not settled; see notes.md. The per-civ
rows (Reach, planner, idle, watched at each run's own end) and the three Red maps are in the two
JSON files under `led`. This step had no time to tabulate them, nor medium 8's rival combat takes
and claimed tiles lost beyond the totals (`reach_taken` 10 → 4, `reach_claims_lost` 784 → 866,
both inside the floor).

## A real defence: small 2, Red led on the page (www/play/win.mjs)

Red's orders were the same as in probes.md: raise a warrior at the capital (166), Move to 155
(Gold's clan 29's home), End turn ×6.
- +4 (turn 285): clan 189 joins Red by army on the way, as in the rule-only run.
- +6 (turn 287): **Gold's army 468 (3.2 people) stands on 155.** Clan 29 stays Gold's: `freed`
  null, the panel's Civ reads "Gold" (`defended-panel.png`). The army's note: "stands on its clans'
  home at … against a rival army".
- In the rule-only run (probes.md, rule.md), clan 29 is freed at +6 and won by Red at +7.

So the same opening, under the new planner, turns a lost clan into a defended one. The release
UI (panel cue, feed) stays proven by the stage `army-wins-a-clan` and views.md. win.mjs now checks
the defence. Not done: `sansfiat judge` on a saved page game, and a scripted threat on a second
map.

## Watched small 2 (seed 2, all AI) take/defend notes seen

Red's army 466 at +24: "stands on its clans' home at (-8, -6)" (its capital) against a rival.
Blue's army 467 at +3: "marches to defend its clans' home at (3, 2)". Gold's army 468 at +1 on
(-13, 12). No "marches to win" in that game: the capital march (step 3) pre-empts take for Red,
which marches on Gold's capital, starves warriors and turns back. That is a missed opportunity
worth the next tuning pass.
