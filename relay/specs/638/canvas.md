# #638 build-4 (canvas): the AI wins and defends clans

Status: built, measured and watched; `check.sh` whole passed (see "Not done" for what was sampled). Readings are from release builds on the runner;
`/tmp` tools were throwaway (`sansfiat run --events-json` counted by kind; `story auto|reach` + `judge`).

## What the planner does now (`core/src/units/ai_clans.rs`, numbers in `PLAN`)

- **Targets.** A home is a target for the clans living on it: unaligned (take), a rival's (free, then win next
  turn), the civ's own that a rival army is on or marching to (defend, `PLAN.defend` x), a clan a rival freed on
  the civ's land (win back). Rival capitals are left to the capital rule. An army weighs each target by people
  over turns (walk + 1 to take, + 2 to free). It can't go where rival armies on or marching to the home outweigh
  it (x `PLAN.edge` when one stands on it), nor free a clan with rival armies within `PLAN.answer` steps that
  outweigh it: "a clan it can't save isn't chased".
- **Parties.** `muster` still grows the first army. `raise_party` adds up to `PLAN.parties` (3) one-warrior armies
  raised at the store nearest a clan no army goes to. A party walks as far as its pack less `PLAN.low` turns
  carries it (a longer trek ended in hunger); with no clan worth `PLAN.worth` it goes home and disbands.
- **The capital.** While a rival army is within `PLAN.guard` (9) steps of the capital, the army nearest it holds it
  and wins no clan (at 6 an unguarded capital fell on small 2 / small 3 to a rival party). The first army wins
  clans only within `PLAN.sortie` of the capital, or to defend.
- **Reasons.** Each army's note names the clan and why ("goes to clan 162 at (3, 1): frees a rival's 29.8 people,
  and wins them next turn", "...a rival army threatens its 13.4 people", "...wins them back"), "holds its capital",
  "holds its post". The engine's own notes (line, hunger, marching) are written after the planner's in the same
  turn, so the planner's is the latest planner note, not the latest note.
- `claim_plan` is unchanged (it still widens toward clans' homes, which keeps the clans the army wins: a clan off
  its civ's land leaves). Code: `ai.rs` stays at 624 lines (was 631); the clan part, `land`, `claim_plan` moved to
  `ai_clans.rs`. `sansfiat story auto` (new) leads a civ with `script::Auto`, the AI-led control beside `story reach`.

## Readings

All on the AI, 200 turns past the pick (`run --events-json`; won/freed/lost by army; base = `base.md`):

| map | changes by army (base 19-57) | per civ (won / freed / lost) |
|---|---|---|
| small 2 | 193 | 453: 38/17/22, 454: 40/10/27, 455: 48/40/18 |
| small 3 | 39 (a capital fell) | 174: 26/4/2, 175: 7/2/4 |
| small 6 | 78 | 410: 47/3/7, 411: 3/0/1, 412: 18/7/2 |
| small 9 | 80 | 347: 23/5/6, 348: 15/0/0, 349: 31/6/5 |
| medium 8 | 19 | 744: 18/0/0, 746: 1/0/0 (745 never feeds an army) |
| medium 9 | 56 | 590: 18/0/0, 591: 13/0/0, 592: 25/0/0 |
| large 8 | 139 | 1599: 22/0/0, 1600: 79/12/4, 1601: 22/4/12 |

Led games, civ 1 (Red), AI-led (`story auto`) / Reach / idle / unled (Standing at the end): small 2 44.5 / 41.0 /
28.1 / 39.8; small 6 43.0 / 51.8 / 0.0 / 30.6; medium 8 16.8 / 23.5 / 9.8 / 16.4. (Rule-2 guard fix came after; the
15-game sample over small 2/3/6 and medium 8/9, civs 1-3, gives mean AI-led 19.6, unled 19.6, idle 5.3.)
Reach's margin over the AI-led civ: small 2 -3.5 (base +55.7), small 6 +8.8 (base +25.0), medium 8 +6.7 (base +35.6).
The AI-led civ ends above its idle self on all three.

Bench `bench --size large 8 --after 50`: base 31.6 ms a turn (31.1, 32.2, 31.5), now about 34.9 (the planner step
about 2.3 -> 5 ms a turn, of which the clan part about 1.2).

## Findings

- **Frees need contact.** On medium 8, medium 9 and large 8's civ 1599 no civ frees a clan: a rival's clans lie
  more than a party's pack (5 turns, `CARRY.warrior.pack`) from its stores. A longer trek (tried 8 turns) wins
  no frees there and starves parties; this needs a rule change (pack, roads) or settlements.
- Medium 8's Blue (745) never raises an army (its levy can't feed one); small 6's civ 411 wins 3 clans.
- Clan motion on small 2 (193) and large 8 (139) is 3-4x the base's: two civs trade a border's clans back and forth
  because lone parties don't guard what they win.
- A civ's capital falls on small 3 (civ 176 / 175) as in the base: the stronger neighbour's army outweighs it.

## Page watch, small 2 (all three civs on the AI, `live.mjs start "?size=small&seed=2&run=1"`, `lead watch`, `end 30` x4, `end 40`)

Standing 21.5 / 21.2 / 8.4 at the pick (turn 281) went to 43.1 / 34.9 / 12.5 at turn 411. The feed showed the new
rule at work: "Clan 582 is freed from Blue by Red's army: one more turn makes it Red's" (t339), "Clan 619 joins Gold: won by
Gold's army standing on its home" (t368), "Clan 618 is freed from Red by Gold's army", "Clan 103 joins Blue: won by Blue's army
standing on its home" (t409). Shots (in the session's /tmp/sansfiat-live, not committed): t310, t340, t370, t410; the
borders (red, blue, gold outlines) at t410 are interleaved around the middle of the map where the armies trade clans.
Selecting armies at t410 read the plan: "goes to clan 12 at (-14, 2): frees a rival's 7.3 people, and wins them next
turn", "goes to clan 315 at (0, 9): a rival army threatens its 7.8 people", "marches on Gold's capital at (-13, 12): it
outweighs it", "a rival army is near its capital: it holds it", "no clan is worth its walk: it goes home".

## Reasons sample, small 2 all-AI, every 20 turns from 300 to 480 (`sample_notes.py`, final binary)

Each camp's latest note that is not a travel line (marching, arrived, forages, its line, hungry) is one of: a clan to win
("goes to clan N at (q, r): wins its P people, who have no civ"), a clan to free ("frees a rival's P people, and wins them
next turn"), a clan to defend ("a rival army threatens its P people"), a capital ("marches on X's capital: it outweighs
it"; "a rival army ... is on its land: it stands on its capital"), a post ("fills its pack at its settlement"), "no clan is
worth its walk: it goes home", or the muster ("raised 1 more warriors: 4 in its army"). A "-" is an army whose newest
notes are all travel lines. The full output is `relay/specs/638/sample_small2.txt`.

## Not done

- Only small 2 was sampled and watched on the page; the other six maps were read with `run --events-json` in the
  tables above.
- `check.sh` whole passed (exit 0, 9 min 44 s) on the last code commit.
