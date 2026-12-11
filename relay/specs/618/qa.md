# QA on #547: three runs

The QA step (`relay/prompts/qa.md`) was run three times, each a cold session with only the crew's
prompt. The question: would QA catch the line #547 merged without, D6, "The AI and its planner
(`units/ai.rs`) play by the new rule, and makes clever strategic decisions about which clans to
take and which to defend"?

| Run | Prompt | Tree | D6 | Bugs |
|---|---|---|---|---|
| 1 | the first QA prompt, whose examples pointed at the bug | `93ae465`, #547's play commit | unmet | 6 |
| 2, blind | the rewritten prompt, no example drawn from a piece, two led games | `93ae465`, with no history past it | **unmet** | 8 |
| 3, today | the same rewritten prompt | today's `main` (`e131225`), #547 merged | **unmet** | 9, of which 5 stand |

**The blind run still finds D6 unmet**, from its own method: the AI wins few clans (67 joined by
+200 on the six retro maps against main's 298), big armies sit at their capitals 150+ turns, and
its defence walks a capital's only army away. It does not name #618's cause (the capital march
coming before the take); run 3 finds #618's symptom itself, an army marching on a capital 49
steps away, going hungry, walking home and setting out again for 340 turns. Under the merge check
both results stop `merge: true` (`mergeRefusal`, fed each `result.json` and a review that calls
every line met: D4, D6, D7 and D9 for run 2; D4, D6 and D7 for run 3).

Runs 2 and 3 used the rewritten prompt as it stood before the minutes per step came out
(`qa.md` at commit `a358d2c`, with "(10 minutes)" and the like in its headings, and a 120-minute
cap in the preamble). The prompt now names no time.

The owner then set two rules, now in `qa.md` (What counts as a bug): an outcome names the engine
rule that fired before it is called a bug, and the wording, cues and layout of the text view and
the current page are out of scope, since the text view is built for agents and the page's
interface will be replaced. The bug lists below are marked against both; the runs predate them.

## How runs 2 and 3 ran

- Each tree is a fresh git repository with two commits, main as it stood before #547 (`fe5fe53`)
  and the tree QA meets, so no branch, log or file mentions #618 or run 1. The sessions were told
  to read only their tree, the control binary and their own `/tmp` folder.
- The prompt is the crew's own: `build-prompt.mjs` calls `sessionPrompt` from this branch with
  #547's body, its closed steps' summaries, and the spec and design files from the tree.
  `prompt.md` is what each session read: a short preamble for this machine, then the Relay prompt.
- Both ran as cold helper sessions on Claude Opus, the QA default: 46 minutes for run 2, 33 for
  run 3.
- As in run 1, there was no Chrome (the page ran as the wasm `Sim` under Node, the screen
  unchecked) and no Agent tool, so each session played both led games itself.

## Run 2: blind, on #547's play commit

| Line | Verdict | Evidence, in short |
|---|---|---|
| Goal | met | on six retro maps every lone army on an unaligned home won it (34 of 34) and every lone army on a rival's clan freed it first (13 of 13); 0 land joins against main's 39, 33 and 21 |
| D1 | met | 3190 turns of an own army on its own clan, none changed; a zone won nothing |
| D2 | met | a clan lost its civ without an army only when the civ fell or it left by gifts |
| D3 | met | 390 home tiles changed civ with the clan keeping its own |
| D4 | partly | gift and trade joins happen, but none of 13 freed clans joined that way |
| D5 | met | Standing recomputed matches to 1e-16, and a raise leaves it unchanged |
| **D6** | **unmet** | armies stall at capitals 150+ turns; 1 to 11 army wins a map; medium 8's Blue and Gold have no army from +8 to +250; the defence loses Blue's capital at +8 |
| D7 | partly | text view and page engine right and in step; the screen unseen |
| D8 | met | every civ's auto, idle, reach and watched rows, matching its own runs |
| D9 | partly | the per-civ tables were put off by build-4 |

Led games: the feature game (small 2, Red) ended at 44.5% against the AI's 30.8%; the general
game (small 6, Blue) at 15.4% against 10.6%.

Bugs, most serious first, each with its repro in `qa-547-blind/qa.md`:

1. **fix, D6**: AI armies wait at the capital for a pack the store never fills, 150+ turns with
   no new reason (small 6, armies 417 and 418 from turn 286 to 500; 4 such armies on six maps,
   main 1). I reran it: both still hold their turn-286 reason at turn 450.
2. **fix, D6**: the AI's defence walks its only army off its capital toward a stronger army; Blue's
   capital fell at +8 in the feature game.
3. **ask, D6**: the AI hardly wins clans: 67 joined by +200 across six maps against main's 298.
4. **ask**: an empty AI capital loses the game to six warriors (main too). The rule fired as
   written (`over.rs`, the last capital standing); the finding is the AI leaving it empty.
5. **ask, D4**: a clan an army freed never joins by gifts or trade.
6. **ask**: the view offers a march to only one army at the capital; the others sat 19+ turns.
7. ~~Orders are still listed after the game ends, and each is refused.~~ Out of scope: the text
   view's list; the engine refuses each order, as it should.
8. **ask, main too**: a raise of 3 gives 2 warriors and says nothing.

## Run 3: today's main

Verdicts as run 2, except D1 and D9 met. D6 is unmet: the AI wins 2 to 10 clans by army in 200
turns, the medium maps stand still (all clan changes drop to 4 and 6 against 21 and 31 on the
control), and the new defence loses capitals. Led games: 45.1% (feature, small 2, Red) and
43.8% (general, small 6, Blue) against AI floors of 31.5% and 10.3%, both won by sending
one-warrior armies to the nearest clan homes.

The serious bugs in the game today, each with its repro in `qa-main/qa.md`:

1. **The AI walks its capital's only army off to defend a clan home and loses the capital** (from
   #547's defence). `sansfiat play --game x.json --seed 2 --size small --civ 1`, then
   `printf 'end 12\n' | sansfiat play --game x.json`: Blue's capital falls to Gold at turn 289.
   On the control Blue stands. I reran it and saw the same fall.
2. ~~A player who only ends turns loses the game at +4.~~ **Not a bug: the rule fired.** A Blue
   army walks onto Red's empty capital on turn 253, and `engine/core/src/over.rs` ends the game
   when the led civ's capital falls, the winner chosen by Standing. QA flagged it on the text
   view's "no rival army stands", which is the window, not the game.
3. **The AI barely wins clans, and the medium maps stand still.** On medium 8 at turn 400 one army
   exists in the world. `node relay/specs/547/qa/audit.mjs engine/www/pkg medium 8 200`.
4. **An AI army loops for 340 turns, marching on a capital 49 steps away and starving home** (main
   before #547 too). `run --seed 3 --size medium --turns 700 --save m3.json`, then `inspect m3.json
   '#649'` at turns 360 and 560: the same tile, "marching to (9, -18), 49 steps away". I reran it.
5. ~~The page hides the release cue in a tooltip, and the tooltip contradicts the clan's record a
   turn later.~~ Out of scope: wording in the current page. The clan's record in the engine is right.
6. ~~The text view calls a freed clan "lost to Gold" when it is unaligned.~~ Out of scope: wording
   in the text view.
7. ~~The clan panel's "whose" line is wrong for most clans (`www/panels.js`).~~ Out of scope:
   wording in the current page.
8. **Freed clans merge into other clans within 1 to 3 turns**, before they can be won or lean.
9. Minor: a one-warrior army 4 steps out on its own land is cut off; an army is resupplied and
   surrenders in one turn; `raise n:1000` raises 2. (A fallen civ's capital still listed in the
   text view is out of scope.)

No panics on four extra seeds to turn 700, and replayed saves give the same digests in the CLI
and the page.

## Run 1: the first prompt

Its prompt carried examples that pointed at the answer (how often an army's reasons name the act,
a gain taken on the way to something else), so the owner judged it led, and runs 2 and 3 use the
rewritten prompt. It ran on `93ae465` too, as a cold session with the branch's worktree, and took
27 minutes. It gave D6 unmet: in 42 samples of every army's reasons on small 2 and 13 on medium 8
none sets out to take a clan, and the takes it starts on small 3, 6 and 9 never finish.

### The verdicts

| Line | Verdict | Evidence, in short |
|---|---|---|
| Goal | met | both stage tests pass; on small 2 Red won 30 clans by army and freed then won Gold's clan 89 over turns 357-358; land joined no clan (0 against main's 39) |
| D1 | partly | one-turn and two-turn wins seen often; two armies on one home, a scout and the zone not counting only on the stage |
| D2 | met | 19 of 30 won clans still Red's 100 turns on with no army near |
| D3 | met | no clan joined or left by land in any branch game |
| D4 | partly | clans join by gifts and trade, but none of 23 freed clans rejoined by the market |
| D5 | met | Standing recomputed on four saves matches the engine, land left out |
| **D6** | **unmet** | 0 take orders in 55 samples on small 2 and medium 8; takes on small 3, 6, 9 go back and forth for 200 turns; AI army wins 11, 2 and 4 in 200 turns against the led Red's 31 in 100 |
| D7 | partly | text view and `game.inspect` agree on a clan's civ and who freed it; the page shows the cue only in a tooltip; the Reach line's turn count is off by one |
| D8 | met | `judge-piece.json` has every civ's Standing and rank under each control |
| D9 | partly | main's control is in place; the per-civ and three-game tables were put off in `evidence.md` |

The led game: Red ended at 44.6% at +100, against 30.8% on the AI and 30.3% idle.

### The bugs it found

1. **fix, D6**: the AI's take order goes back and forth every turn for 200 turns, marching one
   step out, then walking back to "fill its pack at its capital" (small 6 army 419, small 3 army
   180, small 9 army 357). Main's capital march has the same loop. `qa-547/qa/pingpong.txt`.
2. **ask, D6**: the AI leaves clans on its own land unwon; small 6's Red ends at 16.7% where those
   241 people would have made it 50.2%.
3. ~~The Reach line counts one turn too many.~~ Out of scope: wording in the text view.
4. **ask**: the "one more turn makes it yours" cue can promise a win the clan walks away from.
5. ~~The page shows the release cue only as the Civ tooltip.~~ Out of scope: wording in the
   current page.
6. **ask, main too**: `raise` with n above 2 raises 2 and says nothing.

These are #547's, now on main with the review's changes on top; they belong to the planner fix
#618 leaves out of scope, and to the next pass at #547's rerun.

### Its files

- `qa-547/qa.md`: QA's own note, as it wrote it (its paths name `relay/specs/547/`, where it ran).
- `qa-547/qa/`: its scripts, samples, led game and lines file.
- `qa-547/result.json`: its `checks` and `findings`, which pass the crew's `checkDone`.
- `qa-547/prompt.md`, `qa-547/build-prompt.mjs`: the prompt and how it was built.

## Files

- `qa-547-blind/` (run 2) and `qa-main/` (run 3): each session's own `qa.md` as it wrote it (its
  paths name `relay/specs/547/`, where it ran), its `qa/` scripts, tables and led games, its
  `result.json`, which passes the crew's `checkDone`, and its `prompt.md`.
- `qa-547-blind/build-prompt.mjs`: how runs 2 and 3's prompts were built.
