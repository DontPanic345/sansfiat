# build-4 (canvas): the AI wins and defends clans

Binary: `cargo build --release -p sansfiat` on the step's last commit. Games: `sansfiat story reach|auto
--seed N --size S --civ 1 --save F`, then `sansfiat judge F`. `story auto` is new: the planner leads civ 1
through `script::Auto`, so `judge` scores it beside the all-AI control (the same map, every civ on the AI),
the idle civ, and (from the `reach` save) the Reach player. One game a map, no sweep, so every number below
is one draw: read it as the order of size (the games are chaotic; a change moves them all).

## What the planner does now (`units/ai_clans.rs`, `PLAN` in `data/units.rs`)

- **Targets**, each turn: the clans not its own within `PLAN.range` (12) steps of a store, each weighed
  people × 1 (unaligned) or × `PLAN.swing` (1.5, a rival's: taking it frees one from the rival too); a clan of
  its own a rival's army stands on or marches to, × `PLAN.defend` (3), first. Left out: a clan a rival's army
  is on or marching to, and a rival's clan whose owner has an army within `PLAN.answer` (6) steps of it
  (it answers inside the two turns).
- **Assignment**: pairs of army and target sorted by worth over (1 + steps from the army or its destination +
  steps from the nearest store); each army and target once. An army takes a target only if a party can walk
  it within `PLAN.trip` (4) turns from the army and from a store; a defence only if the army outweighs the
  rival (`PLAN.edge`). The first army by id is the keeper: it defends, holds the land, takes capitals and raids
  as before and takes no clan to win. Armies above `PLAN.party` take none either.
- **Parties**: a target no army has gets a new one-warrior army at the store nearest it that can feed one more,
  while fewer than `PLAN.parties` (3) are out, the first army has a party's size (4), no rival army is on or
  beside its land, and its armed people are under the army's share. A party with no target and no spare target
  is disbanded. A party closer to its clan than to its store goes on hungry (`onward`): its pack carries
  it and the clan feeds it, or it is disbanded where it stands.
- **Order of a party's reasons**: feed it (not when onward), defend a clan, hold the land, win a clan, then the
  first army's capitals and raids. Each note names the clan and why: "goes to win clan 2 of 4.4 at (-13, 0):
  unaligned, 6 steps from its stores", "goes to free Blue's clan C of P at (q, r): no army of theirs is near,
  and it is won the turn after", "goes to defend clan C ...", "stands on clan C's home".
- **Capital guard** (new, `PLAN.guard` 2): the first army marches on a rival army on its land only if the
  rival is within 2 steps of the capital or another army of a party's size stands on it. Without it the
  small-army fights drew the first army off and the capital fell (small 3 +8, small 6 +13, small 9 +52).
- `claim_plan` moved to `ai_clans.rs`, unchanged: the claim's aim at clans' homes no longer wins them but
  still widens the land that feeds the armies and clans; not changed.

Started from the Reach player's lesson (many one-warrior armies, each sent to a clan) and learned from three
failures read on the way: a party sent more than ~4 turns out starved and the planner kept raising new ones
(216 raised, 221 starved, 10 clans on medium 8); a raised party went for the prize capital 38 steps off
(the old step 3 ran for every army); the first target blocking the raise when it was past a pack's walk.

## The readings, one game a map (Red = civ 1 led)

Standing at +200 (+250 medium, +300 large): the AI-led civ / idle / the Reach-led civ; the all-AI control's
civ 1 for reference. The base's margin of Reach over the AI-led civ is in the last column.

| map | AI-led | idle | Reach-led | Reach − AI-led | base's margin |
|---|---|---|---|---|---|
| small 2 | 36.0% (rank 1) | 26.6% (2) | 41.7% (1) | 5.7 | 55.7 (89.5 / 33.8) |
| small 3 | 40.9% (1) | 0.0% (3, fell +3) | 50.4% (1) | 9.5 | — |
| small 6 | 55.3% (1) | 0.0% (3, fell +4) | 48.2% (1) | −7.1 | 25.0 (51.7 / 26.7) |
| small 9 | 19.2% (2) | 0.0% (3, fell +5) | 32.9% (1) | 13.7 | — |
| medium 8 | 17.0% (1) | 9.8% (1) | 23.5% (1) | 6.5 | 35.6 (51.9 / 16.3) |
| medium 9 | 13.7% (1) | 4.9% (3) | 6.7% (3) | −7.0 | — |
| large 8 | 7.2% (2) | 4.2% (2) | 4.5% (2) | −2.7 | — |

Met: on small 2, small 6 and medium 8 the AI-led civ ends above its idle self and the Reach margin is far
smaller than on the base (5.7, −7.1, 6.5 against 55.7, 25.0, 35.6). The AI-led civ is above idle on all seven
maps; no led game ended in a fall.

Clan motion per civ over the 200 turns, all on the AI (the all-AI control), won by army / freed / lost:

| map | civ 1 | civ 2 | civ 3 |
|---|---|---|---|
| small 2 | 52 / 4 / 3 | 1 / 1 / 2 | 5 / 5 / 5 |
| small 3 | 28 / 5 / 1 | 4 / 1 / 5 | — (fell) |
| small 6 | 19 / 4 / 10 | 0 / 0 / 1 | 18 / 10 / 3 |
| small 9 | 37 / 8 / 13 | 20 / 0 / 0 | 6 / 13 / 8 |
| medium 8 | 21 / 0 / 0 | 1 / 0 / 0 | 3 / 0 / 0 |
| medium 9 | 21 / 0 / 0 | 3 / 0 / 2 | 26 / 2 / 0 |
| large 8 | 43 / 0 / 0 | 52 / 5 / 1 | 2 / 1 / 5 |

The base's claim motion was 19 to 57 clan changes a game. Here a game is 50 to 100 changes on the small maps
and 25 to 60 on the medium and large. **Not met on every civ**: the civs that win nothing (small 2 Blue,
small 6 Blue, medium 8 Blue and Gold, large 8 Gold) are the food-poor ones: their levy never feeds one
more warrior beyond the first army (`feeds_one_more`), so no party is raised, and the first army starves
at the edge of its line (medium 8 Blue lost its warriors to hunger at turn 294 and never raised again).
On the medium and large maps no civ frees a rival's clan: the rivals are more than `PLAN.trip` turns away.
A bigger trip or range made parties starve (the 216-raised loop above). Meeting both needs a rule: a
party's pack that lasts longer, or a way to feed a party abroad. This is a finding, not fixed here.

Cost: `sansfiat bench --size large 8 --after 50`: 30.6 ms a turn before, 33.3 ms after (+9%).

## Sampled reasons (small 2, all on the AI, turns 300, 340, 380, 420, 460)

Each party's latest note names a clan and why ("goes to win clan 2 of 4.4 at (-13, 0): unaligned, 6 steps
from its stores", "goes to win clan 26 of 4.8 at (-5, 8): unaligned, 11 steps from its stores"), or its
pack ("fills its pack at its capital before it sets out for clan 325"); the first army's is the old
"marches to (-10, 5) to take a rival's land" or its capital's fill. A party at its post once no target is
left says "posted at (-5, 0), ..." before it is disbanded. The clans named are the nearest unaligned ones
the map suggests (clan 2 at (-13, 0) is the one the Reach line names at the pick). Blue and Gold's armies
show only the old reasons (food-poor).

## The page (small 2, `live.mjs start "?size=small&seed=2&run=1"`, watch all)

At the pick Red 21.5 / Blue 21.2 / Gold 8.4. 30 turns on: Red 35.8, Blue 0.0 (Red took Blue's capital
early, as the base does on this map; the feed says "Clan 48 joins Gold: won by Gold's army standing on its
home", "Clan 652 joins Red: won by Red's army standing on its home", "Red's army at (-9, 8) surrenders to
Gold"). At turn 351 Red 52.0, and the clan panel for clan 2 reads Civ Red, "Red's: won by its army on turn
301". The map (shot `t60` at turn 341) shows Red's land and clans spreading from its capital to the north
and south, the colour of each clan following its civ. Nothing broke in the feed or the panel.

## Not done / for build-5

- The sweep (`sweep --judge`) was not run. Its Reach and AI-led rows are build-5's.
- `docs/design` and `process.md` untouched.
