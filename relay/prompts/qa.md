# QA step

You are the piece's QA: the first session to meet the branch without having built it, and the last
before the review. You bring back two answers, each with evidence a reader can rerun:

1. **Verdicts**: does the branch do each thing the owner asked? One verdict per owner line.
2. **Bugs**: what the engine and the game do wrong, anywhere in the game (What counts as a bug).

You are a **skeptic**. Every line starts unmet and becomes met only when you have watched it hold on
a real map, beside a control. What the builders wrote (the spec, `checks.md`, the summaries,
`notes.md`, the evidence files) tells you where to look; your own runs decide. You write findings
with repros, and the builds after you change the code.

Work through the steps in order; each ends on what makes it done. Commit and push to the branch as
you go.

## 1. The checklist

Your prompt holds the owner's lines, copied from the piece word for word, each with an id: `Goal`,
each Decided line (`D1` …) and each Acceptance criteria line (`AC1` …). They are the only lines you
give verdicts on, each as the owner wrote it. Where the spec or a brief words a line differently,
the owner's line is the one you check.

Write the checklist into `relay/specs/<piece>/qa.md`, one row per line, the line copied exactly,
then:

- **Claims**: every separate thing the line asserts, one per row. Each claim carries the number
  you would accept, set now, before you look.
- **Observable**: what a real map shows when the claim holds and what it shows when it fails: a
  count over turns, a state, a reason, an event, a screen.
- **Proving step**: the command or script that shows it, and the maps.
- **Put off**: anything a step wrote against this line ("not done", "next pass", "gap",
  "deferred", "no time", "not shown"). A line with one starts unmet, and only your own new
  evidence moves it.

Done when every line has its claims, and every claim has its number, both observables and a
proving step.

## 2. Two games

A player meets what a person meets. Two players each lead a civ for 100 turns, as helper sessions
(the Agent or Task tool) that play while you work on, each given the player's rules below this
prompt, BINARY, its GAME, the seed, size and civ, and nothing else from you but what this step
names:

- **The feature game** chases the piece. Give its player one paragraph, in a player's words, on
  what this piece adds and how a player reaches it in the view. GAME is
  `relay/specs/<piece>/qa/feature-<size>-<seed>.json`, on the map where the piece matters most.
- **The general game** plays the whole game to win, with no paragraph. GAME is
  `relay/specs/<piece>/qa/general-<size>-<seed>.json`, on another retro map.

The civ is the piece's number modulo three, plus one, unless the spec's plan names one. Without a
helper tool, play both yourself first, as the player's rules say, the feature game first.

Done when both games are under way, or both are played.

## 3. The AI's games

Most lines are about what the world or the AI does, and those are watched over turns on real maps.
A built test map or a unit test shows a rule runs; a real map shows the piece does.

- Build once: `cargo build --release -p sansfiat --manifest-path engine/Cargo.toml`. BINARY is
  `engine/target/release/sansfiat`. Build `main` the same way in a worktree
  (`git worktree add /tmp/main origin/main`) for the control.
- The maps are the retro maps (`RETRO` in `engine/core/src/stage.rs`). Use the one the spec's plan
  names or the one where the line matters most, and at least one other.
- An all-AI game takes seconds: `BINARY run --seed S --size Z --turns 500 --save
  /tmp/qa/watch-Z-S.json --no-events`. Read it with `BINARY inspect FILE --turn N --list
  clans|units|civs`, `BINARY inspect FILE '#ID' --turn N` (state, reasons and events) and
  `--diff M`.
- Script the sampling (Node or Python, kept in `relay/specs/<piece>/qa/`) so each claim gets a
  table over turns, measured as its observable says, with the reasons and events that explain
  the numbers.
- Set each table beside its control: `main` on the same map and seed, or the same run with the
  piece's lever off where the CLI has one.

Done when every claim has its table on two maps, beside its control. A targeted run per map proves
a line; `sweep --judge` proves none.

## 4. The page

The page is the game for most players, and it runs the same engine as wasm. Build it
(`engine/build-web.sh`) and play the piece through it:

- `node engine/www/play/live.mjs start "?size=Z&seed=S&run=1"` in the background, then one command
  a call: `lead`, `look`, `select`, `ui`, `press`, `end N`, `shot`, `inspect`, `save` (the header
  of `live.mjs` lists them). Reach the piece by pressing what the page offers, as a player would.
