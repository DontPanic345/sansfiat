# #547 A clan is won by the warrior who stands on it

Can a player grow Standing by sending a warrior to people, and can a rival make that
decision costly? The stage shows the rule. The page, a led game and the judge show what
happens when everybody can use it.

## Shape

Easel and Canvas. The first easel ports the Reach opponent and measures main before any rule
changes. The second changes allegiance and Standing and puts two proofs on the Tests screen.
The third carries that state through the text view, page, Reach advice and inspect. Each has
an observable result. The canvas has the open work, choosing how the AI values taking a
clan, holding it for a second turn or defending one elsewhere. It can change the easels in
service of play. The owner's rules for claims, combat, capital loss and market leaning's
numbers stand throughout.

## How the rule resolves

1. At the end of a playing turn, after units, combat, falls, settlement and land capture,
   and before the turn's Standing is recorded, read the **current home tile** of every live
   camp and clan. Use `phase.playing()` so Play on keeps the rule. In the no-fight control
   armies do not win clans. The pick keeps founding.md Decided 3.
2. Index camp homes by tile and distinct civ. Exactly one civ with surviving army people
   there acts once on every resident clan, including co-residents and the civ's designated
   clan. In clan id order, an unaligned clan joins it, its own stays, and a rival's becomes
   unaligned. Two same-civ camps can free a clan only once this turn. Scouts and zone tiles
   contribute nothing on either side. A winner of the fight that removed a rival's last
   army from the tile can act. If both camps still stand there, neither can.
3. Record a military join with the normal join count, event and reasons, by army. Record
   a release with its own event (`ClanFreed`, clan, home, old civ, freeing civ), notes for
   the participants and an alert for the losing player. The clan keeps `freed {by, from,
   turn}` while unaligned. Use the event's turn for the stamp. The just-completed turn's
   event is visible after `World.turn` advances. A join by any route clears the record.
   Daughters inherit allegiance as today and start without a release of their own.
4. A release ends the clan's run of being drawn away. Its accumulated leaning and gift
   contributions still fade and trade and gifts still add to them. Show it unaligned at
   the end that freed it. At the next resolution any sole occupying army can win it.
   Without one, a qualifying market leaning can win it, even on a rival's land or on a
   contested home. Resolve this competition once for a still-unaligned released clan.
   For example, run its normal unaligned-join decision after occupation, using the same
   strongest civ, threshold, tie and gift/trade attribution. Other clans keep their
   market timing. An aligned clan can still leave by the existing off-own-land leaning
   rule. An army leaving, a claim order, a settlement or a tile changing hands never
   changes the residents' allegiance by itself.
5. A capital falls under its existing rule. Its clans go unaligned. A sole army at the
   ensuing resolution wins the clans on its own tile, including residents of the fallen
   capital. Remote clans remain unaligned unless separately won. A live civ whose
   designated clan is lost uses its existing replacement rule among its remaining clans.
   A disband must not send warriors to a foreign or freed clan via a stale id.
6. Standing is aligned clan people plus all that civ's unit people divided by **all**
   clan and unit people. A scout counts for Standing. An unaligned clan contributes only
   to the denominator. A raise transfers people within the numerator. Drop the land part
   through the judge, solo comparison, wasm model and tooltip. Keep actual land, taking
   and claim scores. Count military wins and releases from their events, and distinguish
   gift/trade joins and departures.

## What the player sees

The map already colours each clan by its allegiance. The panel and text view name the
civ or say unaligned, including when its home is on somebody else's land. After freeing a
clan, the led player sees “one more turn here makes it yours”. Another player's or a
watcher's view names the civ involved. On a later turn the cue expires even if the clan
stays free. The feed keeps the event. Both inspect doors give the clan's own `civ` and
the freeing civ in `freed`. Today top-level `inspect.civ` for a clan reads the tile owner.

The Reach line replaces the claim-to-clan advice with a reachable clan home, its people
and allegiance, the army to send, its order, and the one or two **turn ends on arrival**.
If already there, say to stay. If another army stands there, the line explains the contest
before promising a clan. Preserve gift reach and the rival-land advice. Only offer to raise
and march when a raise and a route exist. The historic claim chooser stays available to
the judge. The panel, text view and tooltips must all agree about what painting achieves.

## Proof and control

`probes.md` gives main's measured Reach games, two tested stage layouts and a reproducible
seven-turn game for the builds. All build evidence lives in this directory.

