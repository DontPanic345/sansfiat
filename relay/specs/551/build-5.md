# #551 build-5 (easel): the control and the readings

Add the no-pack control to `sweep --judge`, run it once, and write down what it says. Tune nothing. A missed bound is a finding: report it as it reads.

## What to build

1. **`core/src/judge_pack.rs`**, a `pack` group in `Scores`, on the pattern of `judge_herds.rs`. Per civ, from the pick to +200:
   - every 10 turns it is alive: its ring tiles (share under 1) at its best-supplied army's `Unit::stretch()`, or bare with no army, and those of them it claims; the mean of each;
   - its mean pack animals, and its mean horsemen;
   - army-turns of horsemen, and those away from the civ's post (`units::post`) and its stores (`settle::roots`), where riders wait; the claimed tiles they took (`ClaimTaken` by a unit with
     horsemen) and the clans they won (`ClanJoined`, `By::Army`, one of them on its home). `packs.rs` counts all four the same way.
2. **`cli/src/sweep_packs.rs`**, on the pattern of `sweep_herds.rs`: each map also run with `Config.pack` off. `packs_vs_control` holds, per map and in total:
   - each civ with mean pack animals above 0.1 paired with itself in the control: ring tiles and claimed ring tiles, their means and how many gain;
   - `motion.claim_taken`, `motion.land_changed`, `fight.taken`, capitals fallen, games ended by conquest before the limit, and the earliest fall after the pick;
   - `supply.total.army_far` and `army_far_hungry`, and their ratio; camps lost; starving clan-turns.
   Text prints each beside its control, with no verdict.
3. A test that the group counts what a small staged world holds, and that a map run twice gives the same group. `engine/AGENTS.md` names the control.

## The one long run

`engine/target/release/sansfiat sweep --judge --json > /tmp/judge.json`, once, 6 to 8 minutes: start it in the background
with a timeout of 20 minutes, and wait for it with one call (`timeout 590 tail --pid=PID -f /dev/null`, again if it hasn't ended).
Then main's from `relay/specs/550/judge.md` (its Branch column is main today).

Then two short ones on the finished engine, as their headers say: `packs.rs` with `SMALL=12` (`off on`, 15 s) and `led.rs` (`off on`, a minute; `SMALL=12` plays the held-out maps, whose readings are in `canvas.md`).

Write `relay/specs/551/judge.md`:

- each bound of AC3, AC4 and D4 in `relay/specs/551/checks.md`, its reading, and whether it holds;
- AC3's claimed tiles taken over the seven maps, the twelve, and the 19 together; the led civs that fall, beside the control;
- the paired table by civ; the totals beside the control and beside `probe.md`;
- the general scores beside main's: Standing, lead changes, swings, spread, orders, clans, people and land changing hands, camps lost, starving; panics and digest mismatches;
- anything that moved against the piece, plainly.

`engine/check.sh` passes.

**Yours from `checks.md`** (you measure; build-4 made them hold):

- AC3: Against the control, the sweep with animals carrying nothing, civs with pack animals hold more ring tiles (decisions), and more tiles are taken or more games end before the limit (doubt).
- AC4: R's hungry army-turns outside the capital's ring fall from main's 32%.
- D4: The planner uses both.

Commit as `#551 build-5: the pack control and the readings`.