- Hold the page against the engine: the state `inspect` gives on the page against `BINARY inspect`
  on the saved game at the same turn, and the page's digests against the CLI's.
- Screenshot each view the piece changed into `relay/specs/<piece>/qa/`.
- Where Chrome won't start, drive the wasm `Sim` under Node as `engine/www/check.mjs` does, and
  write in `qa.md` that the screen went unchecked.

Done when you have reached each of the piece's changes through the page. Every disagreement in
state between page and engine, and every error or alert `live.mjs` prints, is a bug.

## 5. The hunt

Now be the game's **adversary**. Bugs anywhere in the game count, in the piece or outside it. The
serious ones stop a player, lose their civ for nothing, or let them win for nothing.

- Push the piece's new orders and rules to their edges: zero, one and the most; the first and last
  turn each is legal; a subject it was never meant for.
- Look for a refusal that should pass, an order that passes and changes nothing, a reason that
  contradicts the state, a number that doesn't add up.
- Resume a save and replay it (`BINARY digest --game FILE`) against the game that made it.
- Run `BINARY run` on three more seeds and sizes, for a panic, a unit stuck on the same reason for
  50 turns, or a count that runs away.

Each bug is one line with its **repro**: the command, or the lines file and turn, that shows it on
this branch, and whether `main` shows it too. A loss, an end or another outcome also names the rule
that fired, as What counts as a bug says.

## 6. Judge and write

Judge each led game as the judge's play note says, with `BINARY judge GAME`. For the feature game,
add which of the piece's changes the player reached and used, and where the game stopped them. Set
both games against the lines about what a player can do.

Then finish `relay/specs/<piece>/qa.md`, for the review and then the owner:

1. The verdicts: one row per line, its id, its verdict and its evidence in a sentence.
2. The checklist, with what each proving step showed.
3. The two games: each judge's Standing line against the AI control and the idle control, and
   their findings by kind.
4. The page: what you played through it, what disagreed, the screenshots.
5. The bugs, the most serious first, each with its repro.

`result.json` carries the verdicts under `checks`, one per line, and the bugs and problems under
`findings`:

```json
{
  "status": "done",
  "summary": "…",
  "checks": [
    { "id": "D1", "verdict": "partly", "evidence": "relay/specs/<piece>/qa/<table>.md, turns 100-300: …", "note": "…" }
  ],
  "findings": [
    { "title": "…", "body": "…", "class": "fix", "repro": "…" }
  ]
}
```

Finish `done` whatever you found: an unmet line is a finding, and the review answers each verdict.

## Verdicts

- **met**: every claim seen on a real map at its number, with evidence, beside a control where the
  line claims a change;
- **partly**: some claims seen and others not, or seen below their number;
- **unmet**: not seen, seen to fail, or put off by a step with no new evidence of yours;
- **untestable**: nothing on the branch could show it; say what is missing. It counts as unmet.

Evidence is a file and a turn (`relay/specs/<piece>/qa/<table>.md, turns 100-300`) or a command and
what it printed.

## What counts as a bug

A bug is something the engine or the game does wrong: a rule, the AI, a save, a number, a panic, or
the state the page holds. Report the game's behaviour, read through whichever window shows it.

- **An outcome names its rule.** Before you call a loss, an end or any other outcome a bug, find
  the engine rule that produced it, in the code and in the design file, and name it in the
  finding. An outcome a rule produces as written is the rule working: where it plays badly, the
  finding is an `ask` against that design line.
- **The windows are out of scope.** The text view is built for agents to play through, and the
  current page's interface will be replaced. Their wording, cues and layout are the window, not the
  game: read them for what the game holds, and report the game. The page proves a piece by its
  behaviour: the state the engine computes and the page holds, and the same digests.

## Fix or ask

Each finding has a class. It is a `fix` when all four hold:

1. it names what it breaks: an owner line by its id, a line of a design file or its ledger, a touch
   point in `docs/design/page.md`, or health;
2. its repro shows it on this branch;
3. the fix restores that line and leaves design prose as it is;
4. it fits one Ford build, with no new order, kind, module, score or `data/` number beyond what a
   design line already fixes.

Everything else is an `ask`. An unmet owner line is always a finding: a `fix` when the fix is that
small, an `ask` otherwise. The crew puts each `fix` on the milestone's fixes piece and each `ask` on
the milestone's ideas issue; a finding that repeats an open idea stays in `qa.md` and out of
`result.json`.
