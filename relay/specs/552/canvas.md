# The page, played (build-3)

Row 13 is the review's. Two games of a hundred turns past the pick, on the page alone: small 61288 as Gold, medium 9 as Red. The faults are ranked by what
they cost the player. "Before" is the build of `d4fd30e`; each script below fails on it (run there, five of five) and passes now.

## Fixed

| # | Fault, and where I met it | Now | Script |
|---|---|---|---|
| 1 | **Route to… froze the page for good** (medium, t364): the route's turns, a row this piece added, walked a pass no trail lies on yet, and never got there | Turns are the route's own days over a day's labour | `route.mjs` |
| 2 | **Nothing said my capital was about to fall.** Red's army stood two turns off with nobody at home (small, t232); it takes the capital, and the game, by ending a turn there | An alert with who, how many and how soon, once as it starts and again when the last guard leaves | `threat.mjs`, `core/tests/threat.rs` |
| 3 | **What to do next was under the fold**: the buttons, Reach and Capital rows all needed a scroll at laptop | Buttons stay at the panel's foot; Reach and Capital are at its top | `sight.mjs` |
| 4 | Reach named one clan. With that one taken or bad there was no next step | It names three, best first, and says a clan is hungry only when it is | `sight.mjs` |
| 5 | Raise… offered 10 and made 2, silently | It stops at the people who can come and says why; and says when it makes a second army beside one | `words.mjs` |
| 6 | Keep took a press a food, dozens to undo its default, and stopped the gift unsaid | Keep… is one order; the Gift row says when Keep stops it | `words.mjs`, `store.mjs`, `buttons.mjs` |
| 7 | **An army that marches hungry was told only "loses a warrior".** Mine reached Red's empty capital (small, t320), stood there and surrendered. A cut-off army also lost its "Marching to" | It says where it goes, its turns, and that it surrenders if it stops where a rival's land cuts its line | `words.mjs` |
| 8 | Signpost… armed with no idea where: nearly every tile is worth 0% | The tiles that would draw a daughter light up, nearest first in the panel, each a link | `posts.mjs`, `core/tests/threat.rs` |
| 9 | A scout's errand emptied the store unsaid, and a route on open ground gains nothing unsaid | The hint gives the food it takes; the route says its trails to lay and laid | `route.mjs` |
| 10 | The map moved under the pointer when the panel's height changed | The panel keeps one height | `sight.mjs` |
| 11 | A clan's tooltip didn't say whose it was; the open legend covered half the map | It says "(yours)", "(Red's)", "(no civ's)"; the legend opens by itself only on a wide window | `sight.mjs` |
| 12 | "People leave for others" was an alert every few turns, with nothing to do about it; the Why list repeated the ledger | Feed only; the two repeated notes are gone | `threat.mjs`, `core/tests/alerts.rs` |
| 13 | **Forage and Pillage stayed live on ground already stripped, and brought nothing, unsaid** (small 2, t351 and t337, the review's play) | Greyed with the turns the ground still rests; the Food in row says it | `words.mjs` |

Before and after: `play/small-61288-t235.png` and `play/small-61288-t259.png` (the panel); `play/after-sight.png`, `after-route.png`, `after-threat.png`,
`after-posts.png`, `after-words.png` (each fix, staged).

## Left, and why

1. **No settlement in 200 turns.** A daughter lives where no clan gathers, and clans gather every tile by the pick. The post on
   medium at (5, 3) was one of three lit tiles; other clans took its ground within 27 turns. A rule: an idea for the owner.
2. **An army on an empty capital can surrender instead of taking it**, when hunger's third turn comes the turn it arrives (small, t320). The
   order of the two is a rule: an idea. The panel warns now (7).
3. **Won clans don't raise the levy.** Red went from 8% to 20% and its levy stayed near 11: a won clan trades at the festival nearest it, not at
   mine. The page shows both truths, but no row joins them. A rule and a new row: an idea.
4. `CampCutOff` alerts on nearly every planned march past the line (`play/alerts.md`).
5. The gift on medium reached no clan for a hundred turns: the nearest market with visitors is 10 steps off. The row says so.
6. A scout never got a longer way than its trails: 28 turns of search toward (19, -4) found nothing to use. Each trip starts with what the store
   has, and an army is always waiting for the same food.

## Is there always something worth doing next?

Mostly. The Reach row carried both games: every column had a next clan, its turns and its odds. What a deed brought is said too: joined,
freed, lost, surrendered, each with where. What isn't said is why winning clans doesn't feed the next army (left 3), and that is what the second
half of both games turned on: 44 and 46 turns with no order are mostly waiting for a store to refill. The loop is one loop, raise, win, disband.
The settlement, the signpost and the scout, which should break it, never paid on either map.
