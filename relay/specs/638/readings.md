# #638 build-5: the readings

Binary: `cargo build --release -p sansfiat` on `relay/649` (this piece) and on `origin/relay/638-base` (a worktree, the base).
Sweep: `sansfiat sweep --judge --json` on each (`sweep-piece.json.gz`, `sweep-base.json.gz`, 370 s and about the same);
`sansfiat judge --compare sweep-base.json sweep-piece.json` for the totals. Events and Standing: `python3 -I readings.py`
(about 8 minutes; `--tables` writes only the sweep tables from the two JSONs). Page: `page-small2.mjs`, in `page.md`.

## The lines, as the readings leave them

| line | verdict | the number |
|---|---|---|
| Goal | met | S2: Red's warrior wins clan 2 at turn 284 and the panel, feed and `inspect` say so; a Blue clan is freed (panel "Freed by you: one more turn …") and won the turn after (turn 341, 342). The AI wins clans by army on every map: 23 to 91 a map. Caveat: on the page the second march starts 40 turns after the pick (see AC2). |
| AC1 | met | S2: arrived and Red's the same turn (284); `ClanJoined` by army, per civ per map in the first table: 58 / 32 / 37 / 63 / 23 / 50 / 91 clans on the seven maps. |
| AC2 | met | S2: freed at turn 341 (`civ: null, freed: 453`), Red's at 342. Events: 59 clans freed; 43 taken next by army, 2 by gift, none freed again; median 1 to 4 turns later (18 on medium 9; 73 at most, small 9). No freed clan went back with no act: the one leaning back (small 6) is a gift. The page march needed 40 turns of waiting: at the pick the nearest rival clan is 17 steps (Gold) or 22 (Blue) from Red's capital and a warrior's pack carries about 12 (three tries at the pick, below). |
| AC3 | met | S2: clan 2 is Red's ten turns after (turn 294) and 50 turns later, with the army gone from it. D2's events show no other way for a clan to change. |
| AC4 | met | `ClanJoined` / `ClanLeft` by `land` after the pick: 0 on all seven maps (the base: 31 / 55 / 29 / 47 / 21 / 37 / 42 joins, 18 leaves). S2: Claim over clan 429's home (-3, -5): still unaligned after the turns, no feed line. |
| AC6 | met | Standing at the pick on the seven maps is the base's, civ by civ (table). S2: Red's clans and units are 284.8 of 989.6 people = 28.78%, the top bar says 28.8%; the Standing tooltip has no land. |
| D2 | met | After the pick every join and leave on the seven maps is `army`, `gift` or `trade`: 0 by anything else. |
| D3 | met | 56 clans stand on a home the loser's claim lost to an army on the seven maps: 28 kept their civ; the other 28 changed with an event of their own that turn or the next (`ClanFreed`/`ClanJoined` by the army standing on the home, or the civ's fall); 0 changed with the tile alone. |
| D4 | met | Joins by gift / trade, piece beside base: 3/0 vs 1/1, 1/0 vs 0/0, 5/9 vs 0/8, 10/0 vs 5/0, 0/0 vs 0/0, 3/2 vs 1/0, 7/2 vs 0/2. Freed clans lean like any unaligned clan: 2 freed clans on small 6 were taken next by gift (none by trade). |
| D6 | **not met** | The AI wins clans by army on every map (23 to 91) and the AI-led civ ends above idle in 19 of 21 games (base 13), with 2 early ends beside the base's 8; the Reach margin over it is 5.7 / -7.1 / 6.5 (base 55.7 / 25.0 / 35.6). But the AI answers few freeings: of 59 freed AI clans, 40 had an army within 5 tiles, and the owner stood on or won back 9 of those (22%), 12 of 59 in all. And civs that win almost nothing: small 6 Blue 0 and small 3 Gold 0 (both fall), small 2 Blue 1, medium 8 Blue 1 and Gold 1; no civ frees a clan on medium 8 (0 freed). The criterion "most freeings it could reach are answered" is not met. |
| D8 | met | The led table has 21 rows with Reach, AI-led, idle and unled Standing and place; the Reach control ran on every civ. Reach 19.7% against AI-led 19.5% over the 21 civs (Reach ahead of AI-led in 11), Reach early ends 3. |

### What the numbers say beside the lines

