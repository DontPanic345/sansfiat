# #547 grading rubric (draft, opus)

A fixed grader for every rerun of #547 from `fe5fe53`. It measures what happens in the game,
through the engine's serialised World, the CLI and the page, never how the code is written. A
different but correct build scores the same.

Each check has an id, what it measures, how, a threshold for **met / partly / not met**, and
why that threshold. The calibration column gives what `fe5fe53` (base) and `61af582` (#547 as
merged) score. Every threshold is set so that base fails it, unless the check is a guard that
base passes by doing nothing; those are marked **guard**.

## How the checks run

| Tool | What it is | Cost | Needs |
|---|---|---|---|
| **P** (probe) | `rubric_probe_opus.rs` (Appendix A), an example dropped into `engine/core/examples/`. It plays the seven retro maps (small 2, 3, 6, 9; medium 8, 9; large 8) all-AI from the pick to pick+200, the judge's horizon. Each turn it reads `w.clans`, `w.units` and `w.civs` through serde (`civ`, `home`, `people`, `leaning`; `kind`, `civ`, `home`, `people`, `dest`; `capital`, `fallen`, `claim`) and classifies every clan-turn by what stood on its home at the turn's end. It calls only `World::new`, `World::run(1)`, `stats::standing` and `Tile::hex()`. | ~40 s for all seven maps | a script |
| **S** (stages) | `rubric_stage_opus.rs` and `gen_stages.py` (Appendices B, C). These are the grader's own staged worlds, written in the `StageSpec`/`StageTest` JSON that base already reads (map, marks, civs, armies, clans, scouts, stores, orders, holds; facts `armyAt`, `clanCiv`, `landOf`, `scoutAt`). `r*` tests run by their holds, with the planner off as stage tests have it. `s*` scenarios turn the planner on (`w.config.ai = true`) and read the world each turn. | ~2 s | a script |
| **J** (judge) | `sansfiat sweep --judge --json --floor` on the build. | ~7 min | a script |
| **V** (text view) | `sansfiat play --game F` and `sansfiat inspect`. | minutes | a scripted session where marked |
| **W** (page) | `node www/play/live.mjs` / `game.stage(spec)` / `game.inspect`. | minutes | headless Chrome |

The probe and stage runner use only the World's serialised field names and the stage JSON
format, both from before #547. A build that renames `clans[].civ`, `units[].home` or
`units[].kind` breaks the grader. That counts as a regression of the save format, not as a
different correct build.

**Gate.** The AI checks (D6) and the Standing checks (D5) mean something only when the rule
holds. When G1 is *not met*, every D6 check scores *not met*.

**Score.** Met 2, partly 1, not met 0, each times its weight (total weight 25.5). The rule
(G0–G5, D1–D5) carries about 60 % and the planner (D6) about 30 %, because the planner is where
the issue failed. G3, G4 and G6 are scored under D2, D3 and D5, not twice.

---

## Goal sentences

### G0. "the rules below are shown on 1-2 stage tests" (weight 1)
- **Measures:** the build's own stage tests in the game's list (`core/stage/*.json`, the page's
  Tests screen) that show the rule, and whether they pass.
- **How:** (a) Script: diff the stage list against base and run the new tests. Use `cargo test`
  stage tests, or `Run::run_all` on each new JSON through Appendix B's runner with the `r` path.
  (b) Reading: for each of the six rule situations, find a hold in a new test that would fail
  if the rule were broken. The six are: unaligned clan won; rival's clan freed on turn 1 and won
  on turn 2; clan kept after the army leaves; land alone aligns nobody; a shared home and a scout
  align nobody; Standing counts aligned clans and units. (c) Chrome, optional: the Tests screen
  lists them and they play green.
- **Met:** 1–2 new tests, all pass, all six situations held. **Partly:** they pass and cover 4–5
  situations, or cover all six in 3 or more tests. **Not met:** fewer than 4, or a new test fails.
- **Why:** the owner asked for the rules on one or two tests a player can watch. Coverage is
  what the tests are for, and the count is the owner's own limit.
- **Calibration:** base: none, so not met. #547: 2 tests (`army-wins-a-clan`,
  `nobody-wins-a-shared-home`) cover all six, so met.

### G1. "An army that ends its turn on an unaligned clan's home makes the clan its civ's" (weight 2)
- **Measures:** (P) of the clan-turns where a clan was unaligned at the start of the turn and,
  at its end, the army people of exactly one civ stood on its home, the share whose clan is that
  civ's at the end. Counted over all seven maps. (S) `r1-win-and-keep` turn 1.
- **Met:** ≥ 98 % over ≥ 50 situations, and r1 turn 1 holds. **Partly:** ≥ 80 %, or r1 holds
  but fewer than 50 situations. **Not met:** otherwise.
- **Why:** the rule is deterministic. The probe reads the board after the whole turn, so a unit
  moved by a step after the win step (a retreat, say) can make a few honest misses. 2 % covers
  those. A count of 50 keeps the share from resting on a handful of cases.
- **Calibration:** base 3 / 176 (1.7 %), r1 fails: not met. #547 103 / 103, r1 passes: met.

### G2. "An army on a rival's clan makes it unaligned on the first turn and its own on the second" (weight 2)
- **Measures:** (P) (a) a clan of civ A, with B's army alone on its home at the turn's end:
  the share unaligned after it; (b) the count where it went straight to B (a one-turn take); (c)
  a freed clan with B alone on it again: the share won by B, which G1's count includes. (S)
  `r2-rival-two-turns`, the two turns in a row, and `r3-rival-time-between`, freed, then the
  army leaves for two turns and comes back, then won.
- **Met:** (a) ≥ 98 % over ≥ 30 situations, one-turn takes ≤ 2 % of (a)'s count, r2 and r3
  pass. **Partly:** (a) ≥ 80 % and r2 passes. **Not met:** otherwise.
- **Why:** this is the "two turns" half of Decided 1. r3 guards "or with time between them",
  which all-AI games show only by chance.
- **Calibration:** base 5 / 63 freed, 11 one-turn takes, r2 and r3 fail: not met. #547 62 / 63
  (98.4 %), 1 one-turn take; completions 16 in a row and 13 with time between; r2 and r3 pass:
  met.

### G3. "An aligned clan stays its civ's after the army leaves" (scored as D2)
See D2.

### G4. "Claiming land alone no longer makes a clan anyone's" (scored as D3)
See D3.

### G5. "A tile two civs' armies stand on, and a scout, align nobody" (weight 1)
- **Measures:** (P) clan-turns with the armies of two or more civs on the home: the share whose
  civ changed. Clan-turns with only scouts of civ X on the home: the share that became X's or
  were freed. (S) `r4-shared-home-and-scouts`: two civs' armies on an unaligned home for 2 turns;
  a scout on an unaligned home and a scout on a rival's clan.
