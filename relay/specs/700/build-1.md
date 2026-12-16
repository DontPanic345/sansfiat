# build-1: the readings on the retro maps — the page on small 2, and the sweep with the Reach control

The rule, the views, the planner and the Reach control are built (whole step; read its summary and
`relay/specs/700/progress.md`). This step changes no rule. It takes two readings the whole step
had no window left for, and writes them where `checks.md` points. A reading that shows a line
failing is reported, with its evidence, in your summary and the file; fix it only if the fix is
a small, plain bug in what #700 built (say what you changed), never by tuning a number.

## 1. The Goal on the page on a retro map — `relay/specs/700/page.md`

`checks.md` Goal, D7: "As a player, I win a clan by sending a warrior to stand on its home, and I
can see on the page and in the text view which civ each clan belongs to and when one more turn
will make a freed clan mine."

With `engine/www/play/live.mjs` (`node www/play/live.mjs start "?size=small&seed=2&run=1"` in
the background, then one command a call; read its header):

1. `lead Red`. Raise an army of a warrior or more from the civ's panel (Raise…), or use the one
   the civ has. Read the civ panel's Reach line: it names "army N can win clan K … at (q, r)".
2. Select the army, `button Move to…`, click the clan's home tile. End turns until the army stands
   there and one turn has ended on it. Record: `inspect #K` (`state.civ` is Red's id), the clan's
   panel (`select #K`: Civ "Red"), the feed line "Clan K joins Red: Red's army stands on its
   home", and Red's Standing in the bar before and after.
3. Find a rival's clan in the view's reach (the Reach line names one as "Blue's clan …", or pick
   one with `list clans` near Red's army). March onto it. After the first turn on it record
   `inspect #K` (`state.civ` null, `state.freed` `{by: Red, from: …}`) and its panel's Civ ("None
   · freed by Red") and Next turn ("One more turn makes it yours"); after the second, Civ "Red".
4. Screenshots (`shot NAME`) of the two panels into `relay/specs/700/shots/`.
5. The control: restart on the same seed (`stop`, `start` again), `lead Red`, end as many turns
   with no order: the same clans stay as they were (`inspect`), and Red's Standing beside the
   game's.

If no rival clan is in reach within about 40 turns, say so, and read the freed state on the staged
page script instead (`node www/play/stand.mjs --out DIR`, which CI already runs).

## 2. The sweep, once — `relay/specs/700/sweep.md`

`checks.md` D8: "`sweep --judge` runs the Reach player as a fourth control. Each civ's row gives
its Standing and place beside the AI's, idle's and the piece's."

Run `cargo run --release -p sansfiat -- sweep --judge --json > /tmp/sweep.json` and the same
without `--json` into a text file (or one run and `judge --compare` reads; check `USAGE`). It is
long: run it once, in the background, and wait on it with one call. Record in `sweep.md`:

- the led games' rows as printed (each civ: the planner's Standing and place, then AI, idle,
  reach) and the `controls:` and `leading:` lines;
- the total standing, doubt (lead changes, spread), end and health lines (pre-games by centres,
  panics 0, digest mismatches 0);
- beside the base: build the base in a worktree (`git worktree add /tmp/base origin/relay/700-base`)
  and run its `sweep --judge` too, or as much of it as the window allows, and give both totals'
  lines side by side. The base has no Reach control: its claims brought clans.

The PR's numbers are these; the review writes the PR description from them.

## Done

`page.md` and `sweep.md` exist with the readings; `checks.md`'s Goal, D7 and D8 point at them (add
a line under each, never reword a line). No engine change unless step 1 found a plain bug.
