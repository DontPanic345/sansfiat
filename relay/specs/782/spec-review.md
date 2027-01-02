# #782 spec-review

## The baseline decision

Current main is c55761c. The piece starts with identical engine sources. Three repros already get the intended answer there. The owner needs to decide whether their historical QA revisions count for AC1. The draft's proposal to undo fixes by hand cannot give the requested failures on main.

| Finding | Current main | Negative control |
|---|---|---|
| F1 | Medium 9 clan 75 goes from 3.179 animals at 311 to zero at 312 with zero herd work. | c55761c, harvest with no herd work. The zero-stock job choice already works. |
| F2 | Natural losses already remove animals with the people. A staged army of five with seven beasts, packs on, on its supplied store still has **6.3** after loading. | c55761c. In the pack tests use stage(0), enable packs, set beasts to PEOPLE + 2 and call units::step. The cap assertion fails. This exercises the requested store transfer. For the historical combat loss use 755df65 before e1d1cbe. |
| F3 | Medium 8 at the pick, scout 747 from 1184 to 212. Text returns 53.3 days (12 turns) and 37.0 days (8 turns). Chrome shows the same turns and four trails to lay. | 8e66435 before ff53eb4, on pull/822. The old page already answered. The fault is in the text renderer. |
| F4 | At that pick Red's Gift row names (10, 11), five steps and nine clans. The across-water stage names the reachable market at (−4, 5), five steps. | 8e66435 on pull/822. The original medium 8 save is version 45. Its paired QA and review readings are in relay/specs/552/review.md. |
| F5 | Both an_empty_trip_* tests pass. On medium 9, 557's empty route from 449 to 391 at 297 is gone at 298. The next choice gives an empty established or trial route zero learned value. | 480720b on pull/839, before 874e9af and 55a43b8. Follow a route with profitable history through its first empty trip. |
| F6 | Two traces of obsidian, each below 1e-9, sell zero at market 350 at 297. Obsidian is priced at 26,667.6913. | c55761c, identical posted supply with a binding and a nonbinding return load. |
| F7 | Clan 557 pays 1.27356 days and offers zero at 297. | c55761c, a household or prior levy keeping all wares, and an earlier home festival competing for the load. |

Fetch refs/pull/822/head and refs/pull/839/head from origin for the historical commits. One option for the owner is to accept failures on the original QA revisions for F3–F5 and require the same tests to pass on current main and the branch. Another is to limit the piece to the four findings with failing repros on current main.

## The returning load

The first sketch's 16-map counts are in cases.txt. On small 203 at turn 235 clans 11, 14, 24, 30 and 239 each post zero at market 29, pay between 0.30 and 1.77 days and return with obsidian. Clan 11 gets 0.01483 obsidian. The proposed “under 1%” threshold and a market-wide conservation check both miss this.

The reviewed probe prices the full outbound offers. Where a return is too heavy, it bounds each visitor's possible return by the greater of its original offer and demand for each good. At fixed prices demand scales with the offer. The existing rationer moves a row between those two endpoints for each good. Applying it to the smaller offers at the first quote keeps the goods with real buyers and sellers. It takes one allocation after fitting.

That correction initially left four entirely empty trips on large 8. Clan 1746 at turn 338 has 0.433813 salt and keeps 0.431581 before its festival. After buying food there it holds 0.436687 salt and recalculating the household keep takes all of it. Carry the reservation through the home festival. Count the prospective load in the same weight units as the QA probe. The prior quantity check treated 1.36e-9 salt as a load on small 9 even though it weighed less than 1e-9.

## Measurements

`reviewed.diff` applies to c55761c and contains F1, F6 and F7. `reviewed-cases.txt` gives the final probe's readings using the same reader, config, seeds and pick-to-+200 horizon as cases.txt.

| Measure over 16 maps | Main | First sketch | Reviewed probe |
|---|---:|---:|---:|
| Paid trips with no load by the finding's measure | 763 / 15,682 | 13 / 17,068 | 0 / 16,857 |
| Market-turns with obsidian outside [0.01, 100] | 2,163 | 261 | 444 |
| Of those, with visitor obsidian posted | 116 | 9 | 6 |

The probe records zero empty herder-turns and zero over-cap army-turns. The latter count also holds on main. The store transfer needs its own stage assertion.

Run the page readings with `node relay/specs/782/review-page.mjs [ENGINE_DIR]` after building that checkout's WASM. Market 350's obsidian prices at 295, 296 and 297 are 1.587, 0.639 and 0.489 on the reviewed probe. At 297 clans 387 and 400 sell 0.171 and 0.458 obsidian. Clan 557 gathers for 25.47 days and trades for zero. Clan 75 keeps 6.019 of its 8.025 animals at 312. The build's script still needs the other interactions in checks.md.

For the native text check, use a fresh temporary save and run `sansfiat play --size medium --seed 8 --civ 1 --game FILE` under a deadline with input `{"type":"route","unit":747,"from":1184,"to":212}`. The ordinal 1 leads Red. The old turn-321 save belongs to the historical control.

The 13 existing trading integration tests and the paired price test in the brief pass on the reviewed probe. Main's staged route and gift page scripts pass too. The build owns the seven permanent repros, final parity, replay pins, the judge and the full engine check.
