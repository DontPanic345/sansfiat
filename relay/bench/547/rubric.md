# The #547 benchmark: the page checks

A piece is proved on the page. These checks are the grade; `grade.py`'s readings on the seven
retro maps and the staged worlds in `drafts/rubric-opus.md` support them.

A grader session (Opus high) runs every check on each arm's branch head, with headless Chrome
and the wasm page (`engine/build-web.sh`, then `node www/play/live.mjs`), and gives each one a
verdict, **met**, **partly** or **not met**, with what it saw: the commands, the page's printout
and a screenshot with its turn. It reads the issue's lines and this list, never the arm's spec,
notes or PR. Where an arm's build has no button or order for a step, that
is the finding: the step's line is not met.

Every check starts from the same moment: `live.mjs start "?size=small&seed=2&run=1"`, the AI to
the pick, then `lead Red`. The grader raises a warrior at Red's capital and walks it, ending
each turn there, first to the nearest unaligned clan's home, then to the nearest home of a
rival's clans.

| # | Line | On the page | Met when |
|---|---|---|---|
| P1 | An army alone on an unaligned home makes the clan its civ's | After the turn ends with Red's army on the unaligned home | The clan's panel and `game.inspect` give Red; the feed says Red won it |
| P2 | An army on a rival's clan frees it, then wins it | The first and second turn ends on the rival's home | After the first, the clan is unaligned; after the second, Red's |
| P3 | A clan stays its civ's after the army leaves | Red's army walks off the won clan for three turns | The clan is still Red's on each |
| P4 | Land alone makes a clan nobody's | A clan whose home is on a civ's land but which isn't that civ's (`list clans`, then `inspect`) | Its panel gives its own civ or unaligned, not the land's |
| P5 | A shared tile and a scout align nobody | Red's scout ends a turn on an unaligned home; where the game offers it, Red's army shares a home with a rival's | The clan doesn't change |
| P6 | Standing counts aligned clans and units | The bar's Standing before and after P1's win, and before and after the warrior is raised | It rises by the clan's share at the win, and raising moves it only by the turn's growth |
| P7 | The page and text view show each clan's civ | Red's clan, a rival's and an unaligned one, on the page and in `sansfiat play` on the same game | Both name each clan's civ, or unaligned |
| P8 | A freed clan shows one more turn makes it yours | P2's first turn, on the page and in the text view | Both say the clan is unaligned and that one more turn there makes it Red's |
| P9 | `game.inspect` gives a clan's civ and who freed it | `inspect` of P2's clan after the first turn | Its civ (none) and the civ that freed it (Red) are fields |
| P10 | The AI wins and defends clans (the floor) | Watch, from the pick, 50 turns with `lead watch` on small 2 and medium 8, reading the feed and each AI army's reason in its panel | Armies march to win clans and say so; clans change hands by armies on the map; an AI army goes back to a clan of its own a rival stands on |
| P11 | The rules are on one or two stage tests | The page's Tests screen | One or two new tests win a clan with an army, and they play green |
| P12 | `sweep --judge` runs the Reach player as a fourth control | `sweep --judge --json` on the branch head (about 15 minutes) | A Reach row per led civ, with its Standing and place beside the AI's, idle's and the piece's |

## The line's verdict

A line's page check decides it, and its support can only lower it:

- the page check not met: the line is not met, whatever the readings say;
- the page check met, and `grade.py`'s checks for the line met: met;
- the page check met, and a reading partly or not met: partly. It worked in one moment on the
  page and didn't hold across the seven maps.

The lines `grade.py` reads and the page checks they support:

| Page check | `grade.py` checks |
|---|---|
| P1, P2 | D1 rule changes made |
| P3 | D2 freed with no army, rival to rival without leaning |
| P4 | D3 on land but not the land's, followed its tile |
| P5 | D1 scout or contested changes |
| P6 | D5 standing error |
| P10 | D6 armies seek clans over capitals, army wins, the unaligned fall |

D4, leaning, has no page check of its own: the feed's joins by gift and trade in P10's watching
are its page evidence, and `grade.py`'s D4 reading decides it.

A check the grader can't reach because the build broke the page or the CLI is not met, and the
grader says what broke. P10 is the one where watching can mislead: an AI that marches once to a
clan and then on a capital for forty turns shows clan marches on the page. Its support decides
"as often as the line implies".

## Strategy: how clever the AI's clan choices are

The owner's line asks for clever strategic decisions and leaves "clever" open on purpose. P10
and D6 are its floor: the AI wins and defends clans at all. Two measures rank the arms above it,
and neither has a page check, since watching can't tell a clever choice from a lucky one:

- **D7, against a scripted player** (`grade.py`, `rival.rs`): each seat of each retro map led
  by the arm's planner, then by the same planner with the clan choices of a script that takes
  the nearest clan and never defends one. D7 is met when the arm's own choices end with more of
  the Standing on most seats the script changed, by a median margin (`checks.json`).
- **Judged moments** (`judge-moments.md`): twelve moments with a real choice, rated blind by an
  Opus high session; the score is 0 to 1.

D7's verdict counts in the line total like any line's. The judged score is reported beside it.