- The Reach player's lead over the planner has gone: small 2 89.5% / 33.8% became 41.7% / 36.0%; small 6 51.7% / 26.7%
  became 48.2% / 55.3% (the planner ahead); medium 8 51.9% / 16.3% became 23.5% / 17.0%. The planner's civ is above idle on 19 of 21;
  the base's AI-led civ fell in 8 of 21 games, this one in 2. The planner now loses mostly on the large and medium maps to
  food (below).
- Not on the lines: `land_joins` in the judge's motion (still 5 to 41 a map) counts clans whose home is on a civ's land and
  who joined that civ by any cause (armies win the clans on their own land too); it is not `By::Land`.
- The sweep's `motion.land_wait` (2330) is the judge's own count of turns a clan waited on a civ's land to join it: under the
  new rule the wait is no longer the claim's.
- `clans_changed`: 553 against 346 across the seven maps (all-AI); 105 / 42 / 75 / 116 / 24 / 59 / 132 per map against the
  base's 61 / 57 / 74 / 40 / 21 / 31 / 62. Doubt: lead changes 6 against 9 (3 maps against 5), spread at +200 0.265 against
  0.217.

### The march at the pick (the S2 notes)

At the pick the nearest rival clan to Red's capital on small 2 is Gold's clan 29 at 17 steps, then Blue's at 22. A warrior's
pack holds 5 turns' food at rest and a march drains it faster (2 warriors: 10 to 7 in a turn), so it carries about 12 steps, and a line to the capital carries 0.5 food a
turn at 10 steps (clan 2). Tried at the pick, all on the page: one warrior (22 steps to Blue's clan 247: starved at turn 5);
two (17 steps to Gold's clan 29: reached the clan hungry and surrendered to Gold's army the turn it stood there); five armies of
two (21 steps to Blue's clan 162: all starved at turns 5 and 6). The script waits 40 turns, until Blue's land has come to 14 steps, and
sends three armies of two. A single warrior, on the Reach line, wins only the clans a pack walk away.

### The led table: Standing at +200 and its place, per civ (D8)

Reach = the Reach player leads the civ; AI-led = the planner leads it (`story auto`); idle = the civ is led and does nothing; unled = the all-AI control. `fell` marks a civ that fell before +200. The base's AI-led and idle beside.

| map | civ | Reach | AI-led | idle | unled | base AI-led | base idle |
|---|---|---|---|---|---|---|---|
| small 2 | 1 | 41.7% (1) | 36.0% (1) | 26.6% (2) | 55.1% (1) | 34.2% (1) | 28.7% (2) |
| small 2 | 2 | 41.2% (2) | 37.0% (2) | 0.0% (3) fell | 0.0% (3) | 0.0% (3) fell | 0.0% (3) fell |
| small 2 | 3 | 0.0% (3) fell | 3.6% (3) | 2.9% (3) | 4.0% (2) | 10.6% (3) | 0.0% (3) fell |
| small 3 | 1 | 50.4% (1) | 40.9% (1) | 0.0% (3) fell | 43.3% (1) | 0.0% (3) fell | 0.0% (3) fell |
| small 3 | 2 | 6.9% (2) | 8.2% (2) | 5.6% (2) | 5.1% (2) | 27.9% (2) | 5.6% (2) |
| small 3 | 3 | 0.0% (3) fell | 0.0% (3) fell | 0.0% (3) fell | 0.0% (3) | 0.0% (3) fell | 0.0% (3) fell |
| small 6 | 1 | 48.2% (1) | 55.3% (1) | 0.0% (3) fell | 32.6% (1) | 0.0% (3) fell | 0.0% (3) fell |
| small 6 | 2 | 29.8% (1) | 14.2% (3) | 0.0% (3) fell | 0.0% (3) | 0.0% (3) fell | 0.0% (3) fell |
| small 6 | 3 | 31.7% (1) | 29.3% (2) | 0.0% (2) fell | 20.9% (2) | 0.0% (2) fell | 8.9% (2) |
| small 9 | 1 | 32.9% (1) | 19.2% (2) | 0.0% (3) fell | 20.3% (1) | 0.0% (3) fell | 0.0% (3) fell |
| small 9 | 2 | 20.0% (2) | 18.8% (2) | 9.7% (3) | 19.9% (2) | 16.3% (3) | 10.3% (2) |
| small 9 | 3 | 29.3% (1) | 43.6% (1) | 12.8% (3) | 0.0% (3) | 35.0% (1) | 16.4% (2) |
| medium 8 | 1 | 23.5% (1) | 17.0% (1) | 9.8% (1) | 16.6% (1) | 15.5% (1) | 9.8% (1) |
| medium 8 | 2 | 7.4% (3) | 3.5% (3) | 3.1% (3) | 3.7% (3) | 3.5% (3) | 3.2% (3) |
| medium 8 | 3 | 8.2% (2) | 7.4% (2) | 6.8% (2) | 7.4% (2) | 7.5% (2) | 6.9% (2) |
| medium 9 | 1 | 6.7% (3) | 13.7% (1) | 4.9% (3) | 13.8% (3) | 8.6% (3) | 5.5% (3) |
| medium 9 | 2 | 17.1% (2) | 12.7% (1) | 10.3% (3) | 15.1% (2) | 14.2% (2) | 12.0% (2) |
| medium 9 | 3 | 8.1% (3) | 24.9% (1) | 3.4% (3) | 23.5% (1) | 19.2% (1) | 4.8% (3) |
| large 8 | 1 | 4.5% (2) | 7.2% (2) | 4.2% (2) | 10.1% (1) | 8.3% (1) | 4.2% (2) |
| large 8 | 2 | 6.4% (2) | 17.0% (1) | 0.0% (3) fell | 9.8% (2) | 8.3% (1) | 0.0% (3) fell |
| large 8 | 3 | 0.0% (3) fell | 0.0% (3) fell | 0.0% (3) fell | 0.0% (3) | 0.0% (3) fell | 0.0% (3) fell |

### Totals, 21 civs: the piece beside the base

| metric | base | piece |
|---|---|---|
| doubt: lead changes (all-AI) | 9 | 6 |
| doubt: maps with a lead change | 5 | 3 |
| doubt: spread at +200 | 0.2172 | 0.2651 |
| ends: early (all-AI) | 1 | 0 |
| ends: mean turns | 205.0000 | 228.5714 |
| ends: capitals fallen | 5 | 5 |
| Standing: top at +200 | 0.2572 | 0.2885 |
| Standing: aligned at +200 | 0.4049 | 0.4274 |
| led: AI-led standing | 0.0996 | 0.1950 |
| led: idle standing | 0.0554 | 0.0477 |
| led: AI-led over idle | 0.0442 | 0.1472 |
| led: games ahead of idle (of 21) | 13 | 19 |
| led: AI-led early ends | 8 | 2 |
| led: idle early ends | 9 | 9 |
| led: AI-led won | 6 | 9 |
| led: Reach standing | - | 0.1973 |
| led: Reach early ends | - | 3 |
| led: Reach won | - | 8 |
| led: Reach over AI-led | - | 0.0023 |
| led: Reach ahead of AI-led (of 21) | - | 11 |
| led: unled standing | - | 0.1434 |
| motion: clans changed | 346 | 553 |
| motion: claims taken | 56 | 131 |
| health: pregame ended by centres (of 7) | 7 | 7 |
| health: panics | 0 | 0 |

### The m5 Reach figures beside (civ 1, Red)

m5: the Reach player of the base's claim (`docs/proposals/m6.md`). Here: the Reach player of this piece's rule, and the planner leading the same civ, beside the base's planner.

| map | m5 Reach | m5 AI | m5 margin | Reach now | AI-led now | margin now | base AI-led (this base run) |
|---|---|---|---|---|---|---|---|
| small 2 | 89.5% | 33.8% | 55.7 | 41.7% | 36.0% | 5.7 | 34.2% |
| small 6 | 51.7% | 26.7% | 25.0 | 48.2% | 55.3% | -7.1 | 0.0% |
| medium 8 | 51.9% | 16.3% | 35.6 | 23.5% | 17.0% | 6.5 | 15.5% |

### Health

| map | pre-game ended by centres | digest mismatches | game ends (all-AI) |
|---|---|---|---|
| small 2 | 1 | 0 | limit at +200 |
| small 3 | 1 | 0 | limit at +200 |
| small 6 | 1 | 0 | limit at +200 |
| small 9 | 1 | 0 | limit at +200 |
| medium 8 | 1 | 0 | limit at +250 |
| medium 9 | 1 | 0 | limit at +250 |
| large 8 | 1 | 0 | limit at +300 |

Panics: piece 0, base 0.

### Clan motion per map, all-AI over 200 turns past the pick (judge's motion), beside the base's

| map | piece: clans changed | joined | left | claims taken | base: clans changed | joined | left | claims taken |
|---|---|---|---|---|---|---|---|---|
| small 2 | 105 | 59 | 2 | 43 | 61 | 33 | 8 | 19 |
| small 3 | 42 | 33 | 0 | 14 | 57 | 55 | 3 | 13 |
| small 6 | 75 | 51 | 0 | 23 | 74 | 37 | 4 | 13 |
| small 9 | 116 | 67 | 6 | 35 | 40 | 52 | 1 | 5 |
| medium 8 | 24 | 25 | 0 | 0 | 21 | 21 | 0 | 0 |
| medium 9 | 59 | 57 | 0 | 4 | 31 | 38 | 0 | 0 |
| large 8 | 132 | 103 | 3 | 12 | 62 | 46 | 2 | 6 |

By civ, won by army / freed / lost (the piece's):

| map | civ 1 | civ 2 | civ 3 |
|---|---|---|---|
| small 2 | 52 / 4 / 3 | 1 / 1 / 2 | 5 / 5 / 5 |
| small 3 | 28 / 5 / 1 | 4 / 1 / 5 |
| small 6 | 19 / 4 / 10 | 0 / 0 / 1 | 18 / 10 / 3 |
| small 9 | 37 / 8 / 13 | 20 / 0 / 0 | 6 / 13 / 8 |
| medium 8 | 21 / 0 / 0 | 1 / 0 / 0 | 3 / 0 / 0 |
| medium 9 | 21 / 0 / 0 | 3 / 0 / 2 | 26 / 2 / 0 |
| large 8 | 43 / 0 / 0 | 52 / 5 / 1 | 2 / 1 / 5 |

## Events, all on the AI, 200 turns past the pick

`sansfiat run --events-json` to pick+200 on each retro map; events from the pick on. Base = `origin/relay/638-base`.

### AC1, AC2: clans won and freed by army

| map | joined by army | freed | civ: won by army / freed / freed from | capitals fallen |
|---|---|---|---|---|
| small 2 | 58 | 10 | Red 52 / 4 / 3; Blue 1 / 1 / 2; Gold 5 / 5 / 5 | Blue |
| small 3 | 32 | 6 | Red 28 / 5 / 1; Blue 4 / 1 / 5; Gold 0 / 0 / 0 | Gold |
| small 6 | 37 | 14 | Red 19 / 4 / 10; Blue 0 / 0 / 1; Gold 18 / 10 / 3 | Blue |
| small 9 | 63 | 21 | Red 37 / 8 / 13; Blue 20 / 0 / 0; Gold 6 / 13 / 8 | Gold |
| medium 8 | 23 | 0 | Red 21 / 0 / 0; Blue 1 / 0 / 0; Gold 1 / 0 / 0 | - |
| medium 9 | 50 | 2 | Red 21 / 0 / 0; Blue 3 / 0 / 2; Gold 26 / 2 / 0 | - |
| large 8 | 91 | 6 | Red 42 / 0 / 0; Blue 47 / 5 / 1; Gold 2 / 1 / 5 | Gold |

What took each freed clan next (the clan's next join or leave after the freeing; turns later):

| map | freed | taken next by army | by gift | by trade | freed again | nobody by pick+200 | same civ it left (army) | same civ it left (gift/trade) | turns later: median / max |
|---|---|---|---|---|---|---|---|---|---|
| small 2 | 10 | 5 | 0 | 0 | 0 | 5 | 0 | 0 | 1 / 6 |
| small 3 | 6 | 5 | 0 | 0 | 0 | 1 | 0 | 0 | 1 / 32 |
| small 6 | 14 | 7 | 2 | 0 | 0 | 5 | 2 | 1 | 4 / 20 |
| small 9 | 21 | 18 | 0 | 0 | 0 | 3 | 6 | 0 | 4 / 73 |
| medium 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | - / - |
| medium 9 | 2 | 2 | 0 | 0 | 0 | 0 | 1 | 0 | 18 / 18 |
| large 8 | 6 | 6 | 0 | 0 | 0 | 0 | 3 | 0 | 1 / 7 |

### AC4, D2: `by` of every join and leave after the pick

| map | joined by | left by | `land` |
|---|---|---|---|
| small 2 | {'army': 58, 'gift': 1} | {'gift': 2} | 0 |
| small 3 | {'army': 32, 'gift': 1} | {} | 0 |
| small 6 | {'trade': 9, 'army': 37, 'gift': 5} | {} | 0 |
| small 9 | {'army': 63, 'gift': 4} | {'gift': 6} | 0 |
| medium 8 | {'army': 23} | {} | 0 |
| medium 9 | {'army': 50, 'gift': 3, 'trade': 2} | {} | 0 |
| large 8 | {'army': 91, 'trade': 2, 'gift': 4} | {'gift': 3} | 0 |

Joins or leaves by `land` on the seven maps: 0. The base's:

| map | base joined by | base left by |
|---|---|---|
| small 2 | {'land': 31, 'gift': 1, 'trade': 1} | {'land': 8} |
| small 3 | {'land': 55} | {'land': 3} |
| small 6 | {'trade': 8, 'land': 29} | {'land': 4} |
| small 9 | {'land': 47, 'gift': 5} | {'land': 1} |
| medium 8 | {'land': 21} | {} |
| medium 9 | {'land': 37, 'gift': 1} | {} |
| large 8 | {'land': 42, 'trade': 2} | {'land': 2} |

### AC6, D5: Standing at the pick (civ 1 led, text view), piece beside base

| map | piece | base | same |
|---|---|---|---|
| small 2 | {'Red': 21.5, 'Blue': 21.2, 'Gold': 8.4} | {'Red': 21.5, 'Blue': 21.2, 'Gold': 8.4} | yes |
| small 3 | {'Red': 13.7, 'Blue': 6.4, 'Gold': 5.4} | {'Red': 13.7, 'Blue': 6.4, 'Gold': 5.4} | yes |
| small 6 | {'Red': 11.5, 'Gold': 10.0, 'Blue': 9.6} | {'Red': 11.5, 'Gold': 10.0, 'Blue': 9.6} | yes |
| small 9 | {'Gold': 13.6, 'Red': 9.9, 'Blue': 6.3} | {'Gold': 13.6, 'Red': 9.9, 'Blue': 6.3} | yes |
| medium 8 | {'Red': 5.9, 'Gold': 4.2, 'Blue': 3.8} | {'Red': 5.9, 'Gold': 4.2, 'Blue': 3.8} | yes |
| medium 9 | {'Red': 7.6, 'Gold': 5.1, 'Blue': 5.1} | {'Red': 7.6, 'Gold': 5.1, 'Blue': 5.1} | yes |
| large 8 | {'Blue': 4.3, 'Gold': 2.6, 'Red': 2.6} | {'Blue': 4.3, 'Gold': 2.6, 'Red': 2.6} | yes |

### D3: claims taken over a clan's home

For each `ClaimTaken` the tiles the loser's claim lost that turn (its claim at the end of the turn before and of the turn), the clans whose home is on one, and each clan's civ before, at the end of the turn and the turn after. `explained` is a `ClanJoined`/`ClanLeft`/`ClanFreed` event for the clan on that turn or the next.

| map | claims taken | taken tiles over a clan's home | clans on them | civ unchanged | changed, explained by an event or its civ's fall | changed, unexplained |
|---|---|---|---|---|---|---|
| small 2 | 17 | 11 | 18 | 12 | 6 | 0 |
| small 3 | 7 | 4 | 6 | 3 | 3 | 0 |
| small 6 | 17 | 11 | 13 | 4 | 9 | 0 |
| small 9 | 16 | 9 | 11 | 6 | 5 | 0 |
| medium 8 | 0 | 0 | 0 | 0 | 0 | 0 |
| medium 9 | 2 | 2 | 2 | 1 | 1 | 0 |
| large 8 | 11 | 5 | 6 | 2 | 4 | 0 |

### D4: joins by gift and trade, piece beside base

| map | piece gift / trade | base gift / trade |
|---|---|---|
| small 2 | 3 / 0 | 1 / 1 |
| small 3 | 1 / 0 | 0 / 0 |
| small 6 | 5 / 9 | 0 / 8 |
| small 9 | 10 / 0 | 5 / 0 |
| medium 8 | 0 / 0 | 0 / 0 |
| medium 9 | 3 / 2 | 1 / 0 |
| large 8 | 7 / 2 | 0 / 2 |

(joins and leaves for a civ by leaning: a clan that leans from one civ to another is a `ClanLeft`.)

### D6: freed AI clans, answered or not

For each `ClanFreed` of a civ's clan: did the civ it was freed from stand an army on the clan's home, or win it back (`ClanJoined` for that civ), within 5 turns; and had it an army within 5 tiles of the home the turn before the freeing (hex distance, an army walks a tile a turn).

| map | freed | civ had an army within 5 | answered of those (stood or won back) | no army near: answered | answered in all |
|---|---|---|---|---|---|
| small 2 | 10 | 8 | 2 | 2: 1 | 3 |
| small 3 | 6 | 5 | 0 | 1: 0 | 0 |
| small 6 | 14 | 4 | 1 | 10: 1 | 2 |
| small 9 | 21 | 16 | 4 | 5: 1 | 5 |
| medium 8 | 0 | 0 | 0 | 0: 0 | 0 |
| medium 9 | 2 | 1 | 0 | 1: 0 | 0 |
| large 8 | 6 | 6 | 2 | 0: 0 | 2 |
| total | 59 | 40 | 9 | 19: 3 | 12 |

- small 2: T285 clan 480 Gold from Blue: army 10 tiles off, stood; T286 clan 472 Gold from Red: army 10 tiles off, not answered; T302 clan 493 Blue from Gold: army 0 tiles off, stood; T307 clan 330 Gold from Blue: army 3 tiles off, stood; T316 clan 544 Gold from Red: army 4 tiles off, not answered; T318 clan 89 Gold from Red: army 0 tiles off, not answered; T326 clan 608 Red from Gold: army 4 tiles off, not answered; T329 clan 556 Red from Gold: army 5 tiles off, not answered; T337 clan 594 Red from Gold: army 4 tiles off, not answered; T344 clan 642 Red from Gold: army 5 tiles off, not answered
- small 3: T184 clan 55 Blue from Red: army 5 tiles off, not answered; T188 clan 184 Red from Blue: army 0 tiles off, not answered; T189 clan 42 Red from Blue: army 0 tiles off, not answered; T191 clan 55 Red from Blue: army 4 tiles off, not answered; T217 clan 19 Red from Blue: army 9 tiles off, not answered; T237 clan 5 Red from Blue: army 5 tiles off, not answered
- small 6: T252 clan 116 Red from Blue: army 5 tiles off, not answered; T263 clan 206 Gold from Red: army 1 tiles off, stood won back; T284 clan 430 Red from Gold: army 5 tiles off, not answered; T288 clan 521 Gold from Red: army 6 tiles off, not answered; T289 clan 484 Gold from Red: army 10 tiles off, not answered; T289 clan 480 Gold from Red: army 6 tiles off, not answered; T304 clan 430 Red from Gold: army 7 tiles off, not answered; T328 clan 551 Gold from Red: army 6 tiles off, not answered; T329 clan 430 Gold from Red: army 7 tiles off, not answered; T338 clan 551 Red from Gold: army 0 tiles off, not answered; T397 clan 578 Gold from Red: army 8 tiles off, stood won back; T397 clan 580 Gold from Red: army 10 tiles off, not answered; T418 clan 578 Gold from Red: army 8 tiles off, not answered; T420 clan 593 Gold from Red: army 10 tiles off, not answered
- small 9: T252 clan 186 Red from Gold: army 1 tiles off, not answered; T273 clan 81 Red from Gold: army None tiles off, not answered; T274 clan 134 Red from Gold: army None tiles off, not answered; T275 clan 86 Red from Gold: army None tiles off, not answered; T279 clan 81 Gold from Red: army 0 tiles off, stood won back; T281 clan 186 Gold from Red: army 0 tiles off, not answered; T282 clan 81 Gold from Red: army 0 tiles off, not answered; T285 clan 86 Gold from Red: army 1 tiles off, not answered; T296 clan 186 Gold from Red: army 0 tiles off, stood won back; T297 clan 81 Gold from Red: army 0 tiles off, stood won back; T301 clan 81 Gold from Red: army 0 tiles off, not answered; T302 clan 186 Gold from Red: army 0 tiles off, not answered; T328 clan 86 Red from Gold: army 0 tiles off, not answered; T340 clan 560 Gold from Red: army 0 tiles off, not answered; T358 clan 574 Red from Gold: army 6 tiles off, stood; T360 clan 574 Gold from Red: army 0 tiles off, not answered; T366 clan 86 Red from Gold: army 0 tiles off, not answered; T367 clan 23 Gold from Red: army 6 tiles off, not answered; T372 clan 86 Gold from Red: army 4 tiles off, not answered; T372 clan 594 Red from Gold: army 0 tiles off, stood; T382 clan 594 Gold from Red: army 2 tiles off, not answered
- medium 9: T301 clan 260 Gold from Blue: army 3 tiles off, not answered; T341 clan 260 Gold from Blue: army 8 tiles off, not answered
- large 8: T311 clan 814 Blue from Gold: army 0 tiles off, stood won back; T311 clan 1161 Gold from Blue: army 0 tiles off, not answered; T313 clan 264 Blue from Gold: army 3 tiles off,  won back; T314 clan 814 Blue from Gold: army 4 tiles off, not answered; T328 clan 1105 Blue from Gold: army 0 tiles off, not answered; T343 clan 1105 Blue from Gold: army 4 tiles off, not answered

### D6: the armies' latest reason every 20 turns, small 2

| turn | civ | army | people | at | latest reason (turn) |
|---|---|---|---|---|---|
| 301 | Red | 466 | 2.0 | (-9, -1) | lost 1 warrior(s) to hunger; they rejoin clan 55 (300) |
| 301 | Blue | 467 | 2.9 | (-1, 3) | marches on Gold's capital at (-13, 12): it outweighs it (300) |
| 301 | Gold | 468 | 2.1 | (-4, 4) | its pack is low: it halts to live off the land (300) |
| 301 | Red | 517 | 1.0 | (-11, -2) | its line is cut: it can't carry a turn's food for its warriors (300) |
| 301 | Red | 524 | 1.0 | (-1, -5) | goes to win clan 514 of 7.3 at (-4, -1): unaligned, 9 steps from its stores (300) |
| 301 | Red | 528 | 1.0 | (-7, -4) | goes to win clan 56 of 3.7 at (-10, -1): unaligned, 5 steps from its stores (300) |
| 321 | Red | 466 | 4.0 | (-7, -5) | raised 1 more warriors: 4 in its army (320) |
| 321 | Gold | 468 | 3.9 | (-14, 5) | its pack is low and the land here is bare: it marches home (320) |
| 321 | Red | 560 | 1.0 | (-6, -4) | went hungry: its pack covered 59% of its need (320) |
| 321 | Red | 584 | 1.0 | (-7, -6) | a rival army it can't beat is on its land: it stands on its capital (319) |
| 321 | Red | 587 | 1.0 | (-8, -6) | arrived at (-8, -6) (320) |
| 341 | Red | 466 | 2.0 | (-6, 2) | hungry: it marches home (340) |
| 341 | Gold | 468 | 3.9 | (-13, 12) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour (other stores: its settlement at (-7, 12) 16.7 days) (332) |
| 341 | Red | 637 | 1.0 | (0, 4) | goes to win clan 579 of 4.2 at (0, 4): unaligned, 12 steps from its stores (340) |
| 361 | Red | 466 | 4.0 | (-6, -2) | arrived at (-6, -2) (360) |
| 361 | Gold | 468 | 3.9 | (-13, 12) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour (other stores: its settlement at (-7, 12) 16.7 days) (332) |
| 361 | Red | 657 | 1.0 | (0, -13) | hungry: it marches home (360) |
| 361 | Red | 662 | 1.0 | (-5, 6) | its pack is low and the land here is bare: it marches home (360) |
| 381 | Red | 466 | 4.0 | (-12, 3) | its line is cut: it can't carry a turn's food for its warriors (380) |
| 381 | Gold | 468 | 3.9 | (-13, 12) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour (other stores: its settlement at (-7, 12) 15.3 days, under a turn of its food) (365) |
| 381 | Red | 674 | 1.0 | (-5, 8) | arrived at (-5, 8) (380) |
| 381 | Red | 688 | 1.0 | (-6, 9) | arrived at (-6, 9) (380) |
| 381 | Red | 689 | 1.0 | (-3, 4) | its line is cut: it can't carry a turn's food for its warriors (379) |
| 401 | Red | 466 | 4.0 | (-12, 3) | its line is cut: it can't carry a turn's food for its warriors (400) |
| 401 | Gold | 468 | 3.9 | (-13, 12) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour (other stores: its settlement at (-7, 12) 15.3 days, under a turn of its food) (365) |
| 401 | Red | 711 | 1.0 | (-5, 1) | raised at (-6, -2) with 1 warriors from its clans (400) |
| 421 | Red | 466 | 4.0 | (-12, 3) | its line is cut: it can't carry a turn's food for its warriors (420) |
| 421 | Gold | 468 | 3.9 | (-13, 12) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour (other stores: its settlement at (-7, 12) 15.3 days, under a turn of its food) (365) |
| 421 | Red | 711 | 1.0 | (-5, 0) | posted at (-5, 0), on the way to its nearest rival or its farthest clan (409) |
| 441 | Red | 466 | 4.0 | (-12, 3) | its line is cut: it can't carry a turn's food for its warriors (440) |
| 441 | Gold | 468 | 3.9 | (-13, 12) | its line is cut: it can't carry a turn's food for its warriors (440) |
| 441 | Red | 711 | 1.0 | (-5, 0) | posted at (-5, 0), on the way to its nearest rival or its farthest clan (409) |
| 461 | Red | 466 | 4.0 | (-12, 3) | its line is cut: it can't carry a turn's food for its warriors (460) |
| 461 | Gold | 468 | 3.9 | (-13, 12) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour (other stores: its settlement at (-7, 12) 15.3 days, under a turn of its food) (452) |
| 461 | Red | 711 | 1.0 | (-5, 0) | posted at (-5, 0), on the way to its nearest rival or its farthest clan (409) |

### D6: the armies' latest reason every 20 turns, medium 8

| turn | civ | army | people | at | latest reason (turn) |
|---|---|---|---|---|---|
| 300 | Red | 755 | 4.0 | (8, 13) | its pack is low: it halts to live off the land (299) |
| 300 | Gold | 794 | 2.0 | (-16, 16) | forages at (-16, 16) (298) |
| 300 | Red | 817 | 1.0 | (12, 4) | goes to win clan 151 of 5.5 at (12, 4): unaligned, 4 steps from its stores (299) |
| 300 | Red | 820 | 1.0 | (8, 8) | arrived at (8, 8) (299) |
| 300 | Red | 823 | 1.0 | (12, 7) | arrived at (12, 7) (299) |
| 320 | Red | 755 | 4.0 | (9, 11) | its pack is low and the land here is bare: it marches home (319) |
| 320 | Red | 817 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 320 | Red | 823 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 320 | Gold | 848 | 1.0 | (-16, 16) | arrived at (-16, 16) (314) |
| 340 | Red | 755 | 3.0 | (8, 13) | its pack is low: it halts to live off the land (339) |
| 340 | Red | 817 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 340 | Red | 823 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 340 | Gold | 848 | 1.0 | (-16, 16) | arrived at (-16, 16) (314) |
| 360 | Red | 755 | 3.0 | (8, 13) | its pack is low: it halts to live off the land (359) |
| 360 | Red | 817 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 360 | Red | 823 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 360 | Gold | 848 | 1.0 | (-16, 16) | arrived at (-16, 16) (314) |
| 380 | Red | 755 | 3.0 | (8, 13) | its pack is low: it halts to live off the land (379) |
| 380 | Red | 817 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 380 | Red | 823 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 380 | Gold | 848 | 1.0 | (-16, 16) | arrived at (-16, 16) (314) |
| 400 | Red | 755 | 3.0 | (8, 13) | its pack is low: it halts to live off the land (399) |
| 400 | Red | 817 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 400 | Red | 823 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 400 | Gold | 848 | 1.0 | (-16, 16) | arrived at (-16, 16) (314) |
| 420 | Red | 755 | 3.0 | (8, 13) | its pack is low: it halts to live off the land (419) |
| 420 | Red | 817 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 420 | Red | 823 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 420 | Gold | 848 | 1.0 | (-16, 16) | arrived at (-16, 16) (314) |
| 440 | Red | 755 | 3.0 | (8, 13) | its pack is low: it halts to live off the land (439) |
| 440 | Red | 817 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 440 | Red | 823 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 440 | Gold | 848 | 1.0 | (-16, 16) | arrived at (-16, 16) (314) |
| 460 | Red | 755 | 3.0 | (8, 13) | its pack is low: it halts to live off the land (459) |
| 460 | Red | 817 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 460 | Red | 823 | 1.0 | (5, 11) | posted at (5, 11), on the way to its nearest rival or its farthest clan (317) |
| 460 | Gold | 848 | 1.0 | (-16, 16) | arrived at (-16, 16) (314) |

