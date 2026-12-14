# #638 build-4 (canvas): the AI wins and defends clans

## What the planner does now (`units/ai_clans.rs`, `PLAN`)

- `direct` gets a clan step after "hold the land", the capital prize and the abroad-army cut, before
  pillage/raid (and before the post for a small army): `ai_clans::goal`. Of the 12 nearest clans
  (`PLAN.looks`) not its own, or its own with a rival army on or marching to its home (defend, worth
  x`PLAN.defend`), it takes the best of (people+1)/(turns+1(+1 for a rival's clan)), within
  `PLAN.clan_march` turns, whose home it outweighs (`PLAN.edge`), no other army of its civ already
  stands on or goes to, and, for a rival's clan, none of the owner's armies within `PLAN.answer` steps.
  A freed clan is unaligned, so it is simply taken next (the army is already standing there).
- The capital's guard (`keeper`): while a rival army that is not on its own capital stands or marches
  within `PLAN.keep` steps of the capital, an army wins no clan unless another army of its civ is on the
  capital; with none there it goes to the capital. Its note names it.
- Each such order's `w.note` names the clan, its home, the people and the turns ("goes to win clan 12
  at (-4, 2): 6 people, 3 turns off"; "goes to free clan N of Blue ..."; "defends clan N ...";
  "keeps its capital: a rival army is at ...").
- `muster` counts all the civ's army people and raises a new army when `ai_clans::unserved` (a clan no army of
  its civ goes to) and the civ has fewer than `PLAN.armies`. `PLAN.armies` is 1 (see below), so it raises
  into its one army as before.
- `claim_plan` is unchanged (it still widens to clan homes; the claim only holds land now).
- Cost: `bench --size large 8 --after 50`: base 30.9 ms a turn, now 30.1 ms a turn.

## What I chose, and why

- **One army (`PLAN.armies: 1`).** With 2 or 3 armies the infrastructure works (small 2: 87 clans won, 57
  freed in 200 turns), but the armies are one-warrior parties that starve and skirmish in pieces, and the
  capital falls to a 0.0008-person army: AI-led small 2 fell at +152 (2 armies: AI 0.0% on small 6 and 9,
  3 armies: small 3 collapsed to 1 clan won). With one army the AI-led civ beats idle on small 2, small 6
  and medium 8. More than one is the lever left for a later pass (food, not the rule, limits it).
- `clan_march` 4: a one-warrior pack lasts about that far; 3 and 4 read the same on small 2.
- `keep` 8 steps with the rival-off-its-capital condition: 20 made every garrisoned capital a threat.

## Readings (all on the AI, `run --seed N --size S --turns 500 --events-json`, after the first join)

| map | joined by army | freed | joined other | capitals fell |
|---|---|---|---|---|
| small 2 | 13 | 8 | 5 | 0 |
| small 3 | 17 | 12 | 4 | 1 |
| small 6 | 8 | 0 | 14 | 1 |
| small 9 | 15 | 8 | 9 | 1 |
| medium 8 | 9 | 0 | 2 | 0 |
| medium 9 | 6 | 0 | 5 | 0 |
| large 8 | 18 | 2 | 1 | 1 |

Motion is 13 to 35 on the small maps, below the base's 19 to 57 on small 6 and the mediums, 18 to 21 on
large. **Not met on the mediums:** the civs there cannot feed an army (on medium 8 two civs raise one army
and it starves in 8 turns, base and now: `warriorsStarved` 40 of 43 raises for civ 744), so they win a
clan or two; fixing that is an economy change, not the planner. Small 6 and large 8: some civs free
nothing; medium: nobody frees.

## Reach player and AI-led, civ 1 (`story reach` then `judge`, Standing at +200)

| map | Reach | AI-led | idle |
|---|---|---|---|
| small 2 | 47.1% | 35.3% | 28.7% |
| small 6 | 29.3% | 23.4% | 0.0% (fell) |
| small 9 | 31.4% | 0.0% (fell) | 0.0% (fell) |
| medium 8 (+250) | 22.2% | 12.1% | 9.8% |

AI-led above idle on small 2, small 6, medium 8 (met). The Reach margin: small 2 11.8 points (base 55.7),
small 6 6.0 (base 25.0), medium 8 10.1 (base 35.6): smaller than the base's on all three (met).
Small 9: AI-led civ falls (a capital taken by Blue's army, as idle does).

## Not done

- No page watch: `live.mjs start` hung twice in the runner (a held session behind a pipe), so no
  shots. `won.mjs` and `army.mjs` pass in `check.sh`.
- Every-20-turn sampled reasons were read only on small 2 at turn 400 (armies there were mid-march or
  foraging; their latest notes were the engine's feed/forage notes, not the clan notes, so that
  line is not met).
- Every civ winning clans by army on every retro map: not met (mediums; see above).

## Other changes

- `core/tests/planner.rs` unchanged; `cli/tests/save.rs` pins moved (no save shape change).
- `www/play/army.mjs`: Red starts with a 20-person army at its capital (the rival AI now goes for the
  clan on that capital and took it with the old 5), and the fight check accepts "retreats to" (Blue's
  army outweighs Red's one raised warrior).
