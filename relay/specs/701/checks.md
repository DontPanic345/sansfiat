# Piece 701 checks

## Goal

As a player, I win a clan by sending a warrior to stand on its home, and I can see on the page and in the text view which civ each clan belongs to and when one more turn will make a freed clan mine. The AI wins and defends clans the same way.

**Step:** whole

**Page:** Lead Gold on small 3. Raise two warriors and march to Red clan 54. Select the home on each change. Compare the same start with the army held back.

**Support:** page.jsonl and the two text-game judge reports. The watched armies and the planner regression cover the other side of the encounter.

**Met:** Gold is named as liberator on turn 181 and owner on 182. Red frees the clan on 183. In the control the owner stays Red.

## AC1

An army that ends its turn alone on an unaligned clan's home makes the clan its civ's.

**Step:** whole

**Page:** On small 2 march to tile 97 and end turn 284.

**Support:** claim-and-leave.json, clan 49. Compare its owner before the march.

**Met:** The clan changes from unaligned to Red with Red’s warrior on its home.

## AC2

An army alone on a rival's clan makes it unaligned on the first turn and its own on the second.

**Step:** whole

**Page:** On small 3 march Gold to tile 128 and end two turns there.

**Support:** page.jsonl and the army-wins-a-clan stage.

**Met:** Clan 54 is unaligned on 181 and Gold on 182. An immediate switch to Gold fails.

## AC3

An aligned clan stays its civ's after the army leaves.

**Step:** whole

**Page:** After taking clan 49 on small 2, move the army off tile 97.

**Support:** claim-and-leave.json and turn 4 of army-wins-a-clan.

**Met:** On turn 285 the army is on 98 and clan 49 still belongs to Red.

## AC4

Claiming land alone no longer makes a clan anyone's.

**Step:** whole

**Page:** On small 2 paint tile 307 and inspect clan 429 before and after the order. Advance the turn.

**Support:** claim-and-leave.json. The scout-and-claim stage holds the newly claimed tile through the end of a turn.

**Met:** Red holds the land and clan 429 stays unaligned.

## AC5

A tile two civs' armies stand on, and a scout, align nobody.

**Step:** whole

**Page:** Watch small 3 on turn 184. Red and Gold share tile 83 and clan 41 stays Gold. On small 2 watch the scouts, then play only-unopposed-armies-win-clans on the Tests screen.

**Support:** homes.jsonl records 71 scout-only clan-turns and one contested clan-turn. See also stages.jsonl and occupation_acts_on_every_home_once_and_a_contested_tile_aligns_nobody in core/tests/leaning.rs.

**Met:** Both opposed armies survive. Both the contested clan and the clan on the claimed scout tile remain unaligned.

## AC6

Standing counts aligned clans and units, not land.

**Step:** whole

**Page:** Compare the top-bar Standing to the sum of aligned clan and unit populations divided by all people on every turn of both small 3 openings.

**Support:** page.jsonl contains both fractions. claim-and-leave.json holds the before and after of the claim and the raise.

**Met:** The fractions agree within 1e-12. Painting a home and transferring one person into a unit each preserve Standing.

## AC7

The rules are shown on one or two stage tests.

**Step:** whole

**Page:** Open Tests and play army-wins-a-clan and only-unopposed-armies-win-clans to their ends.

**Support:** stages.mjs reads the core verdicts from the page into stages.jsonl.

**Met:** Both show Passed with every hold held.

## D1

At the end of a turn, a civ's army on a clan's home tile, with no army of another civ on that tile, acts on every clan living there. An unaligned clan becomes that civ's. A rival's clan becomes unaligned. So winning a rival's clan takes two turns, either both turns in a row or with time between them. A clan of the army's own civ stays as it is. Only the army's own tile counts, not the rest of its zone. A scout aligns nobody.

**Step:** whole

**Page:** Watch clan 54 through Gold’s arrival and Red’s return on small 3, then play both stage tests.

**Support:** zone.json records clan 20 unaligned on tile 76 while Red holds it from 97 on turn 285, then Red on turn 286 when the same army walks onto 76. See also page.jsonl, stages.jsonl, homes.jsonl and the shared-home regression in core/tests/leaning.rs, which removes the army for a turn between freeing and winning.

