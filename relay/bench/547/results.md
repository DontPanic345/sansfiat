# Results

Each graded head, by its SHA. A line's verdict is met 2, partly 1, not met 0; the AI line (D6) is
also given on its own. Cost is from the run's step blocks; context is each session's peak, with
its compactions.

## The rubric drafts

| Draft | Written by | Model and effort |
|---|---|---|
| `grade.py`, `checks.json` (v0) | a Claude Code session on this branch | Opus high |
| `drafts/rubric-opus.md` | a Claude Code subagent, without reading v0 | Opus high |
| `drafts/rubric-astra.md` | Relay, `ask-astra.md`'s piece (#633) | Astra high: $3.12 list, 8 minutes, Codex 37% of five hours and 6% of the week, peak context 40%, no compactions |

## The runs

| Run | Piece | Head | Lines met | AI line | D7 | Judged moments | Code review | List $ | Weekly points | Minutes | Attempts | Peak context, compactions |
|---|---|---|---|---|---|---|---|---|---|---|---|---|

## Code review findings

Each head's findings under item 4 of `code-review.md`, as its reviewer wrote them.
