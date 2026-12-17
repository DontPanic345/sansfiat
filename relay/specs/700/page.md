# #700 the page on small 2 (build-1)

`node www/play/live.mjs start "?size=small&seed=2&run=1"`, `lead Red`, at relay/700's `b7239d9`.
Shots in `shots/`.

## 1. An unaligned clan won by an army (the Goal's first half: met)

- Turn 281 (the pick). Red has only Scout 456. The Reach line reads "an army can win clan 10 (4.6
  people) at (-3, -12): raise one and march it there". Red's Standing is 12.9% (1st).
- Raise… 1 → Army 459 (1 warrior) at the capital. The Reach line now reads "army 459 can win clan
  10 (4.6 people) at (-3, -12): march it there and end a turn on it".
- Select #459, Move to…, click (-3, -12): "Marching to -3, -12: 2 turns" (6 steps).
- End turn. At 282 the army is on (-3, -12), cut off from its capital and resupplied from its pack.
  End turn: the feed at 282 reads **"Clan 10 joins Red: Red's army stands on its home"**.
- `inspect #10`: `state.civ` 453 (Red's id), events[0] "Clan 10 joins Red: Red's army stands on
  its home". Its panel (`select #10`): **Civ Red**, "Leanings Red 97%", "because 282 · joined Red:
  Red's army stands on its home". Shot: `shots/clan-10-red.png`.
- Standing: Red 12.9% at 281 → 13.4% at 282 → 14.0% at 283 (after the join) → 14.1% at 284.
- `inspect #10` also has a top-level `civ: null`: for a clan that key is the civ of its home tile
  (`inspect.rs` line 67), not the clan's. The clan's own civ is `state.civ`. See notes.md.

On the way to the second reading, a second army (474, 2 warriors) won clan 19 at (-14, 7) at 287
("Clan 19 joins Red: Red's army stands on its home") while passing through.

## 2. A rival's clan (the Goal's second half: not read on small 2)

**No rival clan came into Red's reach from turn 281 to turn 315** (34 turns). Red's Reach line
named unaligned clan 338 at (-4, -5) every turn, and the text view's "clans your armies can reach"
(`play` on a save at 284) listed only unaligned clans. Every Blue and Gold clan (32, from `inspect`
on each of the 153 clans at 284) is 10 or more steps from Red's capital at (-8, -6). Gold's
nearest are at (-8, 4) and (-10, 4), and Blue's at (-1, 3) is 16 steps away.

I tried one anyway. Army 474 (2 warriors, pack 10, "5 turns of food") was sent at 284 to Gold's
clan 125 at (-10, 4), shown as "Marching to -10, 4: 6 turns". Clan 125 merged into Gold's clan
165 at 287. The army went hungry at (-14, 7) at 287 and surrendered to Gold at (-10, 4) at 289
("2.0 people join its clans"). A clan home that far from a store is out of a band's reach, as
`units::clan_reach` says.

Army 459 stayed on clan 10's home and went hungry at 292 and 295. It is gone by 298, when the
Reach line reads "an army can win …: raise one". It was cut off two turns from the store the whole
time, and the line does not tell the player to bring it home.

So the freed state is read on the staged page script, as the brief allows
(`node www/play/stand.mjs --out DIR`; every line ok):

```
ok      control: with no order, U stays unaligned and V the rival's after 3 turns
ok      the army stands on U (50 = 50)
ok      one turn on U makes clan 12 Red's (game.inspect)
ok      the feed says the army won it
ok      clan 12's panel names its civ: Red
ok      the first turn on V frees clan 13, and game.inspect says by whom and from whom: {"by":8,"from":9,"turn":1}
ok      its panel says one more turn makes it yours: One more turn makes it yours
ok      and its Civ row who freed it: None · freed by Red
ok      the second turn makes clan 13 Red's
ok      clan 12 stays Red's after the army left
ok      its panel names Red, with no Next turn line
```

Shots: `shots/stand-freed.png` (clan 13's panel: Civ "None · freed by Red", Next turn "One more turn
makes it yours", Why "Red's army stands on its home: it leaves Blue and is unaligned; another turn
there makes it Red's") and `shots/stand-won.png`.

## 3. The control (same seed, no order)

Restart, `lead Red`, end 34 turns with no order (281 → 315):

| | played (orders above) | control (no order) |
|---|---|---|
| clan 10 `state.civ` at 315 | 453 (Red) | null |
| clan 19 `state.civ` at 315 | 453 (Red) | null |
| clan 338 `state.civ` at 315 | null | null |
| Red's Standing at 315 | 17.7% (2nd; Blue 22.1%) | 15.7% (2nd; Blue 21.0%) |
| Red's clans | 18 at 293 | 16 at 315 |

Two armies that each won a clan (and one lost to hunger) leave Red 2.0 points above its idle self
after 34 turns.
