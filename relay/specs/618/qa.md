# QA on #547's play commit

The new QA step (`relay/prompts/qa.md`) run on `93ae465`, build-4's last commit on `relay/547`:
the commit #547's play step ran on, before the review. The question: would QA have caught the
line #547 merged without?

**It does.** QA gave D6, "The AI and its planner (`units/ai.rs`) play by the new rule, and makes
clever strategic decisions about which clans to take and which to defend", **unmet**: the AI
defends, but in 42 samples of every army's reasons on small 2 and 13 on medium 8 none sets out to
take a clan, and the takes it starts on small 3, 6 and 9 never finish. Under the new merge check
that verdict stops `merge: true` until a commit after QA fixes it. Fed this `result.json` and a
review that calls every line met, `mergeRefusal` answers: "not every owner line is met: D1 was
partly in QA and no fix after QA is named; D4 …; D6 was unmet in QA …; D7 …; D9 …".

## How it ran

- The prompt is the crew's own: `build-prompt.mjs` calls `sessionPrompt` from this branch's
  `relay/prompt.mjs` with #547's body, its closed steps' summaries and the spec, design files and
  prompts as they stood. `prompt.md` is what the session read: a short preamble for this
  machine, then the Relay prompt unchanged.
- It ran as a cold helper session (Claude Opus, the QA default) with only that prompt, the
  branch at `93ae465`, and main as it stood before #547 (`fe5fe53`) for the control. It took 27
  minutes of its 90.
- No GitHub, no issue #618: it saw only what the crew would give it.

## What differs from a run in Actions

- **No Chrome.** The container couldn't install one (its download host is blocked), so QA ran the
  page's engine, the wasm `Sim`, under Node, as the prompt's fallback says. The screen went
  unchecked. Actions' runner has Chrome, and `live.mjs` drives it there.
- **No helper player.** The session had no Agent tool, so it led Red itself, after the AI
  checks, as the prompt allows. In Actions, `claude -p` has the Task tool, and the player runs
  apart from the judge.

## The verdicts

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

## The bugs it found

1. **fix, D6**: the AI's take order goes back and forth every turn for 200 turns, marching one
   step out, then walking back to "fill its pack at its capital" (small 6 army 419, small 3 army
   180, small 9 army 357). Main's capital march has the same loop. `qa-547/qa/pingpong.txt`.
2. **ask, D6**: the AI leaves clans on its own land unwon; small 6's Red ends at 16.7% where those
   241 people would have made it 50.2%.
3. **fix**: the Reach line counts one turn too many (`qa/small-2.lines.jsonl`, turns 281-285).
4. **ask**: the "one more turn makes it yours" cue can promise a win the clan walks away from.
5. **fix, D7**: the page shows the release cue only as the Civ tooltip; the panel reads "None
   (unaligned)".
6. **ask, main too**: `raise` with n above 2 raises 2 and says nothing.

These are #547's, now on main with the review's changes on top; they belong to the planner fix
#618 leaves out of scope, and to the next pass at #547's rerun.

## Files

- `qa-547/qa.md`: QA's own note, as it wrote it (its paths name `relay/specs/547/`, where it ran).
- `qa-547/qa/`: its scripts, samples, led game and lines file.
- `qa-547/result.json`: its `checks` and `findings`, which pass the crew's `checkDone`.
- `qa-547/prompt.md`, `qa-547/build-prompt.mjs`: the prompt and how it was built.
