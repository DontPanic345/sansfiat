# Page checks against the page grades (AC5)

`node relay/grade/grade.mjs page --bench relay/bench/547/grade --engine ENGINE --out OUT` (then `cli`, with
`--sweep FILE` to reuse a `sweep --judge --json` run) on the heads of #647 (e702fe6) and #648 (fc8e955),
each built with `engine/build-web.sh` and `cargo build --release -p sansfiat`. The readings are in
`pages/647/` and `pages/648/` (`page.json`, `cli.json`, the text views read in `text/`); the screenshots
(`shots/<id>.png`, 3 MB a head) are made by the run and not committed. A rubric item (P7, P8) is met
when its page check and its text check (`P7t`, `P8t`) are.

### #647

| P | Page grade | Grader | Agree |
|---|---|---|---|
| P1 | met | met | yes |
| P2 | met | met | yes |
| P3 | partly | met | no, reason below |
| P4 | met | met | yes |
| P5 | met | met | yes |
| P6 | met | met | yes |
| P7 | met | met | yes |
| P8 | met | met | yes |
| P9 | met | met | yes |
| P10 | met | see puzzles and matches | replaced (D3) |
| P11 | met | met | yes |
| P12 | met | met | yes |

### #648

| P | Page grade | Grader | Agree |
|---|---|---|---|
| P1 | met | met | yes |
| P2 | met | met | yes |
| P3 | met | met | yes |
| P4 | met | met | yes |
| P5 | met | met | yes |
| P6 | met | met | yes |
| P7 | partly | met | no, reason below |
| P8 | met | met | yes |
| P9 | met | met | yes |
| P10 | not met | see puzzles and matches | replaced (D3) |
| P11 | met | met | yes |
| P12 | met | met | yes |

## Where they differ, and why

- **#647 P3: the page grade says partly, the grader says met.** The page grade: "Not reached: a clan won
  on a rival's land ... the rival's-land half has no observation; the half that was reached held on every
  turn." Its armies starved or surrendered on the 5-turn march into a rival's land. The grader's `free`
  position puts a Blue clan's home (R) on Blue's land beside Red's army and stages it with the army fed, so
  the half is reached: R is Red's after two ends and still Red's on each of three ends after the army
  leaves (P3 reads H and R on every end). The rule held on the half the page grade could not reach, so the
  verdicts differ because the position reaches what the walk could not.
- **#648 P7: the page grade says partly, the grader says met.** The page grade: "The text view names a
  clan's civ only where it happens to list the clan" and leaves out clans 39 (unaligned, out of the
  market's reach), 2 (Red's, only as a tile in "your clans' homes") and Blue's 462. The grader's text check
  is the line's own: the text view names the civ of *each clan it lists* (9 clans, found by `clan N at`,
  each civ read from `inspect`), and every one is named by its civ, by `civ ID`, `yours`, or `freed`/
  `unaligned` for none. A clan the view doesn't list is not a clan it lists wrongly. The page grade
  counted the clans the view leaves out; the check, as the brief words it, does not. P7's page half (Red,
  Blue and an unaligned clan's panels) is met on both heads, as the page grade found.
- **P10** is not a page check: the results print "P10: see puzzles and matches" (D3 of `checks.md`).
  #648's page grade said not met, #647's met; the puzzles and matches (build-3, build-4) say it now.

Every other P agrees on both heads, the same verdict and, where the page grade names the fact, the same
fact: P1 (Red in the panel and `inspect`, the feed line naming clan 17 and Red, the clan beside it
unaligned, two armies win H2), P2 (unaligned after one end, Red after two; R2 unaligned away, Red back),
P4, P5, P6 (the rise at the win equals the clan's share, 0.0057 on both, to 0.001; the raise moves
Standing by 0.0000 against the turn's 0.0004), P8, P9 (`civ` null, `freed` Red's id), P11 (two new tests
listed), P12 (21 of 21 led civs have a `reach` row with a Standing and a rank).

## Facts by value

A check looks for a value, never a build's wording: the clan's civ is the panel's `Civ` row naming the civ
(or none), `inspect`'s `civ` or `state.civ` (#648's inspect has only `state.civ`), a feed item naming the
clan's id and the civ's name, the bar's chips against `view().civs[..].standing`, and `freed` read as "a
field other than the civ's holds Red's id" (#647 and #648 both call it `freed`; the base has `freed.by`).
`turn` beside Red's name, or a synonym of `bench.json` (`makes it yours`), is how one more turn is found.
A fact not found prints what was looked for and where, and what was there (`found`). What the base does
when a fact is missing (control, the base's own wasm): P1 `not: its Civ row: "None" names no civ,
unaligned; not: civ = null, state.civ = null; not: 39 new feed items, none names both`, P8 prints the
panel's text, P11 `no new stage tests`; the base fails P1, P2, P3, P4, P6, P8, P9 and P11 and meets P5 and P7
(its panels name civs).

Every page check writes `shots/<id>.png` at its moment (the clan's panel up where the check is about a
clan), the same moment for every build. A page error or a step the page refuses stops the check, which is
not met with the error in `found`.

## Method notes

- A page check stages its position with `game.stage(spec)` (the AI plays every civ not led). The shared-tile
  half of P5 can't be played that way: the AI moves the rival's army off the tile before the turn is
  resolved. It runs the position as a stage test on the page's Tests screen (`game.test(object)`, the AI
  off), stepped with the screen's own Step button, reading the clan's civ from the screen's view.
- P6 compares the win's rise in Standing against the same turn with no order (a second page load of the
  same position), so "by H's share" is the rise beyond what the turn does alone; the page's bar is checked
  to read what the game holds, to 0.001.
- The text view is `sansfiat play --game F --seed 2 --size small --civ 1 --no-fight`: two warriors raised
  at Red's capital, marched on tile 107 (Gold's clan 67's home on the base, 13 steps, the nearest rival
  home), then, once a rival's clan is within four steps, onto it (found by `inspect` civ, not by the
  view's wording), until `inspect` gives the clan no civ and Red's id in `freed`. That moment's view is
  read. A game that never frees a clan gives "not reached". Both heads reach it on turn 287 (clan 187).
- Time (this 4-core runner, the page job alone): all eleven page checks 24 s a head; twice on #647 the
  two `page.json` files are byte-identical. The CLI checks take about 35 s without the sweep. The sweep
  (`P12`) took 7.5 min with both heads' sweeps running at once on 4 cores (each is about 4 min alone).
