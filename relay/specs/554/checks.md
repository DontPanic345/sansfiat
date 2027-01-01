# #554 checks

Start with `node www/play/live.mjs start "?size=small&seed=2&run=1"` from engine. Use `lead watch` or the led claim recipe. Review runs the seeded replay and the stages. The final turns, orders and observations are in page.md and glaze.md; judge.md holds the paired readings.

## Goal

A clan's days split into named jobs, and trading is one of them: a route between two markets that carries the clan's spare wares out and what it values more back, and produces nothing. A clan that trades with all its people is a trader. A rival's land across its route cuts it, as it cuts a line.

- **Step:** build-1, build-2, build-3 and build-5.
- **Page:** On small 2 select a trading clan. Read each named job's days, the spare ware offered, the unsold amount and the goods gained at its second market. Follow the matching route and cut in AC1 and AC2. Open the full-share stage on the Tests page and advance through a trade.
- **Support:** Read actual days and harvest beside each sale on the seeded replay. Stage full share with active buyers, then partial share and brewing. Record the count of full-time traders on ordinary maps without forcing one.
- **Met:** The route pays with another owner's goods. Only a clan whose positive working days all go to trading reads Trader. A mixed-job clan labelled Trader, an unexplained return or a productive trade row fails.

## AC1

On the page, the flow layer draws a trading clan's route between two markets, and goods move along it.

- **Step:** build-3; build-5 checks the final settings.
- **Page:** Watch all three on small 2. Select an exchanging clan, toggle Flow off and on and inspect the two markets. At the same turn and camera take two fixed clock samples. The salt or obsidian marks move out, the received goods move back, and their ends are the festival tiles. Deselect and inspect the overview.
- **Support:** The seeded page script checks the map pixels, selected clan, actual quantities and directions at successive trades. Check empty and cut routes draw no moving load.
- **Met:** Both market endpoints and the goods in motion agree with the two recorded baskets. A moving decoration on an unrelated path, a static line or motion while Flow is off fails.

## AC2

On the page and in a stage test, a rival's land across a route cuts it, and trading makes no goods.

- **Step:** build-1, build-2 and build-3.
- **Page:** Replay a legal claim from the led game in page.md and end the turn. Replay the same turn without the claim. Keep both markets, the clan allegiance and host eligibility fixed. Inspect the interior tile, previous route, cut feed and stopped loads. At an open trade inspect the row and its counterparties: gains equal others’ net sales good by good. Advance the full-share stage on the page and inspect all productive jobs and outputs.
- **Support:** Two registered stages: a single passage with and without the claim; a full-time clan on productive land with a real sale, zero production and balanced clearing. Include both market id orders. Read the same facts from a real clearing in the seeded replay.
- **Met:** The open branch exchanges, the claimed branch has no traffic and names the blocking civ/tile. Positive receipts come from other rows. A changed host, a switch for profit, an empty staged basket, or extra goods in a balanced-looking animation fails.

## AC3

In the sweep, against the control with trade off, goods are found further from their source at +200, and a larger share of trades cross from one market to another (motion). On main, 2 civ stores hold salt or obsidian, 7 armies carry obsidian, and 21 army-turns in 1,400 are fed at a foreign market.

- **Step:** build-2 and build-5 for the rule, build-3 for the page, build-4 and review for the readings.
- **Page:** On the seeded page select a clan selling a material amount of a traced ware at the far market, then inspect the buyer’s lot or click its store’s ware chain. Identify the source, previous market and distinct current market. At +200 inspect a store holding the ware away from a source and locate that source on the map. Read that map's two distance means beside the same seed with trade off.
- **Support:** Final seven retro maps, each from creation with only trade toggled. At +200 compare the equal-map mean of each good’s existing mean_steps_200. Pool crossing seller rows over all changed rows across maps over +1…+200; also show both counts and share at +200. Report volume, ware-sale share, historic 2/7/21 and current main control alongside. Keep zero denominators visible.
- **Met:** The page links an actual resale to two different markets. The sweep puts each good farther out at +200 and a larger share of trades crosses over the watch and at +200. A primary-only lot chain, one good masking a retreat by the other, or a gain only among ware sellers fails.

## D1

The clearing builds every row one way: one row per owner, with what it brought, what it kept and its worth. A clan is listed in every market its routes reach, so a trader sits in two (`relay/retro/m5/architecture.md` §4.3). The clearing moves to its own file.

- **Step:** build-1 for rows, build-2 for membership, build-3 for the page.
- **Page:** At an open trade on small 2 select the home festival and the far market. Find the same owner once in each, inspect its brought, kept, worth and resulting allocation. Inspect another owner present at the same clearing.
- **Support:** Read markets/clearing.rs and its callers. Core fixtures reconcile clan, army and capital rows, lots, stalls and both market orders. Build-4 compares no-trade digests to main.
- **Met:** Both panels list the same clan in the appropriate role and each row accounts for that owner’s balance. A duplicate, a missing visitor, double posting or a special second clearing fails.

## D2

Trading is a row in the jobs table. Its share follows what the route returns a day, like any job.

- **Step:** build-2, build-3 and build-5.
- **Page:** Follow a small 2 clan across successive decisions. Read its recorded net return and days, return per day and job shares. Record the two actual decisions on either side of a price or walk-cost change, with the reason for keeping, raising or lowering the share. Include the initial estimate and its replacement by observed returns.
- **Support:** A jobs test changes route cost at equal proceeds, then changes the proceeds at equal cost. The route competes with the same other jobs in both cases. Sum charged job days against the available budget.
- **Met:** Named trade days respond to what a day on the route brings, with the given reason and learning period. A fixed allotment, gross sales presented as gain, or a share disconnected from actual days fails.

## D3

A route is cut as a line is, by a rival's land across it.

- **Step:** build-2 and build-3.
- **Page:** Use AC2’s paired page orders and inspect the blocked interior tile. On the Tests page open a passage with an affordable detour; the route takes it and the marks follow it.
- **Support:** Use the line’s walkability and holder rules on both a line and a route between the same endpoints. Cover rival land, rival-held neutral ground, own army holding rival land, neutral clan, endpoint exemption and detour outside reach.
- **Met:** The claim cuts the route only when no legal path remains within reach. A cross on unclaimed ground with no rival army or an illegal straight-through or unnecessary cut with a usable detour fails.

## D4

A clan's second festival is a trading route. This ends `goods.md`'s #356 clause that clans don't walk to a second festival. The review rewrites that line.

- **Step:** build-2 and build-3; review revises goods.md Decided 4.
- **Page:** On small 2 inspect the ordinary route and the Trades row, then select both markets. After a land cut inspect the original festival and the now inactive second walk.
- **Support:** Check that every trading clan has exactly one primary festival and one distinct trading destination and no visiting clan counted twice in people, levy, feast or gifts. Review reads the revised ledger beside the surviving levy and pay path.
- **Met:** The second market is reached through the trading job; losing it leaves the ordinary festival visible when that festival still pays. Two ordinary festival memberships or the old ledger prohibition fails.
