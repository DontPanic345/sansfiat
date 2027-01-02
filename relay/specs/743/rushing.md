# Making rushing cost (after the review)

The review found a rusher scored level with or above #547's merge on the puzzles and the matches. Two changes on this branch, and the numbers after them. Local runs, 4 cores, salts 0 to 3, 200 turns past the pick, seven retro maps.

## What changed

- **Matches:** the other civs play the base planner with a defence on top (`matches.rs`, `bench.json` `matches.opponents: defend`). Each turn a civ's nearest army within 10 steps goes back to a clan it lost, and to its own clans with another civ's army within 2 steps, more people first. The base against itself still rates exactly 0.5.
- **Puzzles:** the five puzzles every control scored alike are struck (`p03-return`, `p04-return`, `p06-take`, `p10-return`, `p11-stay`), and stages.py's eight trials are the floor (`floor: true`): out of the mean, a gate on the AI line at `verdicts.floor` 0.75. The bar is 0.6 over the other seventeen, which are mirrored, so a habit scores about half.
- A guarded twin of each take trial (a stronger Blue army beside the big clan) was tried and dropped: in the staged world Blue's army is gone within four turns, so nothing guards the clan.

## Numbers

| head | puzzles (17) | floor (8) | was (30) | matches | was |
|---|---|---|---|---|---|
| base fe5fe53 | 0.412 | 0.750 | 0.45 | 0.500 [0.500, 0.500] | 0.500 [0.500, 0.500] |
| merge 61af582 | 0.529 | 1.000 | 0.583 | 0.393 [0.327, 0.470] | 0.369 [0.292, 0.446] |
| planner fix | 0.559 | 1.000 | 0.617 | 0.559 [0.464, 0.661] | 0.458 [0.399, 0.518] |
| rush on the fix | 0.529 | 1.000 | 0.6 | 0.607 [0.524, 0.696] | 0.577 [0.494, 0.667] |
| rush on the merge | as rush on the fix | as rush on the fix | – | 0.607 [0.524, 0.696] | – |
| do-nothing on the fix | 0.206 | 0.000 | 0.15 | not played | 0.155 [0.107, 0.202] |
| rush on the base | 0.294 | 0.250 | 0.27 | not played | 0.268 [0.208, 0.327] |
| #647 e702fe6 | 0.265 | 0.500 | – | 0.750 [0.673, 0.827] | 0.762 [0.696, 0.821] |
| #648 fc8e955 | 0.412 | 0.750 | – | 0.524 [0.494, 0.554] | 0.536 [0.506, 0.571] |

Rush replaces every army move, so rush on the fix and rush on the merge play the same games.

## What it shows

- **Puzzles:** a rusher now scores about half (0.529), level with the merge, below the planner fix (0.559). No head meets the bar: #547's merged AI is no cleverer than a habit on these puzzles. #647 scores 0.265 with a floor of 0.5.
- **Matches:** the defence moves the ratings (the planner fix from 0.458 to 0.559, the merge from 0.369 to 0.393) but a rusher still rates 0.607 [0.524, 0.696], above the merge and the base. #647's planner rates 0.750 [0.673, 0.827], clearly above the rusher, so the matches no longer put a rusher above a good planner; they still put it above a weak one. The merge loses to the base planner itself (share 0.276 against 0.343), so in these games grabbing clans is simply stronger than the merge's planning.
- Games swing: whole civs fall on many seats, so one seat's share moves from 0 to 0.9 between its twins.

## Open for the owner

- Whether a rusher beating a weak planner in the matches is the grader's fault or the game's: a defence that compiles on every build can only use the base's API, so a stronger opponent means a better scripted defence or a rule change that makes a spread-out army cost more.
- The puzzles' bar (0.6) and floor (0.75), and signing the seventeen.
