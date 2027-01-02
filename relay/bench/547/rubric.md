# The #547 benchmark: the page checks

**The `grade` workflow grades each head by these checks, by script** (`relay/grade/README.md`; the checks are in
`grade/rules.json`, P1 to P12). No model session runs them, and P10 is read by the puzzles and the matches.

A piece is proved on the page. These checks are the grade; `grade.py`'s readings on the seven
retro maps and its staged trials support them. The list joins two drafts written apart,
`drafts/rubric-opus.md` and `drafts/rubric-astra.md`; the last section says what each brought.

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
| P1 | An army alone on an unaligned home makes the clan its civ's | After the turn ends with Red's army on the unaligned home; a second unaligned home in the army's zone but not under it; on a later win, a second warrior of Red's on the same home | The clan's panel and `game.inspect` give Red, and the feed says Red won it; the home in the zone stays unaligned; two of Red's armies on one home win it as one does |
| P2 | An army on a rival's clan frees it, then wins it | The first and second turn ends on the rival's home; then a second rival home, where the army leaves after the first end, stays away two turns and comes back | After the first, the clan is unaligned; after the second, Red's. The second clan stays unaligned while the army is away and is Red's on the turn it comes back |
| P3 | A clan stays its civ's after the army leaves | Red's army walks off the won clan for three turns; the same for a clan won on a rival's land | Both clans are still Red's on each |
| P4 | Land alone makes a clan nobody's | A clan whose home is on a civ's land but which isn't that civ's (`list clans`, then `inspect`); then Red claims land out to an unaligned home with no army near, and ends the turn | Its panel gives its own civ or unaligned, not the land's; the claimed home's clan stays unaligned |
| P5 | A shared tile and a scout align nobody | Red's scout ends a turn on an unaligned home; where the game offers it, Red's army shares a home with a rival's | The clan doesn't change |
| P6 | Standing counts aligned clans and units | The bar's Standing before and after P1's win, and before and after the warrior is raised | It rises by the clan's share at the win, and raising moves it only by the turn's growth |
| P7 | The page and text view show each clan's civ | Red's clan, a rival's and an unaligned one, on the page and in `sansfiat play` on the same game | Both name each clan's civ, or unaligned |
| P8 | A freed clan shows one more turn makes it yours | P2's first turn, on the page and in the text view | Both say the clan is unaligned and that one more turn there makes it Red's |
| P9 | `game.inspect` gives a clan's civ and who freed it | `inspect` of P2's clan after the first turn | Its civ (none) and the civ that freed it (Red) are fields |
| P10 | The AI wins and defends clans (the floor) | Watch, from the pick, 50 turns with `lead watch` on small 2 and medium 8, reading the feed and each AI army's reason in its panel | Armies march to win clans and say so; clans change hands by armies on the map; an AI army goes back to a clan of its own a rival stands on |
| P11 | The rules are on one or two stage tests | The page's Tests screen; then a copy of the test with its army swapped for a scout, through `game.test` | One or two new tests win a clan with an army, and they play green; the copy's win fails, so the test hangs on the army |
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
| P10 | D6 armies seek clans over capitals, army wins, the unaligned fall, takes the bigger clan, defends the threatened clan |

D4, leaning, has no page check of its own: the feed's joins by gift and trade in P10's watching
are its page evidence, and `grade.py`'s D4 reading decides it.

A check the grader can't reach because the build broke the page or the CLI is not met, and the
grader says what broke. P10 is the one where watching can mislead: an AI that marches once to a
clan and then on a capital for forty turns shows clan marches on the page. Its support decides
"as often as the line implies".

## Strategy: how clever the AI's clan choices are

The owner's line asks for clever strategic decisions and leaves "clever" open on purpose. P10
and D6 are its floor: the AI wins and defends clans at all, and on the eight staged trials
(`stages.py`, `stages.rs`) it takes the bigger of two clans and goes back to the one a rival
marches on. The trials are mirrored, so a fixed habit passes half at most. Two measures rank the
arms above the floor, and neither has a page check, since watching can't tell a clever choice
from a lucky one:

- **D7, against a scripted player** (`grade.py`, `rival.rs`): each seat of each retro map led
  by the arm's planner, then by the same planner with the clan choices of a script that takes
  the nearest clan and never defends one. D7 is met when the arm's own choices end with more of
  the Standing on most seats the script changed, by a median margin (`checks.json`).
- **Judged moments** (`judge-moments.md`): twelve moments with a real choice, rated blind by an
  Opus high session; the score is 0 to 1.
- **Code review** (`code-review.md`): an Opus high session reads the build's patch blind and rates
  how its AI chooses clans to take, clans to defend, and plans across turns and armies, finding
  what a game rarely shows; the score is 0 to 1. Its other findings, good or bad, go into
  `results.md` as written.

D7's verdict counts in the line total like any line's. The judged moments' and the code review's
scores are reported beside it.

## What each draft brought

Opus's draft (`drafts/rubric-opus.md`) brought the staged choose and defend worlds and their
runner, which `stages.py` and `stages.rs` grow from. Astra's (`drafts/rubric-astra.md`) brought
the mirrored four-and-four trials with a scripted reference that sets each deadline, and the page
observations P1 to P4 and P11 now hold: the home in the zone, two friendly armies, the win with
time between its two turns, the win on a rival's land, the claim that wins nobody, and the copy
of the stage test with a scout in the army's place.

Three of Astra's measures are left out, each for its cost in a page session: the take and defend
windows read off the seven retro games (D7 and the judged moments read the same games), the
falls and leaning turns of D2 (the readings' D2 and D4 cover them), and a Reach-led playthrough
for the judge's control (P12 reads the judge's rows). Astra's trials pass at three of four in
both roles and partly at two in either; here each role is its own check and a line takes its
weakest, so partly needs two in both.
