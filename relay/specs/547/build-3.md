# build-3 · Easel · The clan in the player's view

Build-2 leaves the rule, `Clan.freed {by, from, turn}`, military join and release events,
and two stage tests. `rule.md` and `probes.md` give the inputs for a real encounter on
small 2. This step makes the player's views agree with the world.

- In `core/src/outlook.rs`, replace the claim-to-clan part of `Reach`, `any` and
  `reach_line` with the soonest reachable clan home that a live army can act on. Use legal
  camp movement, reachable path cost/turns from that army, then one turn end there for an
  unaligned clan or two for a rival's. Arrival is the first such turn end. Break equal
  walks in favour of the one-turn clan, then deterministically by id. Multiple clans may
  share a destination. Prefer an available uncontested home. If another civ's camp stands
  there, say what must clear before it can be won. Check occupancy by camp homes, regardless
  of which side holds the combat tile. Preserve gift and rival-land advice. When already on
  the home, say stay/end turn (halt a pending march if needed). With no army, name a legal
  raise and reachable home when possible, otherwise give the actual missing condition.
  Do not advertise a military capture in a no-fight game. Keep the historic `claim_to`
  query for `script::Reach`. `units::path_between` and `units::turns` are public; the
  planner's path cache is private. Avoid repeated full searches from the same origin where
  a shared path-cost reading suffices.
- CLI `view.rs` / `view_land.rs` describe the new rule. Keep the claim order as a land
  order, remove the old claim and dropped-tile promises, including the market-clans header.
  The current largest-clans and market lists omit most clans. Make *every* clan's allegiance
  readable, for example with a compact roster grouped by civ (including unaligned), and
  give a home, clan id and freeing civ for the fresh release, even outside the led market.
  The Reach action must be issuable as printed. Keep the ordinary economic detail.
- In `core/src/inspect.rs::subject`, a clan's **top-level civ is currently tile_civ**.
  Return the clan's civ and its freed provenance alongside the full state. Land ownership
  stays queryable via tile inspect. Both native and wasm inspect this same core result.
  Check a mismatch between land and allegiance, including an unaligned clan on claimed
  land. Use the event's stamp: the just-completed release has `freed.turn + 1 == w.turn`.
- Carry provenance in the wasm clan view. The clan panel names its actual civ and explains
  a known reason honestly (founding, army, gift or trade). Never infer army or market
  allegiance from the tile. The cloth/circle follows the same civ, pale while unaligned.
  Immediately after release, say who freed it, and for the freeing player “one more turn
  here makes it yours”. Name the rival when the player lost it or watches. On the next
  turn suppress the fresh cue, including when the army left and provenance persists.
  Preserve the clan's work and levy. Update the Reach tooltip, feed kind and its selectable
  clan, “mine” filters and relevant data checks. Put clan-panel changes in
  `www/panels-clan.js` if extracting from `panels.js` (currently 590 lines).
- Add `www/play/win.mjs` to `all.mjs`. Use Move to… and End turn on the page to win an
  unaligned clan, leave it, free a rival's clan and finish the capture. Verify the world
  at each point, immediate panel text, visible feed and inspect. Use the measured first
  stage layout in `probes.md` with AI disabled as in the Tests screen, or the measured
  real opening. Pair a release screenshot showing the panel with the feed entry. Save in
  `relay/specs/547/` and name the files in `views.md`. Exercise the expiry case with
  a short panel/CLI regression if the same script does not march away.
- In `relay/specs/547/views.md` record small 2 Red's actionable Reach line at the pick
  and after raising, and the CLI and page's readings of the real release, with the saved
  game's turn and clan id. A staged save cannot reproduce a real pick in the CLI. Use the
  real seed and recorded orders for that comparison. `engine/check.sh` passes whole once.

The canvas judges the words on the page while playing. The Reach control and the simulated
world remain identical to build-2 for its rule-only sweep.