- **Main.** Build-1 runs the actual M5 player on main's rules as a fourth comparison in
  `sweep --judge`. Its offers reproduce the script's timing, including repeated claims and
  refusals. Keep that policy fixed through the piece. Measure all seven maps, every civ,
  into `judge-main.json` and summarise it in `control.md`. Check the three named games
  against the accepted-action hashes in `probes.md`.
- **Rule alone.** Build-2 records the real small 2 game and the two stage outcomes in
  `rule.md`. Before changing the AI, the canvas runs the four-way sweep into
  `judge-rule.json`. The UI easel does not change the game or the historic player.
- **Final.** Build-4 records `judge-piece.json` and `evidence.md`. Use the existing
  `--floor` on main and the final report for the motion/doubt comparison (#546 notes).
  The rule-only run can use the base sweep. Archive one JSON per ruleset. A readable table
  comes from those same measurements.

| Reading | Comparison the review needs |
|---|---|
| Standing | For all 21 civs, its final share and rank when led by Reach, planner, idle, and in the watched piece. Read **each game's own result turn** and show early ends. Give mean shares, planner ahead of idle and ahead of Reach, and Red's three named games side by side on main and final. |
| Doubt | Led place changes (games and changes), lead changes and early ends under each policy. Watched lead changes, spread and swings at the judge's existing horizons, fallen capitals. Report the medium 8 Reach game's rival fight tiles taken and claimed tiles lost through captures separately. |
| Decisions and motion | Show people changing allegiance and claims taken, then military wins, releases, gift/trade joins and departures on the rule and final runs. Show one planner choice to take and one to defend or retake on real maps, including the available alternative, the order and what became of the people. |
| Health | Seven pre-games reach centres, zero panics and zero digest mismatches. |

In the M5 record Red's Reach shares are 89.5%, 51.7% and 51.9%. The accompanying 33.8%,
26.7% and 16.3% are **watched at the played game's horizon**. On current main Reach ends at
89.02%, 49.97% and 51.93%, with 0, 6 and 0 lead changes. Main's planner beats idle on
13/21, watched lead changes are 9 and spread at +200 is 0.2172. These are baselines.
Read how far the Reach advantage survives, whether the planner improves over its rule-only
self, and how often a human has reason to contest a clan. A smaller end spread alone does
not establish doubt. The sweep informs the merge verdict without a prescribed winning
percentage or a change-of-hands quota.

## What the play and review do

- **Stage.** `army-wins-a-clan` shows the neutral capture, departure, a rival's release and
  next-turn capture, the neutral home on claimed land, and Standing. `nobody-wins-a-shared-home`
  shows the two surviving rival armies and the lone scout. Both use core's verdict. The
  page script `www/play/win.mjs` presses the orders and reads the actual world and panel.
- **Play.** Lead Red on small 2. The scratch rule gives a march from 166 to 155, winning
  clan 189 on the way and freeing Gold's clan 29. Watch what the final planner chooses
  in response and what Red leaves undefended. Continue toward +60 or the end. Use the
  actual fronts if the rivals' new orders change the encounter. Describe the choice the
  player faced, the map feedback and the cost in Standing.
- **Review.** Read `control.md`, `rule.md`, `views.md`, `evidence.md`, the three sweeps
  and the play result. Run the two stage proofs and the page script. Independently lead
  Red on small 2, raise and move an army from the text view, inspect the clan on successive
  turns, and check one AI army's orders and reasons against the real-map defence case.
  Put the answer, main/final doubt and Standing, and the visible result in the PR. Append
  superseding decisions to the relevant design ledgers. Vision Decided 1 already states
  the Standing rule.

## Decisions the owner can overrule

- Design says a home on a claim makes the clan its civ's and the page advertises a claim
  that brings it. #547 replaces clans Decided 2, war Decided 4 and that advice in page
  Decided 2/4. Founding's explicit first-claim assignment stays at the pick.
- The army resolves allegiance after combat and capital loss. Every surviving camp centre
  counts on the same terms. A zone can defend land under the war rules without giving a
  clan an extra defender.
- A freed clan keeps its market ties. A sole army has the first opportunity on a freed
  home at the next turn end, and any civ's army can take it after a gap. Gifts and trade
  can take it where no army wins it. The release itself remains visible for one turn.
- The no-fight control disables military alignment. Play on continues alignment with the
  game's original result fixed.
- The fourth row compares Reach with planner-led, idle-led and watched outcomes. The same
  historical player and the same result-turn convention apply on both revisions.
- A release alerts the civ that lost the clan.

The planner's choices, numbers, and how well those choices and cues play on real maps
belong to build-4. The builds preserve the rule while searching for the answer.
