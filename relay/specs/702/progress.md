# Progress, #702 whole (sonnet medium)

Done (commits on relay/702):
- `leaning::align` (new `align` step after `claim`): army alone on a clan's home makes an unaligned clan its civ's
  (`By::Army`), a rival's unaligned (`Clan.freed`, `ClanFreed` event), own clans / civ's own clan untouched; scouts and
  two-civ tiles align nobody. `leaning::land` and every call of it are gone; leaning's leave rule now applies to every
  clan not a civ's own (it was "off its civ's land").
- `stats::Parts` has no `land`; Standing = aligned clans + units. Judge's `on_land_200` / `land_200` are gone.
- Planner (`units/ai.rs`): step 3b `clan_target` (worth = people x 1.5 if a rival's / (steps+2), halved when a rival
  army is within a step; distinct targets per army) and a clan home of its own counts as "land" for the hold-the-land
  threat check, so armies defend clans by marching on / standing on the threat.
- Outlook: reach line (b) is now an army winning a clan (`outlook::clan_to`), not a claim.
- `script::Reach` and the sweep's led games: each civ led by Auto, idle, and Reach; the row prints the AI's Standing
  and place beside them.
- Page/text: panel names the civ and why, "one more turn makes it yours", `game.inspect` gives civ/freedBy/freedTurn,
  text view lists "clans not yours".
- Stage tests `army-wins-a-clan`, `land-and-company-align-nobody`; `siege-and-fall` expects the capital's clan Red's.
- SAVE_VERSION 35 with new pins; ledger lines in clans/war/vision/page.

Open: the sweep's numbers (see sweep.md if it ran).
