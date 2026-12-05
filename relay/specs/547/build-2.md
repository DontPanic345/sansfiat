# build-2 · Easel · The rule, Standing and two stage proofs

Build-1 leaves the fixed Reach player and `judge-main.json`. The two layouts and real
play orders in `relay/specs/547/probes.md` were measured with these rules in place.

## Turn and allegiance

- Add a `win` step after `claim` and before `over` in `world.rs`. Run in the playing
  phases with fighting enabled. Use surviving camps (`u.camp()`, positive people with the
  engine's existing epsilon) and only `u.home`. Build the set of distinct civs at each camp
  home once and visit clans in id order. A sole civ acts once on every resident clan.
  Rivals on the same home block one another, even if the combat rule awarded one of them
  the tile. A zone alone neither wins nor blocks. Scouts do neither.
- Unaligned joins (`come`, `By::Army`, joined count and event). Same civ stays. Rival
  becomes unaligned. Reset `drawn`; retain earned leanings and gifts. Record
  `Freed {by, from, turn}` on the clan, stamped with the event's engine turn. Emit
  `ClanFreed` with clan, tile, old civ and freeing civ (`other`), note the participants
  and alert the old civ. Clear the record on every join. A daughter starts without one.
  Keep event and save serialization coherent. Put the release type and military resolver
  in `core/src/leaning/army.rs` if splitting from `leaning.rs`; the 735-line `clans.rs`
  needs just the field and its initialization.
- Fade and earn leaning as before. A release is visible at that turn end. On subsequent
  turns, a still-unaligned released clan joins the sole occupying army, else it joins the
  strongest qualifying civ by the usual market rule, including on claimed or contested
  land. Reuse the existing unaligned join decision. Resolve it for released clans after
  occupation so a market join cannot erase the first frame or repeatedly prevent the second
  turn from winning. All other market decisions keep their timing. In particular, a clan
  freed on T1 can join by trade on T2 if the army marches off. The marker gives provenance,
  never exclusive rights or a countdown.
- Remove `leaning::land` from ordinary leaning, claim orders, the claim step and
  settlement founding. Keep the quiet first-claim assignment at civ founding and its
  truthful reason. A quiet founding join is never reported as a military win. Preserve
  existing off-own-land defection by leaning, its daughters, threshold and ties.
- Every clan on the tile is eligible, including the designated clan of a standing civ.
  `civs::found` can designate one away from the capital. `civs::repair` and
  `units::muster::home_clan` currently check only that the old id exists. Validate its
  allegiance and use the existing biggest-aligned fallback; check between turns too.
  Keep the capital in place. Put replacement selection in `civs/own.rs` if growing the
  662-line civs module. Capital loss stays in combat. The former capital's resident clans
  can now join there on the fall turn, while an unattended remote clan stays unaligned.
  Update those two distinct holds in `siege-and-fall` and keep its other fall checks.
- Remove land from Standing in `stats.rs` and its callers. Keep every civ's zero entry,
  both kinds of units and every unaligned person in the denominator. Remove obsolete
  Standing land parts from `judge{,_scores}.rs`, `sweep_{judge,total,text}.rs`, solo,
  wasm, `model.js`, the civ tooltip and its consumers/tests. Preserve the separate land
  scores and the four end-turn comparisons. In `judge::Watch` use the existing event
  cursor for military wins, releases and leaning joins. Drop the inferred land/wait
  counter. Add the feed kind to the page's registry and data pins when extending events.

## What proves the rule

Add exactly two stage tests at the end of `stage_test::LIST`. Use the measured coordinates,
orders, packs and timings in `probes.md`. Save any generator in this directory. Both list
pins (`www/check.mjs`, `www/play/tests.mjs`) follow the list.

- `army-wins-a-clan`. T1 Red stands at N, wins N and holds P with P's clan still
  unaligned. Show Red's share with a `standing` comparison fact using `stats::standing`.
  T2 Red stands at R, N is still Red's, R is freed from Blue by Red. T3 R is Red's.
  Check the events and the clan on the actual tile. If using `events.thisTurn`, fix its
  reader to compare the event stamp with the turn just completed (`Run::step` has already
  advanced `w.turn`). Put new score facts/readings in `stage_fact/standing.rs` if adding
  to the 601-line reader.
- `nobody-wins-a-shared-home`. For both turns assert *both* camps stand at X, Gold's
  scout stands at S and the two live clans remain unaligned. End at T2.
- Fast regressions cover shared homes with multiple clans and same-civ armies, a
  neighbouring rival zone, capture after a gap by a third civ, a freed clan joining
  through qualifying leaning, the two-turn win even with a qualifying lean, and removal
  of stale provenance on joining. Check the designated-clan case, play-on, no-fight,
  and the exact Standing numerator before/after a raise. Reuse or replace existing
  land-alignment tests. Preserve the levy, land capture and fall assertions those tests
  also make. Update incompatible outlook and page test expectations in this step so it
  passes independently. Build-3 owns the final Reach line and panel wording.
- Run a real small 2 Red game with the ordinary planner and record the order, turn,
  clan ids, civs and Standing in `relay/specs/547/rule.md`, beside the stage results.
  The march to tile 155 in `probes.md` is the measured route. Inspect the actual save
  (`state.civ` is the clan's allegiance until build-3 fixes top-level inspect).
  Build-4 takes the rule-only sweep before editing the planner.
- Update `SAVE_VERSION`, replay/cross-build pins, and the engine map if needed within
  its 8192-byte budget. Run `engine/check.sh` whole once.
