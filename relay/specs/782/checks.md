# #782 checks

The issue has no Decided lines. F1–F7 follow the issue order. Write the observations in `relay/specs/782/readings.md`, with the page script alongside. The review runs the script. The negative-control decision for AC1 is with the owner.

## Goal

Every `fix` finding of M6 below works as the line it names says.

- **Step:** build-1.
- **Page:** Use `engine/www/play.mjs`. Start a fresh game for each seed and role. Watch medium 9 (pick 294) and small 2 (pick 281). Lead Red on medium 8 (pick 280). End turns to the stated turn. Record the ID, before and after values, selection and actions. Where later turns diverge, use the same event on the same seed and report both turns.
- **Met:** Each of the following must hold.
  1. On medium 9 follow clan 75 from 311 to 312. Inspect herd work and breeding stock and select its Herd row. A stocked herder with no herding work keeps breeding stock through harvest. Hunger can eat its lean share. Failure is the whole stock going into the harvest. Separately start the empty-stock stage on the page and advance to the next job choice. Its herding share drops or it acquires real stock.
  2. On small 2 follow army 468 across a loss (try turns 300–301). Record positive animals before the loss, people and beasts after it, and verify the army stays within `PACK.each`. On the stage put an already over-cap packed army on a supplied store line and advance through loading. Inspect both ends. The store receives the entire excess after wear and the army pays keeping on the animals left. A capped carry display with surplus animals still held fails.
  3. On medium 8 select scout 747, press Route to… and click 212 from 1184. The known route includes trails to lay and both routes show turns. Save the led game from before the order and send the same order through `sansfiat play --game` under a deadline. Check the costs and turns against the panel. A frozen text view fails even if the page answers.
  4. In a fresh medium 8 game open Red's Gift row. At the pick it names market 89 at (10, 11), five walk steps from the capital. Select scout 747, issue Move to that market and check its destination. Compare the named cost with the minimum over eligible foreign-clan markets and all Red's stores using independent path queries. Also run `www/play/gift.mjs` with the nearer market across the sea. An unreachable, more expensive or wrong-length walk fails.
  5. On medium 9 inspect clan 557's share, home, destination, offer, worked trade days and route history at 297. End a turn and inspect it again. That empty route loses its share at the next choice. Check the same route pair for every empty result or stay over the run, including a route still on trial. A new destination is a new choice. A continuing empty pair credited with earnings or more days fails.
  6. Select medium 9 market 350, end through 295–297, and inspect obsidian, salt and the visiting rows' offers and net trades. Record an actual exchange of obsidian and both sides of it. On main obsidian goes from 3.00 to 26,667.69 in one turn. Match the staged constrained and unconstrained prices for identical posted supply. Shrinking a return must preserve the full-offer quote, per-good conservation and both load limits, including with competing visitors. A quiet price caused by eliminating the trade fails.
  7. On medium 9 select clan 75 at 295 and 557 at 297. The first pays days and carries wares to 160. The second stays and works. Inspect the job breakdown, offer, return and visitor row. A paid trip with no outbound load fails even if it brings something back. Over the 16 maps every paid trip carries wares by the finding's own measure (`weight(offer) > 1e-9`). Check that paid nonempty trade survives on each map.
- **Support:** Seven stage repros, plus the watch from the pick to +200 on the seven retro seeds, small 48 and small 200–207. Compare with main in `cases.txt`. Count empty herders and over-cap armies, track the same empty route to its next choice, count paid empty trips and log the first offender. For prices report high and low obsidian separately and visitor supply, alongside market 350's actual sale. The historical “past 100x” count includes prices below 0.01 as well as above 100. Both counts and the judge are supporting readings. Neither a percentage allowance for empty trips nor an aggregate price band settles a finding.

## AC1

Each finding's repro is a test on the stage that fails on main and passes here.

- **Step:** build-1, subject to the owner's baseline decision.
- **Page:** Play the seven cases above. Correlate each failing stage assertion with the corresponding trip, gift, herd, army or route in the page evidence. For the text hang the test calls the text renderer after the same order the page shows.
- **Support:** Run the same repro and assertion on the piece and a clean c55761c. Record the fixture, command, revision, observed values and assertion result for each. A compilation error, incompatible save or missing stage fact proves no behaviour. Test helpers may be brought over on their own. F3–F5 already work on c55761c. Historical QA controls for them are listed in `spec-review.md`.
- **Met:** Every repro fails its behavioural assertion on main and passes on the branch, and the page shows the corresponding working case. A green main row leaves AC1 unmet as written. If the owner changes the baseline, quote the amended line here and in the brief and record both current-main and historical results.