**Met:** The civ and freed_by fields follow the sole occupying army. A contested home, zone alone or lone scout gives neither side an occupation.

## D2

A clan stays aligned after the army leaves. It changes only when a rival's army stands on it, when it leans and joins as below, or when its civ falls.

**Step:** whole

**Page:** Follow clan 49 after Red marches away on small 2. Watch clan 54 as Red returns on small 3.

**Support:** claim-and-leave.json, page.jsonl, the leaning regressions and the capital-fall stage.

**Met:** Clan 49 stays Red after departure. Red’s arrival frees clan 54 from Gold.

## D3

A clan whose home is on a civ's land is no longer that civ's because of it, and no longer changes civ with its tile. This replaces clans.md Decided 2 (#352) and war.md Decided 4.

**Step:** whole

**Page:** Paint the previously unclaimed home of clan 429 on small 2. Inspect it through the following turns.

**Support:** claim-and-leave.json and only-unopposed-armies-win-clans.

**Met:** The clan’s owner stays null when the land becomes Red and after Red loses the tile.

## D4

Leaning stays as clans.md Decided 3 has it. An unaligned clan leans by gifts and trade at a civ's market and joins the civ it leans to most, wherever its home is. That includes a clan an army just made unaligned.

**Step:** whole

**Page:** Lead Gold on small 2. Give 10 with Keep at zero. By turn 283, clan 449 joins by gift on Gold land with no army on its home. In the default-gift control it stays unaligned.

**Support:** market.jsonl records both runs. The regression a_freed_clan_can_join_by_its_trade_even_on_another_civs_land sets up the harder case, with qualifying trade leaning when an opposing army frees it. The gift and trade tests exercise both causes.

**Met:** A qualifying unaligned clan joins its strongest civ. The freed marker clears even when the join happens on the freeing turn.

## D5

Standing is the people of a civ's aligned clans and of its units, over the people of every clan and unit. Unaligned clans on a civ's land no longer count (the `land` part of `stats::standing_parts` goes). Units still count, so raising an army neither wins nor loses Standing (vision #101).

**Step:** whole

**Page:** Read the population of each clan and unit on small 3, then compare the independent share to Standing. On small 2 paint a loose clan’s tile and raise a warrior.

**Support:** page.jsonl and claim-and-leave.json. The first three small 2 readings are on the same turn.

**Met:** The reported and counted fractions agree, and all three small 2 readings equal 0.1291696092250113.

## D6

The AI and its planner (`units/ai.rs`) play by the new rule, and makes clever strategic decisions about which clans to take and which to defend.

**Step:** whole

**Page:** Watch the AI on small 3 and read the armies’ reasons and the clans’ join events. Lead Gold there to see Red answer a lost clan.

**Support:** watch.json, page.jsonl and the planner test a_supplied_army_values_people_and_protects_a_threatened_home_outside_the_claim. The test gives it a smaller prize closer to home and then a rival headed for its clan.

**Met:** A supplied army chooses the larger return and holds a threatened home. On the played map Red intervenes at clan 54 on turn 183.

## D7

The page and the text view show each clan's civ. A rival's clan that a warrior made unaligned this turn shows that one more turn makes it yours. `game.inspect` gives a clan's civ, and the civ that made it unaligned.

**Step:** whole

**Page:** Select clan 54 on the two turns where an army frees it. Read the Civ line and game.inspect beside the text view’s clans command.

**Support:** page.jsonl and text-opening.txt. The text game’s opening and ending scores are in opening-judge.txt and end-judge.txt.

**Met:** Civ and freed_by identify the owner and liberating army. The one-more-turn line names Gold, clears on the join and returns for Red.

## D8

`sweep --judge` runs the Reach player as a fourth control. Each civ's row gives its Standing and place beside the AI's, idle's and the piece's.

**Step:** whole

**Page:** Compare reported Standing with the small 3 page population check. The four-way, end-of-game comparison is a CLI report.

**Support:** judge.md records the sweep totals and the four Standing and place readings for Red on small 2. The report builds each civ row with the same four fields.

**Met:** Each of the 21 rows gives Standing and place for all four runs.
