# build-2 (easel): the rule, Standing, and the stage tests

Read `relay/specs/547/spec.md`: "The rule", "The stage tests" and decisions 1 to 7. They are exact;
build them as written. build-1 left the Reach control and main's sweep (`judge-main.json`).

## What to build

1. **`leaning::win`**, a `TURN` step named `win` right after `claim` in `world.rs`, as "The rule"
   says: the tile test (decision 1), the three cases, the civ's own clan left alone, a freed clan's
   leanings, gifts and `drawn` cleared, `Clan.freed` (`Option<Freed { by, from, turn }>`,
   `#[serde(default)]`, in `clans.rs`), cleared in `come` whenever a clan joins a civ. `By::Land`
   becomes `By::Army` (`events.rs`: "won by {civ}'s army"). `EventKind::ClanFreed` with its text
   ("Red's army freed clan 12 from Blue at (q, r)") and the notes. Update `leaning.rs`'s header.
2. **What goes:** `leaning::land` as a turn rule. Remove its calls from `lean`, `claim::step`,
   `settle.rs` and `orders.rs`; keep a founding-only form for `civs::found` (decision 2). The
   `leave` part of `lean` keeps its "off its civ's land" condition. Fix the comments that say a
   clan changes civ with its tile (`claim.rs`, `outlook.rs`'s header, `civs.rs`).
3. **Standing:** `stats::Parts.land` goes, so `standing` is clans' and units' people over everyone's.
   Follow it through: `judge.rs` (`land_200`, `on_land_200`), `cli/src/sweep_judge.rs` (`SoloGain`),
   `sweep_total.rs`, `sweep_text.rs`, `web/src/lib.rs` (the civ panel's parts; `www/panels.js` reads
   them for the Standing tooltip, so keep what it reads coherent). The motion line's "N on a civ's
   land after M turns there" becomes clans won by an army and clans freed (from `ClanJoined` with
   `By::Army` and `ClanFreed`); find where it is counted (`judge_scores.rs`).
4. **Alerts:** `ClanFreed` is an alert for the civ that lost the clan (`world.rs`, where
   `ClanJoined` and `ClanLeft` are).
5. **The two stage tests** as the spec says, in `core/stage/`, in `LIST`. `www/check.mjs` and
   `www/play/tests.mjs` pin `LIST`'s names: add the two. Write them with a generator under
   `relay/specs/547/` as `relay/specs/546/gen-land.py` does; read `relay/specs/546/notes.md` (feed
   the clans, a hold `at 0` is never read, a refused order stops the run).
6. **Tests the rule breaks.** `core/tests/leaning.rs` (`a_home_on_a_civs_land_makes_the_clan_that_civs_the_same_turn`
   and its neighbours), `core/tests/claim.rs` (`a_clan_on_the_civs_land_is_its_own...`,
   `raising_an_army_leaves_standing_as_it_was_and_an_unaligned_clan_on_the_land_counts_toward_it`),
   `core/tests/stats.rs`, and any other. A test of the replaced rule is rewritten to the new rule
   (a claim leaves the clan unaligned; Standing ignores land) or deleted where a stage test now
   holds it; a test of a detail stays. Add Rust tests for the details the stage doesn't show: a freed
   clan's leanings are cleared and it doesn't rejoin its old civ in `lean`; a civ's own clan isn't
   freed; a rival's zone on the tile stops the army acting; `freed` is cleared on joining; with
   `Config.fight` off nothing is won. Page scripts the rule breaks (`www/play/*.mjs`: a camp that
   now wins a clan it walks over, a claim expected to bring a clan) are retuned to the new rule,
   keeping what they check. Leave the view's wording to build-3.
7. `SAVE_VERSION` and the pins in `cli/tests/save.rs`. `engine/AGENTS.md`: the stage line if needed
   (it is near its cap; trim first).

## The rule's run

After `engine/check.sh` passes, run `sweep --judge --json` and the text form into
`relay/specs/547/judge-rule.json` and `judge-rule.txt` (today's planner under the new rule: the
canvas's starting point). Write `relay/specs/547/rule.md`: the totals beside `judge-main.txt`'s
(Standing top and aligned at +200, doubt, motion with the new counts, the led and Reach rows' means,
the three named Reach games, health). Health must hold: 7 of 7 pre-games by centres, no panic, no
digest mismatch; a change there is a bug to fix before you finish.

**Done:** the two stage tests hold; `engine/check.sh` passes; `judge-rule.*` and `rule.md` are
committed. Don't change the planner, the Reach line or the views' words.