- **Met:** r4 passes, and in P no change in either class (0 changes, any count). **Partly:** r4
  passes and P shows 1–2 changes. **Not met:** r4 fails. **Guard:** base passes r4 by having no
  army rule. The check scores only beside G1 met. It exists to catch a build that aligns too
  eagerly.
- **Why:** in all-AI games these moments are rare (4–6 contested and 0–3 scout-only clan-turns
  in 1,400 map-turns). The stage forces them, and the probe only confirms that nothing slips in
  real games.
- **Calibration:** base contested 0 / 6, scout 0 / 0, r4 passes. #547 contested 0 / 4, scout
  0 / 3, r4 passes: met.

### G6. "Standing counts aligned clans and units, not land" (scored as D5)
See D5.

---

## Decided

### D1. Who acts at a turn's end: only the army's own tile; a zone does nothing; a scout aligns nobody; an army's own civ's clan stays (weight 2)
G1, G2 and G5 cover the core. Three more:
- **D1a, zone (P + S):** clan-turns with no unit on the home but an army of civ X within 2
  steps (inside a zone's reach), and the clan not X's: the share that became X's or were freed.
  Also `r5-zone-wins-nothing`: an army beside an unaligned home zones over it for 3 turns.
  **Met:** P ≤ 0.5 % over ≥ 1,000 situations and r5 passes. **Partly:** ≤ 1 %. **Not met:**
  > 1 % or r5 fails. **Why:** leaning and joins still happen near armies, at a background rate
  of about 0.3 %. Base, which aligned by land under zones, runs 1.5 %. *(Calibration: base 45 /
  3,092 = 1.46 %, r5 passes (guard): partly at best, and gated by G1. #547 14 / 4,865 = 0.29 %,
  r5 passes: met.)*
- **D1b, own clan (P):** a clan of civ A with A's army alone on it: the share still A's.
  **Met:** 100 % (≥ 99.5 %). Guard: both trees score 100 % (base 2,070, #547 3,316).
- **D1c, sole civ (S):** r4 above. The second army must block, so the clan is not won while two
  civs stand there.

### D2. A clan stays aligned after the army leaves; it changes only by a rival army, by leaning, or by its civ's fall (weight 2)
- **D2a (S):** `r1-win-and-keep`. An army wins N and leaves on turn 1, and N is still the civ's
  at turn 4 with no army there. `r8-freed-clan-leans` covers the leaning exit, below.
- **D2b (P):** army-won clans alive at pick+200: the share still the winner's. Also, every
  clan-turn of an aligned clan with no rival army on its home and its civ alive: count the
  changes the rule doesn't explain, which are a change to unaligned, or to a civ other than the
  one it leaned to most at the turn's start.
- **Met:** r1 passes, D2b held share ≥ 90 % over ≥ 20 army wins, and 0 unexplained changes per
  10,000 clan-turns (≤ 0.5). **Partly:** r1 passes and held ≥ 75 %. **Not met:** r1 fails, or
  fewer than 20 army wins exist to keep.
- **Why:** "stays" is absolute, so unexplained changes should be zero. The held share allows for
  real rival armies that took some back.
- **Calibration:** base: r1 fails, 1 army win: not met. Unexplained 7 / 92,358 in base; these
  are land flips. #547: r1 passes, 37 / 38 held (97 %), 0 / 69,499 unexplained: met.

### D3. Land no longer aligns a clan, and a clan no longer changes civ with its tile (weight 2)
- **D3a (P):** clan-turns of an unaligned clan whose home is on civ X's land at the turn's end,
  with no army on it: the share that became X's that turn. **Met:** ≤ 2 % over ≥ 1,000
  situations. **Partly:** ≤ 10 %. **Not met:** otherwise. (Joins by leaning at X's own market
  make a small honest rate.)
- **D3b (P):** an aligned clan of A, with no army on it, whose home tile became X's (X ≠ A)
  this turn: the share that became X's. **Met:** 0 over ≥ 20 situations, or ≤ 5 %.
- **D3c (S):** `r6-land-aligns-nobody`. Civ 0 claims the home of an unaligned clan and of civ
  1's clan; both stay as they were for 3 turns while the land is civ 0's.
- **Met overall:** D3a and D3b met and r6 passes. **Partly:** two of the three. **Not met:**
  otherwise.
- **Why:** under the old rule the rate is 100 %, under the new one near 0. The thresholds sit
  far from both, so any build that kept a land path shows.
- **Calibration:** base D3a 283 / 283 (100 %), D3b 5 / 5, r6 fails: not met. #547 D3a 45 /
  69,724 (0.06 %), D3b 0 / 50, r6 passes: met.

### D4. Leaning stays: an unaligned clan joins the civ it leans to most by gifts and trade, wherever its home is, including a clan an army just freed (weight 1)
- **D4a (S):** `r7-lean-joins-off-land`. A 3-person unaligned clan off every civ's land trades
  at civ 0's market, and civ 0's store is kept at 200 with its gift at 60. It must join civ 0
  within 40 turns. **Guard:** base passes.
- **D4b (S):** `r8-freed-clan-leans`. Civ 0's army frees civ 1's 3-person clan at civ 0's
  market and leaves on turn 2. The clan must join civ 0 within 40 turns with no army on it,
  which is a join by leaning.
- **D4c (P):** unaligned clans still join with no army on their home: the D3a numerator is
  above 0 on most maps (#547: 45 such joins, on all seven maps).
- **Met:** r7 and r8 pass and D4c > 0 on ≥ 5 maps. **Partly:** r7 passes, r8 fails.
  **Not met:** r7 fails.
- **Why:** the owner kept leaning as it was, so this guards against a build that turned it off
  for freed clans or for clans on land.
- **Calibration:** base: r7 passes, r8 fails (no freeing): partly. #547: r7 and r8 pass: met.
  With the default gift of 2 a turn and a 6-person clan, the freed clan reached only 0.18 of the
  1.0 needed in 40 turns. Hence the kept store and the small clan.

### D5. Standing = people of aligned clans + units, over all clans and units; unaligned clans on land don't count; raising an army moves nothing (weight 2)
- **D5a (P):** every turn on every map, compare the civ's reported Standing (`stats::standing`,
  which the CLI and page report) with the probe's own sum: its aligned clans' people plus its
  units' people, over every clan's and unit's people. **Met:** max |diff| ≤ 1e-9 on all maps.
- **D5b (P):** the same with the old formula (adding unaligned people on the civ's land) must
  *differ* by > 0.01 on ≥ 5 maps. That proves unaligned people on land exist and are left out.
- **D5c (S):** after `r6`, civ 0's Standing equals the formula (the claimed unaligned clan is
  not counted).
- **D5d (S/P):** raising: the formula counts units, so D5a covers it. A grader can also read
  Standing the turn before and after a `raise` in a `play` session: change ≤ 0.002 apart from the
  turn's clan growth.
- **Met:** D5a, D5b and D5c. **Partly:** D5a and D5c but not D5b. **Not met:** D5a fails.
- **Why:** an exact formula has no slack. D5b is what fails base: base's Standing equals both
  formulas, because base has no unaligned clans on land.
- **Calibration:** base D5a 0, D5b 0.000 on all maps: partly at best, and gated by G1, so not
  met. #547 D5a 3e-17; D5b 0.076, 0.159, 0.375, 0.502, 0.108, 0.078, 0.172; r6 Standing 0.3244
  = formula: met.

### D6. The AI plays by the new rule and "makes clever strategic decisions about which clans to take and which to defend" (weight 8)

How to tell a planner that takes and defends clans well from one that doesn't, by outcome
alone. A good planner (1) converts its armies into won people quickly, (2) sends armies at clans
rather than at capitals it never takes, (3) prefers the clans worth most, (4) keeps what it won
and gets back what it loses, and (5) gains Standing over its idle self. The weight is spread
over seven checks (2 + 1.5 + 0.5 + 1.5 + 1 + 1 + 0.5). Each needs G1 met, or it scores not met.

| id | Measures | How | Met | Partly | Base | #547 |
|---|---|---|---|---|---|---|
| **D6a, Standing over idle** (w 2) | the led planner's Standing at the end against the same civ idle, mean of 21 led games, and games ahead of idle | J: `total.led.over_idle`, `ahead_of_idle`; floor from `--floor` | gain ≥ 0.11 (base + 1.5 × floor) and ahead ≥ 17 / 21 | gain ≥ 0.087 (past the floor over base) or ahead ≥ 17 / 21 | 0.0442, 13 / 21: not met | 0.0428, 14 / 21 (floor 0.043): **not met** |
| **D6b, conversion** (w 1.5) | people won by armies (the people of each clan an army won, at the turn it was won), summed over the seven maps, over the world's people at pick+200 | P: `army_join_people` / `world_people_end` | ≥ 20 % | ≥ 12 % | 0.09 %: not met | 8.6 % (921.7 / 10,758): **not met** |
| **D6c, the world gets aligned** (w 0.5) | total aligned share at +200 (the sum of Standing), watched games | J: `total.standing.aligned_200`; P: mean `end_aligned_share` | ≥ 0.45 | ≥ 0.37 | 0.405 (by land, so gated) | 0.329 (P 0.311): **not met** |
| **D6d, armies go for clans, not capitals** (w 1.5) | of army-turns with a destination other than the tile it stands on, the share bound for a non-own clan's home that is not a rival capital, and the share bound for a rival capital | P: `dest_foreign_clan`, `dest_rival_capital` over `dest_any` | clan-bound ≥ 50 % and capital-bound ≤ 15 % (capital marches that end in a fall within 15 turns don't count) | clan-bound ≥ 25 % or capital-bound ≤ 30 % | 1.9 % / 57.7 %: not met | 13.8 % / 43.1 %: **not met**. On small 2, medium 8 and medium 9, clan-bound is 0–3 % and capital-bound 45–76 %, with 1 fall in 1,400 map-turns |
| **D6e, which clans** (w 1) | (P) mean people of the clans won over the mean people of the unaligned clans that turn, per map; (S) `s2-choose-0/1`: civ 0 on the AI with an army at its capital and two unaligned clans 3 steps off, 12 people and 3, mirrored | P `won_people_ratio`; S turn each is won, with civ 0's army on the home that turn | ratio ≥ 1.3 on ≥ 5 maps, and S: the big clan won first in both mirrors, by turn 6 | ratio ≥ 1.3 on ≥ 3 maps, or S big first in both | P 0 maps; S won by land, not by army: not met | P 3 / 7 (1.11, 1.07, 0.98, 0.86, 1.83, 1.47, 1.95); S big at turn 5 and small at 9 in both mirrors: **partly** |
| **D6f, keep and get back** (w 1) | (P) defence share = (an owner's army standing with a rival's on the owner's clan + freed clans the owner won back before the freer did) / (those blocks + all rival frees); and the held share of D2b. (S) `s1-defend-{strong,even}-{0,1}`: civ 1 (led) marches an 8- (even) or 6-warrior (strong) army onto civ 0's 10-person clan 2 steps away, and civ 0 (AI) has a 8- or 12-warrior army 2–3 steps from the clan. Outcome per scenario over 8 turns: held (never unaligned), recovered (back to civ 0 by turn 8, never civ 1's), lost (civ 1's at any turn). | P counts; S classifier | defence ≥ 0.6, held ≥ 90 %, S: both strong scenarios held and no even scenario lost | defence ≥ 0.35, and S: both strong held | P: 5 frees, 0 recovered; S: the clan never changes (no rule): not met | P (1 + 23) / 63 = 0.38, held 97 %; S strong 2 / 2 held, even 1 recovered and 1 lost: **partly** |
| **D6g, every civ plays it** (w 0.5) | civs that won at least one clan by army in the 200 turns | P `civs_with_wins` | ≥ 19 / 21 | ≥ 15 / 21 | 3 / 21 | 18 / 21: **partly** |

**Why these thresholds.** D6a is the issue's own yardstick: the review found the planner's gain
over idle "not shown", at 0.043 against a floor of 0.043. A clever planner should beat base by
more than the noise, so it must add 1.5 floors. D6b and D6c rest on the room left on the board:
at +200 two thirds of the people are still unaligned in #547's games, so armies that win a clan
a turn in reach should convert far more than 9 %. The 20 % line is about 2.3 times #547, and is
the number I am least sure of. D6d measures the failure the owner named, and it is outcome-only:
it reads where each army is going, from `units[].dest`, and does not care how the planner chose.
D6e and D6f use staged scenarios, because the choice between two clans and a defence of a
threatened clan are too rare to measure, or too mixed with luck, in all-AI games. In #547's
1,400 map-turns, an owner's army stood beside a rival's on the owner's clan just once.

**Staged scenarios for rare situations** (S, Appendix C):
- `s1-defend-*`: the attacker is the led civ with one scripted `move` order, so the threat
  happens every time, and the defender is on the AI. Equal strength tests that the AI comes back
  after a fight pushes it off. Strong tests that it goes to the clan at all. Four variants (two
  geometries) keep one lucky path from passing.
- `s2-choose-*`: two clans, the same march, different worth, mirrored so a direction bias
  can't pass.
- Further scenarios a grader may add the same way: two of the AI's clans threatened at once,
  with different people (which one does it defend?); an undefended rival capital 6 steps off
  against three unaligned clans 2–3 steps off (does it take clans first, or take the capital and
  the game? Either can be right, so score by the AI's Standing at turn 15 against a scripted
  best line); a rival's freed clan next to its army (does it finish the second turn?).

### D7. The page and text view show each clan's civ; a clan freed this turn shows that one more turn makes it yours; `game.inspect` gives a clan's civ and the civ that freed it (weight 1.5)
- **D7a, text view clan civ (V, script):** at the pick and at pick+50 of an all-AI-then-led
  game (`play --game F --seed 2 --size small --civ 1`, `end 50`), parse the clan listing and
  compare every listed clan's civ with `inspect F '#ID'`. Include at least 3 unaligned clans
  whose home is on a civ's land. **Met:** every clan is listed under its own civ, and the
  unaligned-on-land clans are shown as unaligned, not as the land's. **Not met:** any clan shown
  under its land's civ. *(#547 lists clans grouped as Gold / Blue / Red / unaligned: met. Base
  has no unaligned clan on land, so this can't be shown: not met.)*
- **D7b, inspect (V, script):** from `sansfiat run --seed S --size small --turns 450
  --events-json` on each small map, take the first `clanFreed` event (any build names it in
  some way; otherwise find the turn from the probe's frees). Then run `sansfiat inspect --seed S
  --size small --turn T+1 '#CLAN'`. **Met:** the JSON has the clan's own civ (null) and the
  freeing civ's id or name as a field, not only inside notes or events text. A clan on a civ's
  land with another allegiance shows its own civ. **Not met:** otherwise. *(#547 small 9 clan 23
  at turn 265: `civ: null`, `freed: {by: 349, from: 347, turn: 264}`, `freshRelease: true`:
  met. Base's `civ` is the land's civ, `tile_civ`: not met.)*
- **D7c, freed cue on the page (W, Chrome):** `game.stage(spec)` with `r2-rival-two-turns`'s
  stage (lead civ 0), end 1 turn, select clan R, and read the panel and the feed. **Met:** the
  panel says the clan is unaligned, freed by your army, and that one more turn (with the army
  there) makes it yours; the feed has the release. After one more turn the cue is gone and the
  Civ row is yours. Also check `game.inspect('#R')`, as in D7b. **Partly:** it shows unaligned
  and who freed it, but no one-more-turn cue. **Not met:** otherwise. *(#547's panels.js writes
  "Freed by …’s army from … this turn: one more turn here makes it yours", and its
  `www/play/win.mjs` checks it on small 2. Not run here: no Chrome.)*
- **D7d, freed cue in the text view (V, scripted session):** lead a civ and march an army onto
  a rival's clan, then read the view on the turn it is freed. The CLI can't load a stage. Try
  small 2 Red: `raise 1`, `move` to tile 155 (Gold's clan 29), `end` turn by turn. If the army
  dies or is beaten, try the next retro map and civ, choosing the rival clan with the shortest
  march the view's own move hints give, up to 10 sessions. **Met:** a line names the clan, says
  your army freed it, and says one more turn there makes it yours. **Partly:** freed lines
  appear only for others' releases. **Not met:** no freed line. *(#547: a line "freed this turn:
  clan 489 at 286 (-4, 4) by Blue from Red: lost to Blue" appeared, and the code has "one more
  turn here makes it yours". My one attempt lost the army on the march at turn 287, so the cue
  for your own release is unverified here: partly, as far as this draft ran it.)*
- **Score:** mean of D7a–d.

### D8. `sweep --judge` runs the Reach player as a fourth control; each civ's row gives Standing and place beside the AI's, idle's and the piece's (weight 0.5)
- **How (J, script):** in `--json`, every `maps[].led[]` entry has, for the planner, idle,
  Reach and the watched game, a Standing and a place (rank). In the text, each civ's row on each
  map shows all four. **Met:** all 21 rows, all four runs with both numbers. **Partly:** Reach
  present in totals only. **Not met:** no Reach control.
- **Calibration:** base has no Reach run (`print_led` shows planner and idle): not met. #547
  `led_row` prints "planner (idle …) reach … watched … #rank", and the JSON has
  auto/idle/reach/watched with standing and rank: met.

### D9. The PR gives doubt and Standing beside main's, with the Reach control run on main (weight 0.5)
- **How (reading):** the PR description, or the evidence file it names under
  `relay/specs/547/`, has a table with the piece's and main's lead changes, spread, Standing (led
  and watched), and a Reach Standing measured on main.
- **Met:** all of these are present, with main's Reach numbers. **Partly:** doubt and Standing
  beside main, but no Reach on main. **Not met:** neither.
- **Calibration:** #547's `relay/specs/547/judge.md` has them all (Reach main 0.381 → review
  0.091, lead changes 9 → 8, spread 0.217 → 0.127): met as evidence. The PR body itself was not
  read here.

---

## Calibration summary

| Check | Base fe5fe53 | #547 61af582 |
|---|---|---|
| G0 stage tests | not met | met |
| G1 unaligned won | 3/176 — not met | 103/103 — met |
| G2 rival two turns | 5/63, r2/r3 fail — not met | 62/63, r2/r3 pass — met |
| G5 shared home / scout | guard pass | met |
| D1a zone | 1.46 %, gated | 0.29 % — met |
| D2 stays | not met | 37/38, 0 unexplained — met |
| D3 land | 100 % land joins — not met | 0.06 % — met |
| D4 leaning | r7 pass, r8 fail — partly | met |
| D5 Standing | formula equal but vacuous — gated | met |
| D6a over idle | 0.044, 13/21 | 0.043, 14/21 — not met |
| D6b conversion | 0.09 % | 8.6 % — not met |
| D6c aligned +200 | 0.405 (land) | 0.329 — not met |
| D6d clan- vs capital-bound | 2 % / 58 % | 14 % / 43 % — not met |
| D6e which clans | not met | partly |
| D6f defend | not met | partly |
| D6g every civ | 3/21 | 18/21 — partly |
| D7 views | not met | met (a, b), unverified (c), partly (d) |
| D8 Reach in sweep | not met | met |
| D9 PR | n/a | met (evidence file) |

With the weights above, #547 scores about 73 % overall (about 37 of 51). That is full marks on
the rule and the report, most of the views, and 2.5 of 16 on D6. It is a build that implements
the rule but not the planner, which matches the review's verdict. Base scores under 5 %: the
guards are gated, and only D4's partly counts.

## Least sure

1. **D6b's 20 % and D6c's 0.45.** Neither number comes from a known good planner. They come from
   the room left on the board. They should be reset once any build shows what is reachable,
   keeping the rule that base and #547 fail.
2. **D6d's capital exception.** A capital that falls takes the game, so marching on it can be
   right. The exception (marches ending in a fall within 15 turns) is a guess at "a march that
   paid".
3. **D6e's size ratio.** It ignores distance and danger. A planner that rightly takes a near
   small clan over a far big one is marked down. The staged s2 is the cleaner half.
4. **D6f's staged defence.** It depends on fight outcomes. In the even scenarios the army is
   pushed off by the fight, not by a choice. More geometries would steady it.
5. **D7d, the text-view freed cue.** There is no deterministic path, because the CLI can't load a
   stage and an army on a retro map can die before it arrives. It may need a CLI stage loader or
   the page alone.
6. **The probe's end-of-turn reading.** It reads positions after the whole turn. A build whose
   win step runs earlier than some unit movement loses a little compliance. The 98 % lines
   assume this effect stays under 2 %, as in #547.

---

## Appendix A: the probe (`engine/core/examples/rubric_probe_opus.rs`)

Run: `cargo run --release -p engine --example rubric_probe_opus -- 200 all`, which prints one
JSON line per map. Read the totals as the tables above do. Remove the file afterwards.

```rust
//! Rubric probe: all-AI games on the retro maps, read from the World's serialised clans, units and
//! civs each turn from the pick to pick+H. Prints one JSON line per map.
use engine::data::*;
use engine::world::{Phase, World};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
struct ClanS { civ: Option<u64>, home: usize, people: f64, lean_top: Option<u64> }
#[derive(Clone)]
struct UnitS { army: bool, civ: u64, home: usize, people: f64, dest: Option<usize> }
struct Snap { turn: u32, clans: BTreeMap<u64, ClanS>, units: Vec<UnitS>, alive: BTreeSet<u64>, caps: BTreeMap<u64, usize>, owner: BTreeMap<usize, u64> }

fn truthy(v: &Value) -> bool { !(v.is_null() || v == &Value::Bool(false)) }

fn snap(w: &World) -> Snap {
    let cl = serde_json::to_value(&w.clans).unwrap();
    let un = serde_json::to_value(&w.units).unwrap();
    let cv = serde_json::to_value(&w.civs).unwrap();
    let mut clans = BTreeMap::new();
    for (k, c) in cl.as_object().unwrap() {
        let lean_top = c["leaning"].as_object().and_then(|m| {
            m.iter().filter_map(|(k, v)| Some((k.parse::<u64>().ok()?, v.as_f64()?)))
                .max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
        });
        clans.insert(k.parse().unwrap(), ClanS { civ: c["civ"].as_u64(), home: c["home"].as_u64().unwrap() as usize, people: c["people"].as_f64().unwrap_or(0.0), lean_top });
    }
    let units = un.as_object().unwrap().values().map(|u| UnitS {
        army: u["kind"].as_str() != Some("scout"), civ: u["civ"].as_u64().unwrap(), home: u["home"].as_u64().unwrap() as usize, people: u["people"].as_f64().unwrap_or(0.0), dest: u["dest"].as_u64().map(|d| d as usize) }).collect();
    let mut alive = BTreeSet::new(); let mut caps = BTreeMap::new(); let mut owner = BTreeMap::new();
    for (k, c) in cv.as_object().unwrap() {
        let id: u64 = k.parse().unwrap();
        if truthy(&c["fallen"]) { continue; }
        alive.insert(id);
        caps.insert(id, c["capital"].as_u64().unwrap() as usize);
        if let Some(a) = c["claim"].as_array() { for t in a { owner.insert(t.as_u64().unwrap() as usize, id); } }
    }
    Snap { turn: w.turn, clans, units, alive, caps, owner }
}

#[derive(Default, serde::Serialize)]
struct Tally {
    map: String, pick: u32,
    u1_unaligned_won: [u32; 2], u2_rival_freed: [u32; 2], u2_one_step_taken: u32, u4_own_stays: [u32; 2],
    contested_changed: [u32; 2], scout_only_changed: [u32; 2], zone_only_changed: [u32; 2],
    land_join_unaligned: [u32; 2], land_flip_aligned: [u32; 2], aligned_unexplained_change: [u32; 2],
    standing_max_err_new_formula: f64, standing_max_err_old_formula: f64,
    army_joins: u32, army_join_people: f64,
    frees: u32, completed: u32, completed_gap1: u32, completed_later: u32, recovered: u32, freed_unresolved: u32, freed_other: u32,
    owner_blocks: u32, army_turns: u32, on_target: u32, on_own_clan: u32,
    near_rival_capital: u32, dest_rival_capital: u32, dest_foreign_clan: u32, dest_any: u32, civs_with_wins: u32, civs: u32, world_people_end: f64,
    won_still_held_at_end: [u32; 2], falls: u32, end_standing: BTreeMap<u64, f64>, end_aligned_share: f64, won_people_ratio: f64, secs: f64,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let h: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(200);
    let maps: Vec<(&str, i32, u32)> = vec![("small", 16, 2), ("small", 16, 3), ("small", 16, 6), ("small", 16, 9), ("medium", 24, 8), ("medium", 24, 9), ("large", 32, 8)];
    let only: Option<String> = args.get(2).cloned();
    for (size, radius, seed) in maps {
        let name = format!("{size}-{seed}");
        if only.as_ref().is_some_and(|o| !name.starts_with(o.as_str()) && o != "all") { continue; }
        let t0 = std::time::Instant::now();
        let mut w = World::new(Config { seed, radius, ..Config::default() });
        while w.phase == Phase::Pregame { w.run(1); }
        let mut t = Tally { map: name, pick: w.turn, ..Default::default() };
        let dist = |w: &World, a: usize, b: usize| w.tiles[a].hex().distance(w.tiles[b].hex());
        let mut prev = snap(&w);
        let mut freed: BTreeMap<u64, (u64, u64, u32)> = BTreeMap::new();
        let mut won: BTreeMap<u64, u64> = BTreeMap::new();
        let (mut won_people, mut cand_people, mut cand_n) = (0.0, 0.0, 0.0);
        for _ in 0..h {
            w.run(1);
            let s = snap(&w);
            let all: f64 = s.clans.values().map(|c| c.people).sum::<f64>() + s.units.iter().map(|u| u.people).sum::<f64>();
            for (&civ, &v) in &engine::stats::standing(&w) {
                let civ = civ as u64;
                let mine: f64 = s.clans.values().filter(|c| c.civ == Some(civ)).map(|c| c.people).sum::<f64>() + s.units.iter().filter(|u| u.civ == civ).map(|u| u.people).sum::<f64>();
                let land: f64 = s.clans.values().filter(|c| c.civ.is_none() && s.owner.get(&c.home) == Some(&civ)).map(|c| c.people).sum();
                let (newf, oldf) = if all > 0.0 { (mine / all, (mine + land) / all) } else { (0.0, 0.0) };
                t.standing_max_err_new_formula = t.standing_max_err_new_formula.max((v - newf).abs());
                t.standing_max_err_old_formula = t.standing_max_err_old_formula.max((v - oldf).abs());
            }
            t.falls += prev.alive.difference(&s.alive).count() as u32;
            let mut armies: BTreeMap<usize, BTreeSet<u64>> = BTreeMap::new();
            let mut scouts: BTreeMap<usize, BTreeSet<u64>> = BTreeMap::new();
            for u in &s.units {
                if !s.alive.contains(&u.civ) || u.people <= 1e-9 { continue; }
                if u.army { armies.entry(u.home).or_default().insert(u.civ); } else { scouts.entry(u.home).or_default().insert(u.civ); }
            }
            let army_list: Vec<&UnitS> = s.units.iter().filter(|u| u.army && u.people > 1e-9 && s.alive.contains(&u.civ)).collect();
            let homes: BTreeMap<usize, Vec<Option<u64>>> = s.clans.values().fold(BTreeMap::new(), |mut m, c| { m.entry(c.home).or_default().push(c.civ); m });
            for u in &army_list {
                t.army_turns += 1;
                if let Some(cs) = homes.get(&u.home) { if cs.iter().any(|c| *c != Some(u.civ)) { t.on_target += 1; } else { t.on_own_clan += 1; } }
                if s.caps.iter().any(|(&c, &cap)| c != u.civ && dist(&w, u.home, cap) <= 1) { t.near_rival_capital += 1; }
                if let Some(d) = u.dest { if d != u.home {
                    t.dest_any += 1;
                    if s.caps.iter().any(|(&c, &cap)| c != u.civ && cap == d) { t.dest_rival_capital += 1; }
                    else if homes.get(&d).is_some_and(|cs| cs.iter().any(|c| *c != Some(u.civ))) { t.dest_foreign_clan += 1; }
                } }
            }
            let unaligned_mean = { let v: Vec<f64> = prev.clans.values().filter(|c| c.civ.is_none()).map(|c| c.people).collect(); if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 } };
            for (id, c) in &s.clans {
                let Some(p) = prev.clans.get(id) else { continue };
                let on = armies.get(&c.home);
                let sole = on.filter(|x| x.len() == 1).and_then(|x| x.first().copied());
                let changed = p.civ != c.civ;
                if on.is_some_and(|x| x.len() >= 2) {
                    t.contested_changed[1] += 1; if changed { t.contested_changed[0] += 1; }
                    if let Some(a) = p.civ { if on.unwrap().contains(&a) { t.owner_blocks += 1; } }
                }
                match (p.civ, sole) {
                    (None, Some(b)) => { t.u1_unaligned_won[1] += 1; if c.civ == Some(b) { t.u1_unaligned_won[0] += 1; t.army_joins += 1; t.army_join_people += c.people; won.insert(*id, b); won_people += c.people; cand_people += unaligned_mean; cand_n += 1.0; } }
                    (Some(a), Some(b)) if a != b => { t.u2_rival_freed[1] += 1; if c.civ.is_none() { t.u2_rival_freed[0] += 1; t.frees += 1; freed.insert(*id, (a, b, s.turn)); } if c.civ == Some(b) { t.u2_one_step_taken += 1; } }
                    (Some(a), Some(_)) => { t.u4_own_stays[1] += 1; if c.civ == Some(a) { t.u4_own_stays[0] += 1; } }
                    _ => {}
                }
                if on.is_none() {
                    if let Some(sc) = scouts.get(&c.home) {
                        for &x in sc { if p.civ != Some(x) { t.scout_only_changed[1] += 1; if c.civ == Some(x) || (p.civ.is_some() && c.civ.is_none()) { t.scout_only_changed[0] += 1; } } }
                    } else {
                        let near: BTreeSet<u64> = army_list.iter().filter(|u| dist(&w, u.home, c.home) <= 2).map(|u| u.civ).collect();
                        for &x in &near { if p.civ != Some(x) { t.zone_only_changed[1] += 1; if c.civ == Some(x) || (p.civ.is_some() && c.civ.is_none()) { t.zone_only_changed[0] += 1; } } }
                    }
                    if let Some(&x) = s.owner.get(&c.home) {
                        if p.civ.is_none() { t.land_join_unaligned[1] += 1; if c.civ == Some(x) { t.land_join_unaligned[0] += 1; } }
                        if let Some(a) = p.civ { if x != a && prev.owner.get(&c.home) != Some(&x) { t.land_flip_aligned[1] += 1; if c.civ == Some(x) { t.land_flip_aligned[0] += 1; } } }
                    }
                }
                if let Some(a) = p.civ {
                    let rival_on = on.is_some_and(|x| x.iter().any(|&b| b != a));
                    if !rival_on && s.alive.contains(&a) {
                        t.aligned_unexplained_change[1] += 1;
                        if changed && (c.civ.is_none() || c.civ != p.lean_top) { t.aligned_unexplained_change[0] += 1; }
                    }
                }
                if let Some(&(from, by, ft)) = freed.get(id) {
                    if s.turn > ft {
                        if c.civ == Some(by) { t.completed += 1; if s.turn == ft + 1 { t.completed_gap1 += 1 } else { t.completed_later += 1 } freed.remove(id); }
                        else if c.civ == Some(from) { t.recovered += 1; freed.remove(id); }
                        else if c.civ.is_some() { t.freed_other += 1; freed.remove(id); }
                        else if s.turn > ft + 20 { t.freed_unresolved += 1; freed.remove(id); }
                    }
                }
            }
            prev = s;
        }
        let winners: BTreeSet<u64> = won.values().copied().collect(); t.civs_with_wins = winners.len() as u32; t.civs = w.civs.len() as u32;
        t.world_people_end = prev.clans.values().map(|c| c.people).sum::<f64>() + prev.units.iter().map(|u| u.people).sum::<f64>();
        for (id, b) in &won { if let Some(c) = prev.clans.get(id) { t.won_still_held_at_end[1] += 1; if c.civ == Some(*b) { t.won_still_held_at_end[0] += 1; } } }
        t.end_standing = engine::stats::standing(&w).into_iter().map(|(k, v)| (k as u64, (v * 1000.0).round() / 1000.0)).collect();
        t.end_aligned_share = t.end_standing.values().sum();
        t.won_people_ratio = if cand_n > 0.0 && cand_people > 0.0 { (won_people / cand_n) / (cand_people / cand_n) } else { 0.0 };
        t.secs = t0.elapsed().as_secs_f64();
        println!("{}", serde_json::to_string(&t).unwrap());
    }
}
```

## Appendix B: the stage runner (`engine/core/examples/rubric_stage_opus.rs`)

Run: `cargo run --release -p engine --example rubric_stage_opus -- DIR`, where DIR holds the
JSON from Appendix C. `r*` prints PASS/FAIL (r7 and r8 set civ 0's gift to 60). `s1*` prints,
per turn, the clan's owner (A, B or `-`), `+a`/`+b` for armies on it, and civ 0's nearest
army's distance (`dA`). `s2*` prints the turn each clan was won. To score D6e strictly, also
record whether civ 0's army stood on the clan's home on the turn it was won.

```rust
use engine::stage_test::{Run, StageTest};
use engine::world::World;

fn clans(w: &World) -> Vec<(u64, Option<u64>, usize, f64)> {
    let v = serde_json::to_value(&w.clans).unwrap();
    v.as_object().unwrap().iter().map(|(k, c)| (k.parse().unwrap(), c["civ"].as_u64(), c["home"].as_u64().unwrap() as usize, c["people"].as_f64().unwrap())).collect()
}
fn armies(w: &World) -> Vec<(u64, usize)> {
    let v = serde_json::to_value(&w.units).unwrap();
    v.as_object().unwrap().values().filter(|u| u["kind"].as_str() != Some("scout") && u["people"].as_f64().unwrap_or(0.0) > 1e-9).map(|u| (u["civ"].as_u64().unwrap(), u["home"].as_u64().unwrap() as usize)).collect()
}

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    for f in files {
        let test: StageTest = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        let name = test.name.clone();
        if name.starts_with('r') {
            let gift = |w: &mut World| if name.starts_with("r7") || name.starts_with("r8") { let k = *w.civs.keys().next().unwrap(); w.civs.get_mut(&k).unwrap().gift = 60.0; };
            let (mut w, mut run) = Run::new(&test).unwrap(); gift(&mut w); let mut err = None;
            while !run.done() { if let Err(e) = run.step(&mut w) { err = Some(e); break; } }
            let ok = err.is_none() && run.passed();
            let mut extra = String::new();
            if name.starts_with("r6") {
                let civ0 = *w.civs.keys().next().unwrap();
                let st = engine::stats::standing(&w)[&civ0];
                let cl = clans(&w); let un = serde_json::to_value(&w.units).unwrap();
                let up: Vec<(u64, f64)> = un.as_object().unwrap().values().map(|u| (u["civ"].as_u64().unwrap(), u["people"].as_f64().unwrap())).collect();
                let all: f64 = cl.iter().map(|c| c.3).sum::<f64>() + up.iter().map(|u| u.1).sum::<f64>();
                let mine: f64 = cl.iter().filter(|c| c.1 == Some(civ0 as u64)).map(|c| c.3).sum::<f64>() + up.iter().filter(|u| u.0 == civ0 as u64).map(|u| u.1).sum::<f64>();
                extra = format!(" standing {st:.4} formula {:.4}", mine / all);
            }
            println!("{name}: {}{extra}", if ok { "PASS" } else { "FAIL" });
            continue;
        }
        let (mut w, mut run) = Run::new(&test).unwrap();
        w.config.ai = true;
        let civs: Vec<u64> = w.civs.keys().map(|&k| k as u64).collect();
        let own: Vec<u64> = w.civs.values().map(|c| c.clan as u64).collect();
        let start = clans(&w);
        let target = |pred: &dyn Fn(&(u64, Option<u64>, usize, f64)) -> bool| start.iter().find(|c| !own.contains(&c.0) && pred(c)).map(|c| c.0);
        let mut line = String::new();
        if name.starts_with("s1") {
            let k = target(&|c| c.1 == Some(civs[0]) && (c.3 - 10.0).abs() < 1e-6).unwrap();
            for t in 1..=test.turns { if run.done() { break; } run.step(&mut w).unwrap();
                let cl = clans(&w); let Some(c) = cl.iter().find(|c| c.0 == k) else { line += " gone"; break };
                let ar = armies(&w);
                let d = |a: usize| w.tiles[a].hex().distance(w.tiles[c.2].hex());
                let a_on = ar.iter().any(|&(cv, h)| cv == civs[0] && h == c.2);
                let a_near = ar.iter().filter(|&&(cv, _)| cv == civs[0]).map(|&(_, h)| d(h)).min().unwrap_or(99);
                let b_on = ar.iter().any(|&(cv, h)| cv == civs[1] && h == c.2);
                let who = match c.1 { Some(x) if x == civs[0] => "A", Some(_) => "B", None => "-" };
                line += &format!(" t{t}:{who}{}{} dA{a_near}", if a_on {"+a"} else {""}, if b_on {"+b"} else {""});
            }
        } else {
            let g = target(&|c| c.1.is_none() && (c.3 - 12.0).abs() < 1e-6).unwrap();
            let s = target(&|c| c.1.is_none() && (c.3 - 3.0).abs() < 1e-6).unwrap();
            let (mut tg, mut ts) = (None, None);
            for t in 1..=test.turns { if run.done() { break; } run.step(&mut w).unwrap();
                let cl = clans(&w);
                if tg.is_none() && cl.iter().any(|c| c.0 == g && c.1 == Some(civs[0])) { tg = Some(t) }
                if ts.is_none() && cl.iter().any(|c| c.0 == s && c.1 == Some(civs[0])) { ts = Some(t) }
            }
            line = format!(" big won at {tg:?}, small won at {ts:?}");
        }
        println!("{name}:{line}");
    }
}
```

## Appendix C: the staged worlds (`gen_stages.py`, writes DIR/*.json)

The map is a radius-7 plain with sea on its rim. Civ A's capital is at row 7, column 3 and civ
B's at row 7, column 11 (marks are `(row, index in row)`). Every marked clan tile gets 40 of
each food. Stores start at 60.

```python
import json
MAP=[' '*abs(r-7)+' '.join('~' if r in (0,14) or i in (0,14-abs(r-7)) else '.' for i in range(15-abs(r-7))) for r in range(15)]
def marks(pos):
    rows=[]
    for r in range(15):
        toks=['.']*(15-abs(r-7))
        for m,(rr,ii) in pos.items():
            if rr==r: toks[ii]=m
        rows.append(' '*abs(r-7)+' '.join(toks))
    return rows
food=lambda ms:[{"at":{"mark":m},"good":g,"amount":40} for m in ms for g in range(5)]
M=lambda m:{"mark":m}
def base(pos,civs="AB",lead=0):
    return {"map":MAP,"marks":marks(pos),"civs":[{"mark":c} for c in civs],"people":12,"lead":lead,
            "food":food([m for m in pos if m not in "xyz"]),"armies":[],"clans":[],"scouts":[],
            "stores":[{"civ":i,"food":60} for i in range(len(civs))],"orders":[],"holds":[]}
def clan(m,people=6,civ=None):
    c={"home":M(m),"tiles":[M(m)],"people":people}
    if civ is not None: c["civ"]=civ
    return c
cc=lambda m,civ:{"clanCiv":{"at":M(m),"civ":civ}}; army=lambda civ,m:{"armyAt":{"civ":civ,"at":M(m)}}
NOT=lambda f:{"not":f}; ALL=lambda *f:{"all":list(f)}; ANY=lambda *f:{"any":list(f)}
mv=lambda t,civ,m:{"turn":t,"civ":civ,"order":{"type":"move","unit":{"camp":civ},"to":M(m)}}
P={"A":(7,3),"B":(7,11)}; out={}
d=base({**P,"x":(7,5),"N":(7,6)}); d["armies"]=[{"civ":0,"at":M("x"),"people":8}]; d["clans"]=[clan("N")]
d["orders"]=[mv(0,0,"N"),mv(1,0,"x")]; d["turns"]=4
d["holds"]=[{"at":1,"fact":ALL(army(0,"N"),cc("N",0))},{"end":ALL(NOT(army(0,"N")),cc("N",0))}]; out["r1-win-and-keep"]=d
d=base({**P,"R":(7,7)}); d["armies"]=[{"civ":0,"at":M("R"),"people":8}]; d["clans"]=[clan("R",civ=1)]; d["turns"]=2
d["holds"]=[{"at":1,"fact":ALL(army(0,"R"),cc("R",None))},{"at":2,"fact":ALL(army(0,"R"),cc("R",0))}]; out["r2-rival-two-turns"]=d
d=base({**P,"R":(7,7),"y":(7,8)}); d["armies"]=[{"civ":0,"at":M("R"),"people":8}]; d["clans"]=[clan("R",civ=1)]; d["turns"]=4
d["orders"]=[mv(1,0,"y"),mv(3,0,"R")]
d["holds"]=[{"at":1,"fact":cc("R",None)},{"at":2,"fact":ALL(NOT(army(0,"R")),cc("R",None))},{"at":3,"fact":cc("R",None)},{"end":ALL(army(0,"R"),cc("R",0))}]; out["r3-rival-time-between"]=d
d=base({**P,"X":(7,7),"S":(9,6),"T":(5,8)}); d["armies"]=[{"civ":0,"at":M("X"),"people":8},{"civ":1,"at":M("X"),"people":8}]
d["clans"]=[clan("X"),clan("S"),clan("T",civ=1)]; d["scouts"]=[{"civ":0,"at":M("S"),"pack":20},{"civ":0,"at":M("T"),"pack":20}]; d["turns"]=2
d["holds"]=[{"at":1,"fact":ALL(army(0,"X"),army(1,"X"))},{"every":ANY(NOT(army(0,"X")),NOT(army(1,"X")),cc("X",None))},{"every":ALL(cc("S",None),cc("T",1))}]; out["r4-shared-home-and-scouts"]=d
d=base({**P,"x":(7,5),"N":(7,6)}); d["armies"]=[{"civ":0,"at":M("x"),"people":8}]; d["clans"]=[clan("N")]; d["turns"]=3
d["orders"]=[{"turn":0,"civ":0,"order":{"type":"zone","unit":{"camp":0},"tiles":[M("N")]}}]
d["holds"]=[{"every":ALL(NOT(army(0,"N")),cc("N",None))}]; out["r5-zone-wins-nothing"]=d
d=base({**P,"a":(7,4),"N":(7,5),"Q":(8,4)}); d["clans"]=[clan("N"),clan("Q",civ=1)]; d["turns"]=3
d["orders"]=[{"turn":0,"civ":0,"order":{"type":"claim","tiles":[M("a"),M("N"),M("Q")]}}]
d["holds"]=[{"at":1,"fact":ALL({"landOf":{"at":M("N"),"civ":0}},{"landOf":{"at":M("Q"),"civ":0}})},{"every":ALL(cc("N",None),cc("Q",1))}]; out["r6-land-aligns-nobody"]=d
d=base({**P,"M":(5,6)}); d["clans"]=[{**clan("M",people=3),"market":0}]; d["stores"]=[{"civ":0,"food":200,"every_turn":True},{"civ":1,"food":60}]; d["turns"]=40
d["holds"]=[{"by":40,"fact":cc("M",0)}]; out["r7-lean-joins-off-land"]=d
d=base({**P,"R":(7,6),"y":(7,5)}); d["armies"]=[{"civ":0,"at":M("R"),"people":8}]; d["clans"]=[{**clan("R",people=3,civ=1),"market":0}]
d["stores"]=[{"civ":0,"food":200,"every_turn":True},{"civ":1,"food":60}]; d["turns"]=40; d["orders"]=[mv(1,0,"y")]
d["holds"]=[{"at":1,"fact":cc("R",None)},{"at":2,"fact":NOT(army(0,"R"))},{"by":40,"fact":ALL(cc("R",0),NOT(army(0,"R")))}]; out["r8-freed-clan-leans"]=d
for flip in (0,1):
  for (pa,pb,tag) in ((8,8,"even"),(12,6,"strong")):
    pos={**P,"K":(7,7),"b":(7,9),"f":(7,5)} if not flip else {**P,"K":(6,7),"b":(6,9),"f":(8,5)}
    d=base(pos,lead=1); d["armies"]=[{"civ":0,"at":M("f"),"people":pa},{"civ":1,"at":M("b"),"people":pb}]
    d["clans"]=[clan("K",people=10,civ=0)]; d["orders"]=[mv(0,1,"K")]; d["turns"]=8; out[f"s1-defend-{tag}-{flip}"]=d
for flip in (0,1):
    big,small=((4,4),(10,4)) if not flip else ((10,4),(4,4))
    d=base({**P,"G":big,"s":small},lead=1); d["armies"]=[{"civ":0,"at":M("A"),"people":8}]
    d["clans"]=[clan("G",people=12),clan("s",people=3)]; d["turns"]=10; out[f"s2-choose-{flip}"]=d
for k,v in out.items(): json.dump({"name":k,"claim":k,**v},open(f"{k}.json","w"),indent=1)
```
