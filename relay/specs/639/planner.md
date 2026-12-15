# Build 4 · Choosing whom to win and whom to defend (#694)

Code: `engine/core/src/units/ai/clans.rs` (new), called from `direct` in `units/ai.rs` at three points: **2b** `hold` (stay on a home being won, through the second end) then `defend` (stand on a friendly clan home a rival closes on); **3b** `win` (the home worth the walk), after the capital rule and before pillage. Parameters beside PLAN: `worth` 8 people, `alarm` 4 steps. The AI and `script::Auto` share `plan`; every order is a `Move`.

## Rules of the choice
- **win**: for each tile that is a clan home, people = unaligned clans' people + rival clans' people (a rival's needs two ends: freed, then won). Skipped: under `worth`; a capital; the army's own tile; a home another army of the civ stands on or is bound for; a rival army on it or one it does not outweigh by `PLAN.edge`; no path or past `PLAN.march` turns' walk (parties may go further). Rank: people / (walk turns + ends), ties to the lower tile. A pack under `PLAN.packed` fills on own land first (existing `fill`).
- **hold**: on a home with unaligned or rival clans (>= worth) and no rival army on it: stay. That is the second end of a release.
- **defend**: own clan >= worth, not the capital, with a rival army (its tile or dest) within `alarm` steps; this army reaches it in no more turns than the rival's steps, outweighs it within `PLAN.edge` (declines otherwise), is packed if it must leave its land, and no other army of the civ is on or bound for the home. On the home it stays. Leaving the capital as its only army stays with rule 2's capital hold.
- Redirect: nothing is remembered. Each turn re-ranks, so a moved home or a taken home changes the Move; a `Move` already set to the target is not repeated.

## Tests (core/tests/planner.rs)
`an_army_walks_to_the_home_worth_the_walk_and_declines_a_small_one`, `..._another_army_of_its_civ_is_bound_for`, `an_army_stands_through_the_second_end_on_a_rivals_freed_home`, `an_army_stands_on_a_friendly_home_a_rival_closes_on`. Digest pins and SAVE_VERSION 36 updated (the planner moved the games).

## Parameter by short play (all-AI games, `sansfiat run --turns 480 (small 2) / 460 (small 6)`, people at the end)
| worth | small 2 Red/Blue/Gold | small 6 Red/Blue/Gold | joins/frees (s2) |
|---|---|---|---|
| old planner (control) | 229 / out / 70 | 111 / out / 59 | 22 / 6 |
| 3 | 229 / 197 / out | 70 / 61 / 117 | 32 / 13 |
| 6 | 211 / 200 / 53 | out / 93 / 127 | 27 / 9 |
| 8 (chosen) | 210 / out / 117 | 131 / out / 72 | 35 / 10 |
| 10 | 222 / 170 / 74 | 111 / out / 59 (no change) | 25 / 15 |
At 3 and 6 armies chase single households; on small 6 a capital fell (Red out at 6). At 10 small 6 never finds a home worth it. 8 is a clan and a half. Single seeds are chaotic; this is a short play, not a sweep (review owns it).

## Page check (play-front.mjs, small 2, lead Red)
`node ../../relay/specs/639/play-front.mjs` from engine/www: raise one warrior, select its army, right-click the nearest non-capital unaligned clan home (clan 49, tile 97, 7.6 people, 3 steps). Turns 282, 283 on the way; turn 284 the army is on tile 97 and clan 49 has civ 453 (Red). Unaligned -> own at the arrival end, no hint (none was freed). Not read here: the clan panel text (the script's panel selector prints empty), and a *rival* clan's release-then-win on the page; both are engine-tested (core/tests/allegiance.rs, stage tests) and the text view lists freed hints (build-2).

## AI forks (control = the old planner, same seed, same turn)
- small 2, T480: the AI joins/frees go 22/6 -> 35/10 and Blue is gone with Gold alive at 117 people (control: Gold at 70, Blue gone as well in the old run, so the same civ falls but Gold keeps 47 more people).
- small 6, T460: Red 111 -> 131, Gold 59 -> 72, Blue out in both. Defence: unit 417 (Red) walks to clan 224's home at (0,0) "to keep its 10 people: a rival is 2 steps off" (turns 459-463). Control: clan 224 is never defended by an army (the old planner has no home rule).
- Defence flaw seen: unit 417 shuttles capital <-> clan 224's home each turn (turns 457-463). On the home the rival leaves the alarm, a win/raid target is chosen, the pack is below `packed`, the army returns to fill it, then defend sends it out again. The home is guarded only on alternate ends. A root fix is a stay rule when a pack drains only by the walk; left for review (not done).
- Missed opportunities, read from notes: a rival-owned home with a defender it does not outweigh by `edge` (declined); a home another own army is bound for (declined, test); homes under 8 people (declined, e.g. one-household homes). No count of eligible-vs-attempted was taken over a fixed window; the table above and the two notes are all the measured evidence. Not met: the led hold/withdraw fork and per-army follow of an attacked clan to its end.
