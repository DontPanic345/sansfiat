# Jobs and trade review

## The player’s lever

Small 2, Gold, turn 300. Clan 134 is Blue’s, attends festival 35 and has a buyer at 36. Gold can claim the interior without taking either market or any of the clan’s own territory. With tiles 179, 205 and 204 claimed, the next turn shows a cut at 204 and no trading days. With the same starting turn and no order, the clan delivers salt and earns 0.443 food. The page replay reaches +200, including the sale of traced salt by clan 306 and the buyer’s lot from source 697 through markets 291 and 114. The two clock samples show salt moving out and four foods moving back between the festival tiles. See page.md and page/readings.json.

## Corrections after QA

- A learned return multiplies the earlier daily rate by the days paid, then limits it by the load actually exchanged. Giving an empty load a minimum of 2% made a remembered gain survive repeated trips that exchanged nothing. The review removes that minimum. In a fork of QA’s medium 9 at turn 327, clan 100 spends the same 6.011 days on turn 328, offers nothing and gets nothing on both runs. On turn 329 the old rule devotes 30% to market 26. The correction ends the route. The old rule reaches 45% at turn 340. See review/return.txt.
- The five-trip learning period is a rule. New routes still use the market estimate during that period, and can give an empty trial more days. Once learned, none of 59 empty routes continued to the same market next turn in fresh games through turn 600 on medium 9 and small 404. Clan 19 on small 2 shows the opposite case on the page. Its return justifies raising its share from 5% to 10%, then it returns to 5% as its spare salt runs down. See review/watch.rs, review/watch.txt and page/share.png.
- The clearing built each owner’s row but discarded the record whenever the market could make no sale. A visitor then disappeared from the market panel. It now keeps the zero-net rows. On small 2, clan 19 appears at 32 even on a turn when it buys and sells nothing there. All 3,155 paid route-turns on medium 9 and small 404 have exactly one owner row at each end. Neither failed exchanges nor a zero-net row contribute to the trade count.
- The save version is 50 because the corrected share moves the game. The two led QA games and their judgements belong to version 49. The branch’s no-trade control is switched off from world creation, and the comparison uses main’s saved full judge at 263a1d2.

## Scope and remaining faults

The bounded clearing moves goods between owners from their current balances. Each load fits the same walkers, and the trader’s job contributes no harvest. Keeping the festival separate from the trading destination preserves who attends a feast, owes levy or trades people. The protocol for the walk uses the line’s ground holder and endpoint exemption. A detour within reach keeps the route open. A rival host and a vanished market end it for separate reasons.

A share moves by five percentage points, competes with the land after nursing, walking and brewing, and starts from wares already owned. The route must improve nutrition by 0.002 per person. A dropped unprofitable route rests three turns. The far market is within a 20-day round trip and a trader’s bids at home spend at most a tenth of its offered food. These are rules a later tuning pass can revisit. A full-time clan is demonstrated in the stage on poor ground. The piece specifies no quota for that job in ordinary play.

Four of the seven retro maps went into tuning despite the build brief. QA’s separate thirty seeds establish the direction of the effect before the review correction. The full-share stage’s terrain and buyer changed during tuning to make both loads affordable. The claim replay and the changed seed in the unrelated occupation script still exercise the respective player actions.

QA’s empty departures and extreme prices remain. Medium 9 on the review engine has 241 empty offers in 1,856 route-turns. Its obsidian price goes outside 0.01–100 on 671 market-turns, against five with trade off. Those thresholds describe the reading. Neither is a rule for clearing the market. QA’s two fixes have the repros in qa.md and review/prices.txt. The unforced duration of routes and hunger remain visible in judge.md.

In QA’s ordinary led games, Gold on small 2 reaches 20.7% Standing against 8.5% idle. On medium 9 it reaches 25.5% against 4.7% idle. Both use armies to win clans. Neither player claims across a route. The paired page claim proves that the player can cut trade. Its effect on the player’s Standing was not isolated.
