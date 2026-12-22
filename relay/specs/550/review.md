# #550 review

Hold D1. On small 6 the review reads clan 283’s exact store instead of QA’s threshold of 0.01 animals. It goes from 2.3092559 at +7 to exactly zero at +8 and stays there through +200. Its share is 0.2 at +8 and 0.1 at +50, +100, +150 and +200. Its field share is zero at each reading.

The cause spans three rules. Routes spend days before herding. At zero carrying capacity the harvest may take the last animal. The notch then prices a steady herd, even when the clan has no breeding stock and cannot start another herd while its share is positive. Simply resetting the share would open another wild start. QA finds 195 take-ups abandoned on the following turn, with 465 animals credited on those starts. The choice is whether a clan keeps breeding stock through a turn without grazing days or actually loses it and must acquire animals before herding again. That choice affects harvest, trade and the Standing comparison.

## The page

At fit zoom on medium 9, dark beasts with pale edges stand along the red and gold territories. The clan panel gives the exact reading to one decimal place. The layer previously gave even an empty herd one beast and accepted a home tile claimed by another clan. It now draws positive stock on the same claims eligible for grazing. The panel still reports an empty stock to the player.

## The spec against the design

Only a civ’s clan can take up herding. A freed clan can keep an existing herd. Three claimed tiles with grazing room qualify, including poor grazing on forest or desert. Widening the radius represents walking during the year. Gathering gets the days a small herd leaves free. These choices produce the wide, thin pattern in the watch games. Scoring relocation with the larder is consistent with protecting breeding stock. Animal food outside a herd spoils as other food does. The living count and the text view distinguish herders. Pack animals remain a later piece.

The stage’s numerical checks encode the agreed game rules: an established herd on this stage rises to half its capacity, stays below capacity and gives no days to fields. The wide-land stage requires an actual tile three steps out while the farmer stays within two. The sweep’s classification threshold is a measurement choice: under a tenth of days in fields in the control at +200. The acceptance comparison requires more than half of these civs to gain and their mean gain to exceed its standard error. Market-turns count actual clearing volume. Animal share measures food harvested, before meals or trade.

The older field comparison and the herd comparison answer different questions. The finished fields group uses the farming share in the run *with* herds and pairs terminal Standing against no fields; the herds group fixes its cohort in the run *without* herds and pairs window Standing against no herds. The probe’s +0.022 is from a different simulated economy; it is not the expected output of the finished engine. The finished fields result is +0.052 for the eight farming civs, six gaining. The no-herds terminal readings agree with the probe to 0.0004. A particular later divergence on a seeded map cannot be attributed to a single code change from those endpoints.

The design ledger records protecting breeding stock from the levy and festival. The zero-capacity rule and restarting remain open. The owner’s ten other lines have evidence in page/readings.md, qa.md, stages.md and judge.md.
