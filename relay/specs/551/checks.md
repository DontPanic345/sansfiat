# #551 checks

Page checks run on medium 9: `live.mjs start "?size=medium&seed=9&run=1"`, `lead Red` at the pick (turn 294, civ 590). If IDs or
turns differ, record the real ones and make the same observation. Readings: `judge.md`, against `probe.md`.

## Goal

Animals carry. A civ puts pack animals on a line, so the line costs less and carries further and the ring widens. A civ with herds can raise horsemen, who march further in a turn. The AI uses both.

- **Step:** build-1 and build-2 make the rules, build-3 the page, build-4 the AI.
- **Page:** AC1 and AC2 as Red; then watch the same map with no civ led: by +30 `inspect` of an AI civ's units shows one army with `beasts` above 0 and one of horsemen, and the map shows the horsemen away from their post.
- **Support:** `judge.md`: civs that kept pack animals and civs that raised horsemen, of 21; orders `pack` and `raise` of horsemen.
- **Met:** the player can do both and most AI civs do both. Not met: either is only on a stage, or only for the player.

## AC1

On the page, a line with pack animals draws a wider ring than the same line without them.

- **Step:** build-1, shown by build-3.
- **Page:** raise two warriors, press the army's `Pack animals: off`, end turns until its Pack animals row is above 0. Select Red: count `game.map.ring.shares` under 1. Select the army the same turn: count again. Screenshot both. Press the button off, end a turn, select the army: count a third time.
- **Support:** `www/play/packs.mjs` on a stage, in `all.mjs`: the switch pressed on and off, the ring wider then narrower. The stage test `animals-widen-a-line`.
- **Met:** the army's count is above the civ's (sketch, led: none at +3, 150 against 41 from +9), it is back at the civ's once they are sent home, and the Line row's days for its food fall. Not met: the ring moves only with the army, or not until something else changes.

## AC2

On the page, a civ with herds can raise horsemen and a civ without can't, and a stage test shows a horseman marching further in a turn and eating more.

- **Step:** build-2, shown by build-3.
- **Page:** at the pick, Raise… horsemen on Red is refused, naming the missing herd. At +1, or the first turn a Red clan has two animals, the same button raises one. Then small 9, leading civ 349: its clans keep no animal to spare, so from +1 to +10 the option stays greyed with that reason, while a warrior can be raised. Move the horsemen and a warrior army to one tile from the capital: the horsemen are further along next turn.
- **Support:** the stage test `horsemen-outmarch-walkers`; `core/tests/horsemen.rs`.
- **Met:** the refusal and the raising both happen on the page, and the stage passes. Not met: the refusal is for food or people, or a civ with no animal to spare raises one. No civ on the retro maps goes without a herd for long, so the stage without one (`packs.mjs`) shows that refusal lasting.

## AC3

Against the control, the sweep with animals carrying nothing, civs with pack animals hold more ring tiles (decisions), and more tiles are taken or more games end before the limit (doubt).

- **Step:** build-4 makes it hold; build-5 measures it.
- **Page:** on medium 9 at +100, watched, select each AI civ's army with animals: its ring beside its civ's bare one.
- **Support:** `judge.md`: each civ that kept pack animals paired with itself in the control, its ring tiles and those of them it claims, over the turns it lived; claimed tiles armies took (`motion.claim_taken`), and conquests before the limit. The same counts from `packs.rs` on twelve small maps nothing was tuned on (main: 83 and 0).
- **Met:** more than three quarters of the pairs gain in ring tiles and in claimed ring tiles, **and** claimed tiles taken or early conquests are above the control's (178 and 0), **and** claimed tiles taken over the 19 maps together are above the control's (261). Not met: the ring grows only in the mean, or both counts are at or under the control's.

## AC4

R's hungry army-turns outside the capital's ring fall from main's 32%.

- **Step:** build-4; build-5 measures it.
- **Page:** on medium 9, an AI army with animals standing outside its capital's bare ring, its panel showing no hunger.
- **Support:** `judge.md`: `supply.total.army_far_hungry ÷ army_far`, run and control, the ring a bare warrior's in both.
- **Met:** the run's share is under the control's (main reads 30.7% today) by more than three points. Not met: it falls only because armies stay home, with `army_far` under the control's.

## D1

A pack animal changes `carry` through the actor, and with it the festival walk, the pack and the line.

- **Step:** build-1, shown by build-3.
- **Page:** the army's Pack and Line rows before and after its animals arrive: the pack's size and the food the line carries both rise. A herding clan's Herd row says what its animals carry to its festival.
- **Support:** `core/tests/pack.rs`: one rule, read by all three; a clan with a herd sends fewer walkers for the same food.
- **Met:** all three move with the animals and through `carry`. Not met: any reads its own number.

## D2

Horsemen are a kind raised only by a civ with herds. They march further and eat more.

- **Step:** build-2.
- **Page:** as AC2; the horsemen's panel shows their pack lasting fewer turns for its food.
- **Support:** `core/tests/horsemen.rs`: refused with animals in the store but no herding clan; the mount leaves that clan's stock; a mixed army walks.
- **Met:** all hold. Not met: a store of animals alone raises one.

## D3

An animal is priced in days: what it carries, and the days it saves a walk.

- **Step:** build-1, shown by build-3.
- **Page:** the army's Pack animals row gives the days a turn they save its line and the days their keeping takes.
- **Support:** `core/tests/pack.rs`: the days saved are the line's days for a turn's food bare less those with animals; the keeping comes off the army's labour.
- **Met:** every number an animal has is a load or days. Not met: a price in food, or a flat bonus.

## D4

The planner uses both.

- **Step:** build-4.
- **Page:** as the Goal's watched game; an AI army's reasons say why it takes animals and why the horsemen ride.
- **Support:** `judge.md`: civs using each, of 21, and the horsemen's turns away from their post, the claimed tiles they took and the clans they won.
- **Met:** most civs that herd use both, and horsemen win clans or take tiles on most of the seven maps. Not met: they are raised and stand.

## D5

#343 closes into this piece.

- **Step:** review.
- **Page:** nothing: it is GitHub's state, and #343 already reads CLOSED.
- **Support:** `gh issue view 343`.
- **Met:** CLOSED. Not met: OPEN.
