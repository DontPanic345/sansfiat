# Build 4 · choosing whom to win and whom to defend

Code: `units/ai/clans.rs` (new; also holds `raid`, moved from `ai.rs`), the call in `direct` between "hold the land"
(step 2) and "take a capital" (step 3), a redirect in `stand`, `CLAN_PLAN` beside `PLAN` in `data/units.rs`,
four tests in `core/tests/planner.rs`. The AI and `script::Auto` share `plan`, so both play it; every order is a
`Move`.

## The policy

A home is any tile where a clan with people lives, no civ's capital. Per army, per turn:

1. **Hold.** On a home with a clan not its civ's, not moving, and outweighing (`PLAN.edge`) whoever else stands
   there: stay (the second end of a release; several households there are won in the same stay).
2. **Win** (the home has people not its civ's): worth = their people over `walk turns + ends` (1 end for
   unaligned, 2 if any is a rival's: freed, then won). Declined when: another army of the civ is there or marching
   there; a rival army there that it does not outweigh by `PLAN.edge`; a rival army that does not yield to it can
   reach the home within the walk plus one turn; the capital is threatened (a rival marches on or stands on it)
   and no other army of the civ stands on it; the home is past `PLAN.march` turns' walk; or it is past the line's
   reach (`ring` share over `PLAN.reach`) and out, stay and back (`2·walk+ends`) outlast the pack
   (`carry.pack`, 5 turns).
3. **Defend** (the home holds the civ's own people and no one else's, a rival army stands on it or marches to it):
   worth = the civ's people there over `walk+1`. Only if it arrives no later than the rival, or the rival is
   already there and it outweighs it.
4. Best worth per turn wins; the home it is already marching to or standing on counts `CLAN_PLAN.stick` more;
   under `CLAN_PLAN.worth` people a turn it does nothing. Else the old rules (capital, raid, post).
5. `stand`: an idle army whose march ends on land nobody holds (a clan's home that moved or was won by another)
   goes to its post instead of finishing it.

Parameters (beside `PLAN`): `worth 0.5`, `stick 1.5`. Chosen by short play: with `stick` 1 and no supply rule,
small 2's Gold army and Blue's army alternated targets (Gold: `(0,2)`, `(3,1)`, `(2,2)` on turns 297-364 each a
6-turn walk it never finished, ending hungry; Blue turned between a defence and a win every 3 turns, T351-382).
The three things that stopped it: the pack rule (no number), setting out only when `dest` is none (the "fills
its pack" rule in `direct` fired mid-march and sent the army home from tile 155 each time) and `stick`.

## Before and after on the same seed (T400, three civs on the AI)

Control = the easel planner (HEAD of build-3, `git worktree`), same binary otherwise.

| map | | army wins (Red / Blue / Gold) | clans at T400 | people at T400 |
|---|---|---|---|---|
| small 2 | control | 10 / 1 / 5 (+frees 6) | 23 / 0 / 12 | 222 / 0 / 75 |
| small 2 | new | 30 / 25 / 15 (+frees 4) | 47 / 51 / 18 | 417 / 358 / 84 |
| small 6 | control | 1 / 0 / 0 | 21 / 0 / 11 | 110 / 0 / 59 |
| small 6 | new | 11 / 6 / 0 | 43 / 17 / 32 | 209 / 86 / 161 |

(Army wins = ClanJoined by an army after the pick; people from `sansfiat run` civ lines.) In the control Blue is
gone by T400 on both maps; with the new planner it is alive on both. Army wins are not the measure on their own:
people are, and the people (all three civs) are 2.7x (small 2) and 2.7x (small 6) the control's.

## Cases (small 2, `sansfiat run --seed 2 --size small --save`, `inspect '#467' --turn T`)

- **Choice between feasible homes.** Gold's army #467 (4 people) T281-306: `(-10,4)` 7.8 people in 3, then
  `(-8,4)` 4.8 in 2, `(-6,6)` 7.3, `(-10,11)` 8.3 in 3, `(-10,12)` 6.3 in 2 (reason notes). Each pick is the best
  people per turn; the two far Blue homes (`(0,2)` 16.5 in 6, `(3,1)` 35.9 in 6) beat them on worth but are declined
  once the pack rule applies (out, stay and back is 14 turns of food).
- **Extra end to finish a release.** #467 stands on `(-10,11)` (tile 134): clan 484 (Blue's) is freed at the end
  of T292 and the army "holds (-10,11): 1 clan(s) there are still to be won" the next turn; 484 joins Gold the end
  after (T293). Likewise 588 (Red's) freed T323, held T325, joins T324. It leaves for a new pick only afterwards.
- **Redirect.** T317 #467 marches on Blue's capital; at T318 Blue's outweigh test fails and it takes `(-6,3)`
  4.9 people in 3 instead. A target that no longer exists (a clan's home moved or won by another) ends at its post.
- **Defence.** Blue's army #466 at T316 "marches to (0,2) to stand on its clans before a rival army": Gold's #467
  had `(0,2)` as its dest on T308 and T315, and Blue was 3 tiles from it. Gold's dest changes to `(2,2)` at
  T316; clan 410's people are not freed. In the control Blue loses to the same Gold army: 3 clans freed.
- **Declined / missed.** (a) A clan freed at T321 by an earlier build's Gold #467 was never won: the army was
  turned home by hunger two turns out; with the pack rule the target is declined at the start, not abandoned.
  (b) Home `(2,2)` is declined by Blue's #466 while Gold's stronger stack stands there. (c) A defence is not
  made when the rival would arrive first (`an_army_defends_a_clan_...` test); the home is lost and the army
  does not go. Yielding a defence cost: Blue's `(2,2)` T333 (defend) was chosen over `(7,6)` 7.9 people in 4 turns;
  the clan at `(2,2)` held.

## Page and text

`play-front.mjs` (run from `engine/`, after `./build-web.sh`): small 2 Red raises one warrior, selects the army,
Move to… the nearest clan home not Red's (clan #49 at tile 97, unaligned, 3 steps), ends until it stands there
(3 ends), the clan is Red's, the panel at the home reads "yours (Red)", Standing 0.129 → 0.154; then watches the
same seed for 40 ends: 44 army reasons (`marches to … to win N people in M turns`, `holds …`), 26 feed lines of
clans won or freed. Passes. Led Red with a rival's clan near enough was not on that map within 6 steps; the freed
path (frees, "freed by X's army", the second end) is covered by the build-2 `play-clans.mjs` and the stage tests.
The text view door was not rerun by this step.

## Limits

- The small 6 "led fork" is the control binary on the same seed, not a player's legal approach: Reach never
  leaves its capital, so there are no home contests for it; the AI vs AI forks above carry the defence cases.
- Several households at one tile count as one walk (the loop groups by home); a mixed home (unaligned + rival's)
  costs two ends.
- No threshold or win-rate was tuned for; `worth 0.5` is not binding on these maps (the smallest chosen home was
  4.2 people in 2 turns).

## Side effects

- `SAVE_VERSION` 35 → 36 (the AI plays differently: digests in `cli/tests/save.rs`, `core/tests/save.rs`,
  `www/check.mjs` moved). The four forkable saves in this folder were rewritten at version 36.
- `script::Lead` at turn 45 now sends its zone order with no tiles when a rival's ground cuts its camp off from
  a store (no line), where it gave none; `the_script_logs_the_orders_it_gives` needs one Zone in the log.
- `engine/AGENTS.md` names `ai/clans.rs` (8159 of 8192 bytes).
