# #638 build-5 (easel, after the canvas): the readings

The piece is built: clans are won by the army on their home (`core/src/won.rs`), the views say so
(`www/play/won.mjs`), the judge has the Reach control (`sansfiat story reach`, the sweep's fourth
column) and clan motion, and the AI plays for clans (`relay/specs/638/canvas.md`). You take the
long runs and write the evidence the review reads. You change no engine code; a bug you find goes
in your summary and `notes.md`, with its repro.

## What to run, and where it goes

1. **The sweep against the base.** `sansfiat sweep --judge --json` on this branch, and on
   `origin/relay/638-base` (a worktree; build there; about 4 minutes each). `sansfiat judge
   --compare base.json piece.json`. In `relay/specs/638/readings.md`: the led table (21 rows: map,
   civ, Standing and place for Reach, AI-led, idle, unled), the totals for doubt, ends and Standing
   beside the base's, the m5 Reach figures beside (small 2 89.5% vs the AI 33.8%, small 6 51.7% vs
   26.7%, medium 8 51.9% vs 16.3%), health (the pre-game ends on all seven, no panic), and the clan
   motion per map beside `base.md`'s. Keep the two JSONs gzipped in `relay/specs/638/`.
2. **Each line's support** (`relay/specs/638/checks.md`), on the seven retro maps all on the AI,
   200 turns past the pick (`sansfiat run --events-json`), with a script you keep in
   `relay/specs/638/` (`readings.py`, run with `python3 -I`):
   - AC1, AC2: `ClanJoined` by army and `ClanFreed` per civ; for each freed clan, who took it next,
     how, and how many turns later.
   - AC4, D2: joins and leaves after the pick by `by`: no `land`.
   - AC6, D5: Standing at the pick on the seven maps against `base.md` (it holds).
   - D3: every `ClaimTaken` over a clan's home, and that clan's civ the turn after (unchanged).
   - D4: joins by gift and trade per map against the base's.
   - D6: for each `ClanFreed` of an AI civ's clan, whether that civ stood on it or won it back
     within 5 turns, beside whether it had an army within 5 turns' walk; each AI civ's armies'
     latest reason every 20 turns on small 2 and medium 8 (`sansfiat run --why ID`, or `inspect
     --turn`).
3. **The page on small 2.** Write `relay/specs/638/page-small2.mjs`, which drives
   `www/play/live.mjs` (`start "?size=small&seed=2&run=1"`, `lead Red`) as checks.md's Goal, AC1–AC4,
   AC6 and D7 Page lines say: raise one warrior, move it to the clan the Reach line names, end turns,
   read the panel, the feed and `inspect`; claim a tile over clan 429's home and see it stay
   unaligned; march to a Blue clan off Blue's capital and read the freed line, then the win; sum
   Red's clans and units against its Standing. It exits non-zero on a miss and writes what it saw,
   with two shots, to `relay/specs/638/page.md`. Then watch small 2 (no civ led) for 60 turns from
   the pick and note in `page.md` the AI's armies winning clans (D6's Page line).

## The lines you own (from `checks.md`)

The Support lines that name `readings.md` and the Page lines that name S2, for: Goal, AC1, AC2, AC3,
AC4, AC6, D2, D3, D4, D6, D8. Report each as met, not met or unclear, with the number that says so,
at the top of `readings.md`. Don't judge the piece; the review does.

## Done

`readings.md`, `page.md`, `page-small2.mjs`, `readings.py` and the two sweep JSONs are committed;
`page-small2.mjs` passes on this branch.
