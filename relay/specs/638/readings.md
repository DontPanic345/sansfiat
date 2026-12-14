# #638 readings (build-5)

Binaries: `cargo build --release -p sansfiat` on `relay/650` (this branch, build-4's last commit `352637c`) and on
`origin/relay/638-base` (`b3a4146`, a worktree). Sweeps: `sansfiat sweep --judge --json` on each (180 s and 137 s on the
runner), kept as `sweep-piece.json.gz` and `sweep-base.json.gz`; `sansfiat judge --compare base piece` is `judge-compare.txt`
(neither report has a noise floor, so it flags nothing; read the changes as sizes). The support readings are
`readings.py` (`python3 -I readings.py BIN WORKDIR [events|d3|d6|notes|all]`), whose output on this branch is
`readings-piece.md` and on the base's binary (the `events` part) `readings-base.md`. The page is `page-small2.mjs` and `page.md`
(`page-small2-won.png`, `page-small2-freed.png`, `page-small2-watch.png`). In the readings a map's "pick" is the turn of
`pregameEnded`; the sweep's is one later.

## The lines

Met / not met / unclear, with the number that says so. I don't judge the piece; the review does.

| line | verdict | reading |
|---|---|---|
| Goal | **met** | Page (S2): the first warrior stands on clan 2's home (page turn 286, the join event turn 285) and the clan is Red's that turn (feed: "Clan 2 joins Red: won by Red's army standing on its home", panel Civ "Red", `inspect` civ 453); a Blue clan (120, then 189) is unaligned with `freed: 453` and the panel line "Freed by you: one more turn with an army on its home makes it yours" the turn the army arrives, Red's the turn after (clan 189, t322 -> t323). On the AI's games clans change hands by army on every map: 126 / 33 / 68 / 69 / 19 / 56 / 123 won by army a game (small 2, 3, 6, 9, medium 8, 9, large 8). The AI part of the Goal ("wins and defends clans the same way") is D6's reading. |
| AC1 | **met** | 494 `ClanJoined` by army after the pick on the seven maps (`readings-piece.md`: per civ 0 to 79; civ 176 on small 3, at 0.0% in every run, and medium 8's Blue 745 win none). Page: civ set the turn the army stands there, not a turn late. |
| AC2 | **met** | 110 `ClanFreed` (small 2 67, small 3 6, small 6 10, small 9 11, large 8 16; medium 8 and 9: 0). Who took the 110 next: the freer's army 94 (85 of them the very next turn; the rest 2 to 78 turns later), the freed-from civ's army 9, a third civ's army 1, none within the window 6. 0 of 110 by gift, trade or a lean-back. Page: unaligned with `freed: 453` the first turn, Red's the second. The gap case (the army leaves between the turns) is the stage test `army-wins-a-clan`'s; on the page it happened once by hunger: the army that freed clan 120 starved the next turn and the clan stayed unaligned, `freed: 453`. |
| AC3 | **met** | Page: clan 2 won at page turn 286 is still Red's at turn 324 (38 turns, the warrior long gone); the readings' joins/leaves (D2) show no other cause. |
| AC4 | **met** | `ClanJoined` with `by: land` after the pick: 0 on all seven maps, and 0 `ClanLeft` by land (the base: 262 joins and 18 leaves by land, `readings-base.md`). Page: Red's claim over unaligned clan 429's home at (-3, -5) (tile 307, the claim 44 tiles) leaves it unaligned a turn later; its land civ is Red's; no feed line, no join event. The Reach line names "army 471 to (-13, 0): wins clan 2", no claim. |
| AC6 | **met** | Standing at the pick on the seven maps equals `base.md`'s on every civ (small 2 21.5/21.2/8.4, small 3 13.7/6.4/5.4, small 6 11.5/9.6/10.0, small 9 9.9/6.3/13.6, medium 8 5.9/3.8/4.2, medium 9 7.6/5.1/5.1, large 8 2.6/4.3/2.6). Page: the tooltips have no land part; Red's 27 clans and 1 unit are 165.55 of 771.65 people = 21.45% against the bar's 21.5%; at t324, 33 clans and 4 units are 279.53 of 984.40 = 28.40% against 28.4%; raising a warrior leaves 21.5% as it was. |
| D2 | **met** | After the pick, all seven maps: joined by army 494, gift 4, trade 7; left by gift 8, trade 1; freed by army 110. Nothing by land. |
| D3 | **met** | 62 clan homes sat under a `ClaimTaken` (`readings-piece.md`, D3): the clan's civ was the same before and after in 10; in the other 52 it changed by the clan's own `ClanFreed`/`ClanJoined` (the army that took the land stood on its home); **0 changed with no event**. Page: Red's claim over clan 429's home: the land is Red's, the clan unaligned. |
| D4 | **unclear** | Leaning stays: joins by gift 4 and trade 7 after the pick (base 7 and 11), on small 6, small 9, medium 9 and large 8, none by land. But none of the 110 freed clans joined by gift or trade: the freed clans were all won by an army before they could lean, so no AI game shows a freed clan leaning. The rule is the core test `a_freed_clan_leans_afresh_and_joins_the_civ_its_gifts_win_at_the_join_line` (passes at this commit); S2 doesn't stage it. |
| D6 | **not met** (the answered part, and one civ) | The AI wins clans by army on every map (above) and every civ with Standing at the end does but medium 8's Blue (745: 0, it never raises an army), 746 (1) and small 6's 411 (3). Of the 110 freeings of an AI civ's clan, 100 had an army of that civ within 5 turns' walk (hex distance 15) and **9 were answered** (stood on or won back within 5 turns); within 6 steps, 34 and 7 (21%). So "most freeings it could reach are answered": **not met**. The AI-led civ ends above idle on 17 of 21 civs (base 13). Reach's margin over the AI-led civ: small 2 -6.5, small 6 -13.8, medium 8 +6.7, against the base's +55.7 / +25.0 / +35.6: smaller (and negative twice). Page (S2 watched 60 turns, nobody led): 55 clans won by army (Gold 20, Blue 15, Red 20), 16 freed (Gold 13, Blue 2, Red 1), the armies' reasons name the clan or the capital (5 of 8: "goes to clan 12 at (-14, 3): ...", "marches on Blue's capital ..."); `readings-piece.md` has each civ's armies' newest reason every 20 turns on small 2 and medium 8. |
| D8 | **met** | 21 rows with Reach, AI-led, idle and unled Standing and place (below), and the base's AI-led, idle and unled beside them; Reach ran on all 21 (9 first, 2 early ends). |

## The led table (21 rows)

Standing at the end of the led game, 200 turns past the pick (medium 250, large 300 in the sweep's own run; place in
parentheses). Reach is the Reach player, AI-led the planner through the player's door (`story auto`), idle a civ that gives no order,
unled the map's all-AI run. The base columns are `origin/relay/638-base`'s: its AI-led, idle and unled (the base has no Reach column).

| map | civ | Reach | AI-led | idle | unled | base AI-led | base idle | base unled |
|---|---|---|---|---|---|---|---|---|
| small 2 | 453 | 38.6 (1) | 45.1 (2) | 23.5 (2) | 43.2 (1) | 34.2 (1) | 28.7 (2) | 37.0 (1) |
| small 2 | 454 | 29.0 (2) | 36.5 (2) | 0.0 (3) | 41.3 (2) | 0.0 (3) | 0.0 (3) | 0.0 (3) |
| small 2 | 455 | 12.5 (3) | 15.2 (3) | 0.0 (3) | 9.5 (3) | 10.6 (3) | 0.0 (3) | 7.8 (2) |
| small 3 | 174 | 45.3 (1) | 39.1 (1) | 0.0 (3) | 40.9 (1) | 0.0 (3) | 0.0 (3) | 54.5 (1) |
| small 3 | 175 | 8.1 (2) | 0.0 (2) | 5.5 (2) | 11.3 (2) | 27.9 (2) | 5.6 (2) | 18.6 (2) |
| small 3 | 176 | 0.0 (3) | 0.0 (3) | 0.0 (3) | 0.0 (3) | 0.0 (3) | 0.0 (3) | 0.0 (3) |
| small 6 | 410 | 32.0 (1) | 45.8 (1) | 0.0 (3) | 44.8 (1) | 0.0 (3) | 0.0 (3) | 24.8 (1) |
| small 6 | 411 | 34.3 (1) | 16.2 (3) | 0.0 (3) | 0.0 (3) | 0.0 (3) | 0.0 (3) | 0.0 (2) |
| small 6 | 412 | 41.5 (1) | 21.0 (2) | 11.5 (2) | 21.6 (2) | 0.0 (2) | 8.9 (2) | 0.0 (2) |
| small 9 | 347 | 32.7 (1) | 16.3 (3) | 0.0 (3) | 14.3 (3) | 0.0 (3) | 0.0 (3) | 19.8 (1) |
| small 9 | 348 | 21.6 (2) | 17.6 (2) | 7.9 (3) | 17.7 (2) | 16.3 (3) | 10.3 (2) | 17.0 (2) |
| small 9 | 349 | 50.3 (1) | 21.7 (1) | 7.9 (3) | 36.5 (1) | 35.0 (1) | 16.4 (2) | 16.9 (3) |
| medium 8 | 744 | 23.5 (1) | 16.8 (1) | 9.8 (1) | 16.4 (1) | 15.5 (1) | 9.8 (1) | 15.8 (1) |
| medium 8 | 745 | 7.7 (3) | 3.3 (3) | 3.2 (3) | 3.2 (3) | 3.5 (3) | 3.2 (3) | 3.2 (3) |
| medium 8 | 746 | 7.6 (2) | 8.4 (2) | 7.2 (2) | 7.3 (2) | 7.5 (2) | 6.9 (2) | 8.5 (2) |
| medium 9 | 590 | 6.7 (3) | 9.0 (3) | 5.7 (3) | 12.0 (3) | 8.6 (3) | 5.5 (3) | 7.8 (3) |
| medium 9 | 591 | 15.8 (2) | 16.2 (2) | 9.4 (3) | 15.8 (2) | 14.2 (2) | 12.0 (2) | 15.5 (2) |
| medium 9 | 592 | 21.8 (1) | 20.7 (1) | 3.9 (3) | 22.1 (1) | 19.2 (1) | 4.8 (3) | 19.6 (1) |
| large 8 | 1599 | 4.4 (3) | 8.2 (2) | 4.1 (2) | 6.9 (2) | 8.3 (1) | 4.2 (2) | 8.6 (2) |
| large 8 | 1600 | 6.8 (3) | 0.0 (3) | 0.0 (3) | 18.2 (1) | 8.3 (1) | 0.0 (3) | 8.0 (1) |
| large 8 | 1601 | 0.0 (3) | 0.0 (3) | 0.0 (3) | 0.0 (3) | 0.0 (3) | 0.0 (3) | 0.0 (3) |

Counts over the 21: Reach above the AI-led civ on 11, AI-led above idle on 17 (base 13), Reach above idle on 19, Reach first on 9.
Reach: Standing mean 20.9%, 9 won, 2 ended early, 2 fell; over the AI-led civ +3.9 points on average (`reach_over_auto`).

The m5 Reach figures the base's line gave (Reach 89.5% / 51.7% / 51.9% against the AI-led 33.8% / 26.7% / 16.3%, civ 1 on small 2,
small 6, medium 8) are the old claim-based Reach line. Now, on the same three:

| map, civ 1 | Reach | AI-led | idle | Reach - AI-led | m5 Reach - AI |
|---|---|---|---|---|---|
| small 2 | 38.6% | 45.1% | 23.5% | -6.5 | +55.7 |
| small 6 | 32.0% | 45.8% | 0.0% | -13.8 | +25.0 |
| medium 8 | 23.5% | 16.8% | 9.8% | +6.7 | +35.6 |

## The totals beside the base's

| total | base | piece |
|---|---|---|
| doubt: lead changes (unled, 7 maps) | 9 | 7 |
| maps with a lead change | 5 | 3 |
| spread at +100 | 0.2096 | 0.2213 |
| spread at +200 | 0.2172 | 0.2607 |
| swings | 14 | 29 |
| ends: games ending early (unled) | 1 | 0 |
| capitals fallen | 5 | 3 |
| mean turns to the end | 205.0000 | 228.5714 |
| Standing: top civ at +200 | 0.2572 | 0.3168 |
| Standing: aligned share at +200 | 0.4049 | 0.5466 |
| led: Standing AI-led (mean of 21) | 0.0996 | 0.1701 |
| led: Standing idle | 0.0554 | 0.0475 |
| led: AI-led over idle | 0.0442 | 0.1226 |
| led: AI-led ahead of idle (of 21) | 13 | 17 |
| led: lead changes AI-led | 44 | 39 |
| led: AI-led early ends | 8 | 4 |
| led: AI-led fell | 8 | 4 |
| led: AI-led won | 6 | 5 |
| led: idle early/fell | 9 | 9 |
| led: idle won | 1 | 1 |

Doubt: lead changes fall (9 -> 7) while the Standing swings double (14 -> 29), the spread at +200 is wider (0.217 -> 0.261). Ends:
no game ended early (base 1), 3 capitals fell (base 5), the mean game runs 228.6 turns (base 205.0). Standing: the top civ
holds 31.7% (base 25.7%), aligned share 54.7% (base 40.5%). The led civ's own Standing under the planner is 17.0% (base 10.0%),
idle 4.7% (base 5.5%).

## Health

The pre-game ends by its centres on all seven maps (`health.pregame_by_centres` 7 of 7), no panic (0), no digest mismatch (0), on
the base too. The sweep ran 180 s (base 137 s: the Reach and AI-led runs make nine led games a map, not six).

## Clan motion per map

The base's is `readings-base.md` (200 turns past the pick, all on the AI); the piece's `readings-piece.md`. The sweep's own clan
motion (`maps[].clans`, the judge) agrees with the events (small 2: won 126, freed 67).

| map | base: joined by land / gift+trade, left by land | piece: won by army / gift+trade, left (by gift or trade) | piece: freed |
|---|---|---|---|
| small 2 | 31 / 2, 8 | 126 / 0, 3 | 67 |
| small 3 | 55 / 0, 3 | 33 / 0, 0 | 6 |
| small 6 | 29 / 8, 4 | 68 / 4, 3 | 10 |
| small 9 | 47 / 5, 1 | 69 / 4, 0 | 11 |
| medium 8 | 21 / 0, 0 | 19 / 0, 0 | 0 |
| medium 9 | 37 / 1, 0 | 56 / 1, 0 | 0 |
| large 8 | 42 / 2, 2 | 123 / 2, 3 | 16 |

Led civ 1's motion (won / freed / freed from it), Reach / AI-led / idle / unled, from the sweep: small 2 47/26/28, 42/11/21, 0/0/13,
38/17/22; small 3 48/24/19, 42/23/13, 0/0/1, 26/4/2; small 6 48/23/24, 49/15/14, 0/0/0, 47/3/7; small 9 42/16/2, 32/11/13, 0/0/1, 23/5/6;
medium 8 42/0/3, 21/0/0, 0/0/0, 18/0/0; medium 9 4/0/0, 9/0/0, 0/0/0, 18/0/0; large 8 4/0/0, 22/0/0, 0/0/0, 22/0/0. Summed over the
21 led games: Reach won 525, freed 183 (lost 173); AI-led won 481, freed 135 (lost 147); idle won 0, lost 42.

## What I'd flag for the review

- **A freed clan is answered rarely** (D6). The freed-from civ has an army within 15 hexes at 100 of 110 freeings and stands on or wins back 9. The freer wins
  its freed clan on the very next turn 85 times of 110. A freeing is, in the AI's games, a clan changing hands.
- **Reach's lone warrior can't reach a rival's clans from its capital** (page): from Red's capital the nearest Blue clans are 12 to 14 hexes away,
  24 steps walked; three warriors raised for the trek starve before arrival (army 529 freed clan 120 at event t308 and
  was gone the next turn, the clan stayed unaligned, `freed: 453`, then Red's army 555 freed clan 189 at t322 and won it at t323).
  On medium 9 and large 8 the Reach player wins 4 clans a game (the AI-led civ 9 and 22).
- **Unaligned clans in the judge**: `motion.land_joins` (207 here, 223 base) now counts a clan that joins the civ whose land its home is on,
  by whatever cause; its name still says "land". `land_wait` (4197, base 0) sums the turns such a clan waited unaligned on a civ's land.
- No engine bug found.
