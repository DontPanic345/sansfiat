# #553 build-3 (canvas): what a feast is worth

The rule runs and the page shows it. Decide what a feast is worth, by watching games. You may change any number in
`data/beer.rs`, and the rule in `beer.rs` or its page where the game asks for it.

## What you have

- `probe.md`: what each number does. The draw brings clans to the market; the home pull makes the capital a town; the gift is how much beer that takes.
- `relay/specs/553/beer.rs`: both map sets, 20 s each with `off on`. `V=1` says where feasts were held. `watch.rs`: one led civ, turn by turn.
- `relay/specs/551/led.rs`: how often a led civ that does little falls. Set `w.config.beer` where it sets `pack`. In the sketch 4 of 21 fall with beer and 3 without.
- `live.mjs`: the page, held across calls.

Read `capTurns` and both map sets before believing a change: neighbouring settings move `capT200` from 3 to 7.

## What to look for

Play small 9 as Gold, with an army, for about 60 turns, and watch another map with no civ led.

1. **Is giving beer a choice?** A player should see clans come when the beer flows and drift off when it stops, within a few turns, and should have a reason to hold beer back or give more. At the start every civ gives 4 and most spend all they get, so the lever may do nothing upward. If so, find what makes it matter. In the sketch a gift of 1, 4 and 8 gives 299, 311 and 353 clans at civs' markets over the turns: more beer does draw more, where a store has it.
2. **Is the arrival too much?** In the sketch, Gold's market goes from 1 clan to 17 in eight turns. A feast should pull, not empty every other market at once. The clans that come should have a walk they can afford: watch some of them for hunger.
3. **Does the town stand?** Clans that come to live at the capital should stay there, feed themselves and not be crushed by crowding.
4. **Does it run away?** One civ that feasts first may drain the others: on small 3 it took both. A lead a rival can answer with beer of its own is the game; one it can't is a fault.
5. **Does the map tell it?** The mark, the routes and the feed together: could a player who read nothing say what happened?

## What must hold

- AC3's bounds in `checks.md`, on `beer.rs`'s two map sets.
- Starving clan-turns within half a point of the control's on each set, and led civs' falls no more than two above the control's of 21.
- AC2's page check on small 9 still passes.

A clan that brews less reads no worse (`probe.md`, Spec-review): what is brewed is not what limits a feast.

No sweep and no long runs: build-4 takes those, with `beer.rs` on maps 40 to 63. Don't run or tune on those: they are the check on your numbers. Write `canvas.md`: the settings you tried with their rows, the games you watched and what
changed your mind, and the numbers you leave. Update each `note` in `data/beer.rs`. If a digest moves, bump `SAVE_VERSION` once with its pins. `engine/check.sh` passes: background it and wait with one call.

**Yours from `checks.md`**:

- Goal: A settled clan with fields brews beer from grain as a job. Beer keeps a little and isn't food for hunger. A civ that gives beer at a market holds a feast there, which draws clans to that market.
- AC2: On the page, a civ gives beer at a market, the feed names the feast, and clans walk to that market.
- AC3: In the sweep, against the control with no beer, capital towns and clans at a civ's markets at +200 rise (motion). On main, capital towns are 3 of 15 at +200, and 2 civ stores hold salt or obsidian.
- D4: Clans weigh a market with a feast as a festival worth the walk.

Commit as `#553 build-3: what a feast is worth`.
