# Build 2 · Read allegiance and watch it change

What is on screen, how to replay it, and what each reading was. Engine `SAVE_VERSION` 35 (build 1's rules); nothing
here moves a digest. Replay from `engine/`: `./build-web.sh` once, then the two page scripts below.

## What was built

| Where | What |
|---|---|
| `core/src/outlook.rs` | `Reach.home: Option<HomeTo>` replaces `Reach.claim`. `home_to` names the nearest home an army can walk to (a path from the army, or the capital with none; a home with another civ's army on it is passed over): `Finish` (the civ's army alone on a clan it freed this turn: stay), `Win` (a free clan, one end alone), `Free` (a rival's, two ends). The gift and a rival tile in the ring stay as before. `claim_to` is untouched and `pub`: build-3's historical control uses it; the line and the legal list no longer offer it. |
| `cli/src/view_clans.rs` | The roster by civ: every living clan as `id@(q,r) people`, a clan freed this turn first and `freed by your army` / `freed by Blue's army`; and the freed note on the unaligned list. `view.rs` calls it. The claim order's legal line no longer advertises a "claim in reach", and says a clan keeps its civ wherever its home is. |
| `www/panels-clan.js` | The clan panel (split out of `panels.js`): `Civ` (the civ's name, `Red (yours)` only for the led civ, `Unaligned`), `Next end` (a freed clan: `You win it if your army stays alone on its home another turn`, or `Blue wins it if its army stays…`), `On its home` (no army / one civ's army alone / contested), lists `Armies on its home` and `Also lives here` (co-residents, each with whose it is) that select. `clanRow` is the one row every list uses (festival, tile, settlement). |
| `www/screens/tests.js` | The Tests screen picks a tile (a click) and reads its armies, scouts and clans in words under the controls (`#tests-reading`); `game.map` is that map while the screen is open, `game.testLayout()` gives its tiles. |
| `core/src/stage_fact/clans.rs` | New facts: `residents` (living clans at a home by civ or unaligned), `household`, `residentsFreedBy`, `neutralOnLand`, `standing`, `standingKept` (Standing the same before the turn's orders and after them). `events … thisTurn` is the turn that has just ended (it matched nothing before). |
| `core/stage/` | Exactly two new cases, listed in `stage_test::LIST`: `army-wins-and-frees-homes`, `contested-homes-change-nothing`. |
| Feed / alerts | `ClanFreed` text says the freeing civ wins it by staying alone another turn; the CLI feed and the page's `mine` mark include a freeing the led civ did; the alert is only for a loss (`world.rs` `alert_key`). |

Checked for obsolete causes: `feed.js` (kinds), `inspect.js` (no wording), `panels-land.js` (clan rows now
carry whose they are), the Standing tooltip (already land-free), the end screen (Standing only). The Reach tooltip
and the claim order's legal line were rewritten. `claim` editing and land orders are as before.

## AC7 · the two cases

Page: `node relay/specs/639/play-clans.mjs --only tests --out DIR` (Start → Tests → each case, Step, click a tile).
`cargo test -p engine --test stage_list` and `--test stage_fact` carry the same holds in core; the page's own
`www/play/tests.mjs` and `www/check.mjs` pin the list at thirteen.

Case 1 `army-wins-and-frees-homes` (6 turns; h = (0, 0) holds clans 12 unaligned and 13 Blue's, k = (0, -1) clan 14
Blue's; Red's fed 6-warrior army starts at (-1, 0); capitals eight tiles off, out of every market's reach):

| Turn | Reading on screen (click h or k) | Holds |
|---|---|---|
| 1 | h: `Army 15: Red`; `Clan 12 … yours`; `Clan 13 … unaligned, freed by Red; Your army, alone; You win it if your army stays alone on its home another turn` | joined at once vs freed, `clanJoined`/`clanFreed` once each |
| 2 | h: both clans `yours`, no `freed by` | the freed one won by staying |
| 3 | h: both `yours; No army` (army left); k: `Clan 14 … unaligned, freed by Red; Your army, alone` | persistence after departure; a second home freed |
| 4 | k: `Clan 14 … unaligned; No army`, no `freed by` | the gap: the hint expired, the clan stays unaligned |
| 5 | k: `Clan 14 … yours; Your army` | the return wins it |
| 6 | verdict `Passed`, 7 of 7 held | `clanFreed` events = 2 |

Case 2 `contested-homes-change-nothing` (3 turns; Red leads; C = (0, 0): unaligned clan 16 and Blue's 17 with Red's
and Blue's armies; S = (-2, 2): unaligned clan with Red's scout alone; W = (2, -2): unaligned clan inside Gold's zone;
D = (3, -3): unaligned clan with Gold's army alone; n, m = (-7, 0), (-6, 0): unaligned clans on Red's land after its
Raise and Claim):

| Turn | Reading | Holds |
|---|---|---|
| 1 | C: both armies, `unaligned; Contested`, `Blue's; Contested`. S: `Scout 13: Red`, `unaligned; No army`. W: `unaligned; No army`. D: `Clan 19 … Gold's; Gold's army` (joined). m: `unaligned`, on Red's land | no join/free event at C, S or W; Gold's join once; `neutralOnLand` > 0, `standingKept` across Raise + Claim |
| 2 | the same | the same scene, both armies alive |
| 3 | C: Red's army gone to (-1, -1); both clans `Blue's; Blue's army` | Blue alone won the unaligned clan |

Controls: with no march order case 1 fails on turn 1; with Red's army kept on C case 2 fails on turn 3; with the Claim
order removed it fails on turn 1 (`core/tests/stage_fact.rs`). Perturbing `allegiance::step` locally, then restoring:
(a) `s.len() == 1` → `!s.is_empty()` (two civs act) fails `contested-homes-change-nothing: failed on turn 1`;
(b) the rival branch `free(...)` → `{}` fails `army-wins-and-frees-homes: failed on turn 1`. The file is restored and
`stage_list` passes.

Verdict: met. Both cases show the conditions (armies, clans, cloth words, border) and finish held; a case with an
empty tile, a dead army or a wrong scene fails a named hold above.

## D7 · a real front, small 6

Page: `node relay/specs/639/play-clans.mjs --only front --out DIR` (about two and a half minutes). Lead Red, raise a
3-warrior army and a 3-warrior guard (a capital with no army falls: the first run lost the game on turn 254 without
one), Move the army to the nearest aligned rival clan's home, End turn.

| Turn | `game.inspect('#369')` | Panel / text |
|---|---|---|
| 251 (army raised) | `civ 411` (Blue), `freedBy null`, 7 steps off at tile 668 | `Civ: Blue`; `On its home: No army` |
| 252–256 | the same; army at 505, then 619, then arrives | |
| 257 (freed turn) | `civ null`, `freedBy 410` | `Civ: Unaligned`, `Next end: You win it if your army stays alone on its home another turn`, `On its home: Your army, alone`; `Armies on its home: Army 416`; text roster `369@(9,-1) 5.1 freed by your army`, reach line `army 416 stands alone on clan 369's home at (9, -1), freed this turn: staying alone one more end wins its 5.1 people`; feed `Clan 369 is freed from Blue by Red's army alone on its home: it is Red's if that army stays alone another turn` |
| 257, saved and reloaded | the same (`civ null`, `freedBy 410`), panel still says `Next end` | |
| 258 (one more end, army stays) | `civ 410`, `freedBy null` | `Civ: Red (yours)`, no `Next end`; feed `Clan 369 joins Red: Red's army stands alone on its home` |
| gap fork from the 257 save: army moves to 619 | 258: `civ null`, `freedBy null`; 259: the same | no `Next end` line (expired); a clan nobody holds |
| …and returns | 261: `civ 410` | the gap reset nothing |

`inspect` of the occupier `#416`: `civ 410`, at tile 668; the co-residents of the home are read by `Also lives here` rows
that select, each with whose it is. Unit tests for the not-stale cases the page can't stage: a market join forgets the
marker and a fall sets none (`core/tests/allegiance.rs`, build 1).

Text view (`front-freed.save.json`, the freed turn, saved by the page; `play --game` prints the view and reads it):

    sansfiat play --game front-freed.save.json < /dev/null | grep -n "369"
    sansfiat inspect front-freed.save.json '#369'   # civ null, freedBy 410
    sansfiat inspect front-freed.save.json '#416'   # civ 410 (the occupier)
    # next end:  printf 'end 1\n' | sansfiat play --game win.json  -> "Clan 369 joins Red", inspect civ 410, freedBy null
    # gap fork:  printf '{"type":"move","unit":416,"to":619}\nend 1\n' | sansfiat play --game gap.json
    #            -> inspect '#369': civ null, freedBy null; one more end the same

The roster puts the clan outside the largest list and the market's reach (an unaligned clan far from Red's market is
in `unaligned:`) on its owner's line, addressable by id; a rival's clan is under that civ. The pick view stays under 100
lines (`cli/tests/play.rs`: the unaligned list names five clans, not eight, since the roster lists them all).

Verdict: met on the real front. Not run: a capture of an AI-held home by the AI, and a market join of the freed clan
(unit-proved in build 1); build 4 reads the AI forks.

## Not done, said plainly

Nothing in the brief is left out. Two things differ from the brief's wording: `Reach` gives one named home (the
nearest), not the whole list, so the line stays one line; and the text view's roster is one line per owner, long on
the big maps (105 unaligned clans at the small 2 pick), not a table.
