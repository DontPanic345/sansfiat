# #550 review

Merge. This review ran on Claude, the vendor that built the piece.

## D1: the herdless herder

QA found D1 partly met: a herd could be taken whole, and the clan stayed a herder with no animals for up to 193 turns,
unable to breed, start again or farm. The loss itself is #342's spec, which D1 says stands (item 5: with no herding days
the herd falls to 0). No spec has a clan herd nothing. `herds::notch` now gives up the whole share of a clan
with no animals left, with a note ("gave up its herd: no animals are left"); from the next turn it farms or starts a herd
as any clan does (commit 58ec31a, test `a_clan_whose_herd_is_gone_is_no_herder_and_may_start_again`).

Seven retro maps, all AI, pick to +200 (`review/herdless.mjs MAP SEED`; before is `qa/emptied.md` and `qa/flap.md`):

| map | herder clan-turns | with no animals, before → now | longest run, before → now | take-ups, before → now | given up the next turn, before → now | animals those handed out, before → now | animals harvested, before → now |
|---|---|---|---|---|---|---|---|
| small 2 | 3587 | 223 → 10 | 192 → 1 | 95 → 135 | 28 → 67 | 67 → 178 | 3251 → 3630 |
| small 3 | 2571 | 0 → 0 | 0 → 0 | 32 → 32 | 1 → 1 | 2 → 2 | 2593 → 2593 |
| small 6 | 4275 | 214 → 7 | 193 → 1 | 141 → 129 | 35 → 53 | 84 → 122 | 3715 → 4814 |
| small 9 | 4153 | 4 → 3 | 2 → 1 | 90 → 90 | 33 → 33 | 74 → 74 | 5370 → 5370 |
| medium 8 | 1764 | 0 → 0 | 0 → 0 | 49 → 49 | 9 → 9 | 20 → 20 | 2442 → 2442 |
| medium 9 | 5477 | 17 → 3 | 11 → 1 | 115 → 81 | 62 → 37 | 149 → 86 | 5978 → 6842 |
| large 8 | 2302 | 2 → 1 | 2 → 1 | 110 → 110 | 27 → 28 | 69 → 71 | 2133 → 2133 |

QA counted share 0.1 and up; this counts any share above 0, which is the same, as shares move by 0.1.
The one turn left is the turn the herd is taken: the harvest comes after the notch. The three clans QA and this review
traced (small 2's 487, small 6's 283, medium 9's 15) all start new herds (`review/traces.md`). On the page, medium 9's
clan 15 reads 0.0 animals at turn 300, lives by gathering at 301 with the note, and has 3.3 animals at 302 and 4.7 at 304
(`review/clan15-turn304.png`).

**Left open: flapping.** Given up the next turn rises from 195 to 228 of 626 take-ups, handing out 553 animals (465
before) of 27,824 harvested, 2%. Small 2's clan 614 takes up herding 34 times. As the code reads, what feeds it is D3's start from the wild, which costs the
clan no days, though `animals.md` rule 7 prices everything an animal does in days. A price needs a new number, so it is an
idea for the owner.

## The page

At fit zoom on medium 9, dark beasts with pale edges stand along the red and gold territories. The clan panel gives the exact reading to one decimal place. The layer previously gave even an empty herd one beast and accepted a home tile claimed by another clan. It now draws positive stock on the same claims eligible for grazing. The panel still reports an empty stock to the player. Clan 566 shows 2.4, 6.8 and 6.8 animals at +10, +20 and +30. At +100 clan 63 has 16.8 animals on six tiles while clan 144 farms on four. The stage page test reports 2,168 changed pixels with the layer off and exactly restores the drawing with it on.

## The spec against the design

Only a civ’s clan can take up herding. A freed clan can keep an existing herd. Three claimed tiles with grazing room qualify, including poor grazing on forest or desert. Widening the radius represents walking during the year. Gathering gets the days a small herd leaves free. These choices produce the wide, thin pattern in the watch games. Scoring relocation with the larder is consistent with protecting breeding stock. Animal food outside a herd spoils as other food does. The living count and the text view distinguish herders. Pack animals remain a later piece.

The stage’s numerical checks encode the agreed game rules: an established herd on this stage rises to half its capacity, stays below capacity and gives no days to fields. The wide-land stage requires an actual tile three steps out while the farmer stays within two. The sweep’s classification threshold is a measurement choice: under a tenth of days in fields in the control at +200. The acceptance comparison requires more than half of these civs to gain and their mean gain to exceed its standard error. Market-turns count actual clearing volume. Animal share measures food harvested, before meals or trade.

The older field comparison and the herd comparison answer different questions. The finished fields group uses the farming share in the run *with* herds and pairs terminal Standing against no fields; the herds group fixes its cohort in the run *without* herds and pairs window Standing against no herds. The probe’s +0.022 is from a different simulated economy; it is not the expected output of the finished engine. The final sweep gives +0.034 for the nine farming civs, eight gaining (+0.029 on main). The no-herds terminal readings agree with the probe to 0.0004. A particular later divergence on a seeded map cannot be attributed to a single code change from those endpoints.

The design ledger records protecting breeding stock from the levy and festival. The final sweep is in `judge.md`.
