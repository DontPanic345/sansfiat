# Sans Fiat

A hex 4X with no money, set among the first civilisations. `docs/design/vision.md` says what
it should be, and everything else serves that.

| Where | What |
|---|---|
| `docs/design/` | What the game should be: the vision and one file per system. The owner's. |
| `docs/process.md` | How the game gets built, what proves a piece, and the scores. |
| `docs/roadmap.md` | The milestones to a finished game. |
| `docs/architecture.md` | The shape the code is growing into, and what each system needs first. |
| `docs/proposals/` | Each milestone's pieces, and the retro before it. |
| `engine/` | The game: a Rust engine, a CLI and a wasm page. `engine/AGENTS.md` is its map. |
| `relay/` | Relay builds pieces in cold sessions. `relay/README.md` is how it runs; `relay/prompts/` is what each step is told. |

## Whoever you are

- The design is the owner's. Build what `docs/design/` says. Where it's silent, decide the
  way it points and record the decision; the review adds it to the design file's Decided
  ledger, and the owner promotes it into the prose or strikes it.
- A piece delivers one goal, a change the player or the AI shows, with acceptance criteria.
  Count what moves the game (`docs/process.md`, Proof and scores), not what shows the code ran.
- Prove on the page, in games on the maps the game is played on. A stage test shows a rule
  works and the sweep measures it; the page shows the piece does.
- Every number lives in `engine/core/src/data/`, a file per system. A rule's reason is one `note` beside it.
- Evidence goes in a file under `relay/specs/<n>/`, which the summary names. Never commit
  `relay/runs/`.
- A PR answers an issue: its description opens `Closes #<n>`. Its branch is `issue/<n>-<slug>`,
  or Relay's `relay/<n>`. Open it as a draft. Once CI passes and the work is done, the session
  that opened it marks it ready before it ends. A benchmark's PR never merges, so it stays a
  draft.
- Write plainly, in the present tense. A comment says what is, not how it came to be: the
  commit carries the history.

## Checks

`engine/check.sh` runs everything CI runs on the engine.

The judge: `sansfiat sweep --judge` plays the seven retro maps with every civ on the AI and
reports the scores, the armies and health beside a control. It is supporting evidence, not
proof, and CI doesn't run it. A piece that moves a score gives the old and new numbers in its PR.

Play: `sansfiat play --game FILE` plays a game a line at a time through the text view, and
`sansfiat judge FILE` scores a played game beside the same map on the AI.
`sansfiat inspect FILE '#ID'` prints one unit, clan, civ or tile as JSON at any turn, and `--diff`
what changed in it; the page answers the same through `game.inspect`, with `game.ui` and
`www/play/live.mjs` for what can be pressed.
