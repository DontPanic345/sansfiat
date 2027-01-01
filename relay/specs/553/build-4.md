# #553 build-4 (easel): the no-beer control and the readings

Add the no-beer control to `sweep --judge`, run it once, and write down what it says. Tune nothing. A missed bound is a finding: report it as it reads.

## What to build

1. **`core/src/judge_beer.rs`**, a `beer` group in `Scores`, on the pattern of `judge_pack.rs`. From the pick to +200, per civ and in total:
   - clans whose market is a living civ's, its capital's or a settlement's: at +200, and the mean over the turns;
   - capitals that read as towns: the mean over the turns (`judge_towns.rs` already has the count at +200);
   - beer brewed a turn, beer given a turn, turns a feast was held, and the first of them after the pick.
   `relay/specs/553/beer.rs` counts all of these: match it.
2. **`cli/src/sweep_beer.rs`**, on the pattern of `sweep_packs.rs`: each map also run with `Config.beer` off. `beer_vs_control` holds, per map and in total, each number above beside the control's, with `capital_towns_200` and `capitals_200`, the civ stores holding salt or obsidian at +200, clans joined, clans and land changing hands, starving clan-turns, people, capitals fallen, and conquests before the limit. The text prints each beside its control, with no verdict.
3. `judge_goods.rs` counts every good that isn't eaten: check that its salt and obsidian figures leave beer out, and that `festivals_wares` still means salt or obsidian.
4. A test that the group counts what a small staged world holds, and that a map run twice gives the same group. `engine/AGENTS.md` names the control, within its 8 KB.

## The runs

Build first, then start the long one in the background and wait for it with one call (`timeout 590 tail --pid=PID -f /dev/null`, again if it hasn't ended):

- `engine/target/release/sansfiat sweep --judge --json > /tmp/judge.json`, once, with a timeout of 20 minutes.

Then, when it has ended, so they don't share its cores:

- `beer.rs` with `off on`, again with `SMALL=12` (20 s each), and with `FROM=40 SMALL=24` (40 s), the maps no step tuned on. Its header says how.
- `relay/specs/551/led.rs` with `w.config.beer` where it sets `pack`, `off on`: 30 s.

Write `relay/specs/553/judge.md`:

- each bound of AC3 in `checks.md`, its reading, and whether it holds: the seven maps, the twelve, the 19 together, and the 24;
- the Goal's count: civs that held a feast, of 21, and their turns;
- the per-map table beside the control, and the totals beside `probe.md`;
- the general scores beside the control's: Standing, lead changes, swings, spread, orders, clans and land changing hands, starving; panics and digest mismatches; led civs that fall;
- anything that moved against the piece, plainly.

`engine/check.sh` passes: run it after the readings, in the background, and wait with one call.

**Yours from `checks.md`** (you measure; build-3 made it hold):

- AC3: In the sweep, against the control with no beer, capital towns and clans at a civ's markets at +200 rise (motion). On main, capital towns are 3 of 15 at +200, and 2 civ stores hold salt or obsidian.

Commit as `#553 build-4: the beer control and the readings`.
