# Build 2 · view.md — reading allegiance and watching it change

Replay commands, readings, controls and verdicts for build-2. Everything here ran on the final tree.

## What the player reads now
- **Clan panel** (`www/panels-clan.js`): the `Civ` row is the clan's own `civ` ("yours (Red)" only for the led civ, a rival's name,
  or "unaligned" / "unaligned, freed by Gold’s army" / "freed by your army"); its tip says whose army freed it and that staying
  alone on its home another turn wins it for that civ. An `On its home` row names the armies on the home and what that does to this
  clan (wins it, frees it, nothing: two civs, own civ). `Also living on its home` lists co-residents, each with its owner; the
  tile panel's `Clans living here` rows carry the owner too.
- **Text view** (`cli/src/view_clans.rs`): `clan roster by own civ` — one line for the unaligned and one per civ, every clan as
  `id:people@home`, a `)!` after one freed last turn (any clan, away from the market too); `freed last turn: clan N at … from X,
  unaligned now, by Y's army: Y's army staying alone on its home another end wins it for Y` ("your army" for the led civ).
  The reach line (outlook) now names an army order to a home, a hold to finish, the market gift, or a rival's land.
  The unaligned-in-reach block names 3 clans (was 4) to keep the pick view under its 90-line bound.
- `game.inspect('#ID')` / `sansfiat inspect FILE '#ID'`: `civ` (clan.civ, null when unaligned) and `freedBy` (null unless freed
  on the completed turn); `inspect TILE`.civ is the land. Unchanged from build-1.
- Reach (`core/src/outlook.rs`): `Reach.claim` is gone from the public reach; `claim_to` (pure tile path) is kept for build-3.
  New `home_to` (an unaligned clan's home, else a rival's, inside the ring and no other civ's army there; the nearest army named)
  and `finish` (clans my army freed last turn and still stands alone on). A paint is offered for no clan; the claim-in-reach order
  is gone from `view_land.rs`. No planner: both read `units::ring` and `allegiance::presence`.
- Obsolete causes checked: `feed.js`, `inspect.js` (nothing about land joins), `panels-land.js` (rows now owner-aware),
  Standing tooltip ("Land counts for nothing"), end screen (reads Standing only), the Reach tooltip (reworded).

## The two Tests-screen cases (AC7)
Exactly two files, listed in `stage_test::LIST`, both finish held (`cargo test -p engine --test stage_list`):
1. `army-wins-and-frees-a-home` (3 turns): Red's fed army (pack 30, 6 people) marches onto a home of three clans: two unaligned
   (3 and 2 people) and a Blue clan (3). End 1: both unaligned join Red at once (`ClanJoined`), the Blue clan is unaligned and
   freed by Red's army (hint visible). End 2 (army stepped off): Red keeps the two (persistence), the freed one stays unaligned and
   the hint is gone (gap). End 3 (army back): the third is won. Holds count residents with positive people by civ / unaligned /
   freedBy, so they cover every resident, not the first clan at the mark.
2. `two-camps-share-a-home` (3 turns, three civs): Blue's and Gold's armies both end on the home of an unaligned clan and a Red clan
   and both survive 3 turns of fighting: nothing changes. Red's claim, zone and scout cover a second home with an unaligned clan
   for two turns: it stays unaligned and Red's Standing equals aligned clans + units over everyone (`standingSum`) across the
   claim and a raise with 4 neutral people on Red's land. On end 3 Red's army stands alone there and wins it.
Page: Start → Tests → pick the case → advance. `node www/play/tests.mjs` pins the list (13 names) and the verdict view.
Perturbation: with `allegiance::step` made a no-op, `army-wins-and-frees-a-home` fails on turn 1, `two-camps-share-a-home` on turn
3 and `siege-and-fall` on turn 4 (restored after).
New facts (`core/src/stage_fact/clans.rs`): `residents {at, civ|unaligned|freedBy, eq/gt/lt}`, `standing {civ, …}`, `standingSum {civ}`.

## Real front: small seed 2, Red led (`--civ 1`, `raise 1` at the pick), clan #548 at (-2,4)
Blue/Gold armies see-saw over it. `sansfiat inspect g2.json '#548' --turn T` (civ, freedBy):
| turn | civ | freedBy | what the notes say |
|---|---|---|---|
| 353 | 454 Blue | — | Blue's |
| 354 | none | 455 Gold | freed from Blue by Gold's army at its home |
| 355 | 454 Blue | — | joined Blue: Blue's army stood alone on its home |
| 356 | none | 455 Gold | freed again |
At turn 356 `play --game g2.json` view: `freed last turn: clan 548 at (-2,4) from Blue, unaligned now, by Gold's army: Gold's army
staying alone on its home another end wins it for Gold`; roster entry `548:2.3@(-2,4)!` (the clan is outside the largest/market
lists). After one more `end` (turn 357, nobody finishing it) the freed line and `!` are gone: the hint expires; reload of the
save at 356 reproduces the line and the mark (it is derived from the saved marker). Replay: run chunks of `end 5` from
`play --game g2.json --seed 2 --size small --civ 1` after `{"type":"raise","n":1}` until "freed last turn" shows.

## Page script: `relay/specs/639/play-clans.mjs` (not in CI; ~1 minute)
`cd engine && node ../relay/specs/639/play-clans.mjs [--out DIR]` — small 2, Red: #429 unaligned on 307; paint 307 → still
unaligned, Standing 0.1291696092250 → same; raise one warrior → same; the army marches (Move to… 307); #429 unaligned after end 1
and 2 while it walks; on arrival (2 ends) `inspect('#429').civ = 453` and the panel says "yours (Red)", feed "Clan 429 joins Red: Red's
army stood alone on its home", Standing 12.9% → 13.9%; army sent away, #429 stays Red's. All `ok`.

## Verdicts
- AC7: met on the two cases (held, perturbation fails the holds). The page view of both cases is the Tests screen; its list and
  verdict pins pass (`www/play/tests.mjs`, `www/check.mjs`).
- D7: met. Page: panel and `game.inspect` give owner / freedBy before, on and after the freed turn (the real front above; the
  panel fields are checked in `www/check-stage.mjs`); text view lists every clan incl. a rival and one off the market lists;
  save/load reproduces the freed turn; the hint expires after waiting. Not exercised as separate forks: joining by market and
  capture while a hint is up — both clear the marker in core (`come`, next `allegiance` step) and are covered by build-1's tests.
