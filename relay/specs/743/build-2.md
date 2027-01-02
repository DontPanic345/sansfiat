# build-2: #547's page checks, the text view, the stage tests and the judge

You add the page half of the rule checks: `relay/grade/page.mjs` drives a build's page in
headless Chrome from build-1's positions, does each check as a player does, reads what the page
shows, and saves a screenshot at each check's moment. Then the checks only the CLI can make.
Read `relay/specs/743/spec.md` (decisions 3 to 6 and 15), build-1's summary and
`relay/grade/README.md`, then `relay/bench/547/rubric.md` (P1 to P12) and the two page grades:
`git show origin/bench/547-pages:relay/bench/547/pages/647/page.md` and `…/648/page.md`. You
change no game code and no Relay step.

## The lines you own

From `checks.md`, word for word:

- **D1, part 1 (the page half):** "Page checks drive the page in headless Chrome through
  `www/play/live.mjs`, as a player does, and read what it shows. GitHub's `ubuntu-latest` runners
  ship Chrome, so nothing is downloaded. A check looks for the fact (the clan's civ in its panel,
  the win in the feed), not for exact wording, since each build words things its own way. Where
  a fact isn't found, the check is not met and the results say what it looked for." And from part
  5: "The page checks save a screenshot at each check's moment, the same moments for every build,
  and keep them with the results." Proof: every page check writes `shots/<id>.png` at its moment;
  a fact not found prints what was looked for and where.
- **AC5:** "On the heads of #647 and #648, the page checks agree with their page grades on
  `bench/547-pages`, or the results say where and why they differ." Proof:
  `relay/specs/743/pages.md`: each check's verdict on both heads, what it looked for, and for each
  difference the page grade's own words and the grader's reason. Met when every P1 to P12 verdict
  agrees or each differing one carries a reason; not met when a verdict differs with no reason.
- **D4, your part:** #547's page checks look for values, never a build's wording.

## What to build

1. **`relay/grade/page.mjs`**: `open` from `ENGINE/www/play.mjs` (spec decision 4: live.mjs's own
   primitives), serving the build's `www/` as `play.mjs` does. Per check: open the page, stage the
   position with `game.stage(spec)` and wait for the main phase (`www/play-stage.mjs`'s `stage`
   at the base shows how), then run the check's `do` as clicks: select a unit by clicking its tile
   until the stack comes round to it (live.mjs's `select`), `command` (right-click) the target,
   the end-turn button for `end`, the Raise stepper for `raise`, the Claim button and tile clicks
   for `claim`. Read the panel (select the clan's home the same way), the feed items new since
   the last step, the bar's Standing, the alerts and `game.inspect`. Save `shots/<id>.png` at the
   check's `shot` moment. A page error or a step the page refuses is the finding: not met, with
   the error.
2. **#547's page checks** in `relay/bench/547/grade/rules.json`, `kind: "page"`, on build-1's
   positions (add a position only through `positions.mjs`):

| Id | Rubric | Doing | Met when, by value |
|---|---|---|---|
| P1 | P1 | E1 and E2 on the page | H's panel and inspect give Red; a feed item names H's clan and Red; Z's panel gives no civ or unaligned; two armies win H2 |
| P2 | P2 | E3 and E4 on the page | after one end R's panel gives no civ; after two, Red; R2 unaligned while away, Red on return |
| P3 | P3 | E5 on the page | H and R give Red on each of three ends |
| P4 | P4 | E6 on the page, the claim by the Claim button | L's panel gives its own civ or none, not Blue; C's stays unaligned |
| P5 | P5 | E7 on the page | S and T unchanged |
| P6 | P6 | the bar's Standing before and after P1's win, and before and after a raise | it rises by H's share at the win (to 0.001); the raise moves it by no more than the turn's change with no raise |
| P7 | P7 | Red's, Blue's and an unaligned clan's panels; the text view (below) | each panel names its civ or unaligned; the text view names each listed clan's civ |
| P8 | P8 | P2's first end; the text view | R's panel holds `turn` beside Red's name, or the synonyms `bench.json` lists; so does the text view |
| P9 | P9 | P2's first end, `game.inspect` | civ null, and a field holds Red's id |
| P11 | P11 | the Tests screen (`?tests`) | it lists E11's new tests |
| P12 | P12 | `sansfiat sweep --judge --json` (its own job, about 4 minutes) | each map's led civ has a row whose key names reach, with a Standing and a rank |

   P10 is replaced by the puzzles and the matches (spec, D3 of `checks.md`); the results print
   "P10: see puzzles and matches".
3. **The text view** (spec decision 15): `sansfiat play --game F --seed 2 --size small --civ 1
   --no-fight`, lines on stdin: raise an army at Red's capital and send it to the nearest rival
   home its supply reaches (find it on the base and write it into the check), end turns until the
   army has stood one turn on it, then read the view. A game where the clan is never freed gives
   "not reached", not "not met".
4. **`grade.mjs page`** and **`grade.mjs cli`** (P12 and the text view), each printing JSON lines
   as `rules` does.

## What works, and how you prove it

- **The facts on #647 and #648.** Run `page` and `cli` on e702fe6 and fc8e955 (worktrees, the wasm
  and `cargo build --release -p sansfiat` in each). Expected from the page grades: #647 meets all
  but P3 partly (its rival-land half, which the position reaches, so it may agree now as met);
  #648 meets all but P7 partly (its text view names only the clans it lists) and P10 not met
  (puzzles and matches now). Where yours differ, read the screenshot and the page grade's words,
  and either fix the check (a fact you looked for wrongly) or name the reason in `pages.md`. Never
  tune a check to one build's wording: widen it to the value.
- **The same twice.** Run `page` twice on one head: the verdicts are identical.
- **Time.** The page job, all checks, ends in 5 minutes on a 4-core runner (time it here; this
  runner is one). Group checks that share a position into one page load where that saves time,
  and keep each check's moment fixed.

## Size and what the next steps rely on

About 4 files and 700 lines, plus the checks. build-5 runs `page` and `cli` in their own jobs and
gives `shots/` to the look; each screenshot is named by its check id, and the check's line of
#547 sits beside it in `rules.json`. Write `relay/specs/743/pages.md` and name it in your summary.
