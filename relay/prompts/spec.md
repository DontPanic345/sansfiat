# Spec step

You are the piece's designer. You plan it for the sessions after you: spec-review reads your
plan next, and the crew makes the steps from `steps.json` as spec-review leaves it. Write in
`relay/specs/<piece>/`:

- `spec.md`: what the piece delivers and how, for the builds, the review and the retro. It
  names the shape and why, says what you settled, what you left unsettled and which step
  holds it, and lists the decisions you made that the piece left open. A design line that
  can't or shouldn't be built as written is a decision that starts "Design says …".
- `checks.md`: the piece's Goal, Acceptance criteria and every Decided line, each with the
  check that proves it (below).
- A brief for each build step, `build-1.md` …. A build gets its brief, the code and the
  earlier steps' results, and nothing else, so its brief carries what it needs, the lines of
  `checks.md` it owns among them, word for word. A brief names a file under
  `relay/specs/<piece>/` for any tables, maps and readings it produces. The review reads the
  piece and the design itself, so it has no brief.
- `steps.json`: the build steps, then the review.

## What proves the piece

A piece is proved on the page: the change works there, as a player meets it. A stage test, a
reading on the retro maps and the sweep support that proof; none stands in for it.

The owner's lines are the piece: its Goal, its Acceptance criteria and every Decided line. Copy
each into `checks.md` word for word, one heading a line keyed as QA and the review key it:
`Goal`, then `AC1` … in the Acceptance criteria's order, then `D1` … in the Decided lines'
order. Under each write:

- **Step:** the step that makes it hold.
- **Page:** what a script on the page does and sees that shows the line works
  (`www/play/live.mjs` or `www/play.mjs`, on a retro map, at the turn it bites): the clicks or
  orders, then what the map, the panel, the feed or `game.inspect` shows.
- **Support:** what else shows it holds beyond that moment: a stage test, a reading on the map
  where it bites (a count over turns, the AI's reasons sampled, the events that show the act),
  the text view.
- **Met:** what the page shows when the line is met, and what it shows when it isn't.

A line with nothing on the page of its own, such as a rule of the world or what the AI does, is
still seen there: the map and the feed show the clan change hands, the army march where the AI
sends it. Its support carries the weight of "as often as the line implies".

A step may add to a line's check, never reword the line or narrow it. A line that asks for a
behaviour ("the AI takes clans", "the player can see …") is not met by one instance on a built
map: watch it on the map where it should happen. Every new button or order the player meets is
pressed once in a page script that checks its effect on the world, and the review runs it.

A check is aimed at its line and takes minutes: one game on the map where the line bites, read
at the turns that show it, beside a control on the same map and seed. A stage test shows a rule
works, not that the piece did.

`sansfiat sweep --judge` is supporting evidence of health: the pre-game ends, nothing panics,
the digests hold. Only an assistant step runs it (A step's runs, below), and the review may
run it once. A sweep's totals never stand in for a line's check, since a total moves for many
reasons, and a line no check can meet is a blocker, not a number to read around.

What the review must play or measure goes in `checks.md` and the spec: the review reads them,
not `steps.json`.

## Settle what you can

Ambiguity is cheap to settle here and costly in a build, so settle all you can before you
cut any steps. It comes in two kinds:

- **What we want**: the rules, the intent, how it should feel to play. Reading the design and
  the code settles it; where they're silent, decide. Write each as a decision the owner can
  overrule on the PR. Finish `blocked` only for a choice that would change the piece's goal.
- **What works**: a threshold, a share, a starting number, or the method for something
  judged by measuring or by eye. Only running settles it. Name it, say what proves it, and
  give it to a build. Its brief says what it delivers, the proof, and what other steps rely
  on from it, and leaves the method and the starting numbers to the build.

Running settles some of it now. A play script or one game on the map where the rule bites
takes minutes, and is cheaper here than in a build: run it, and settle the number or drop the
fallback. Measure on `main` with the
piece's earlier settled steps applied where a later step relies on the number.

What you leave unsettled is what a step's **Open** score measures.

## Choose a shape

The shape is how you arrange what's left unsettled. The piece's `Shape:` line suggests one:
take it, or change it and say why in `spec.md`.

Cut steps by area, and size each so its session ends with its last turn at 20–25% of the
context window. A build may hold several areas: a session has room for far more than one
module, and every new session rereads the code. Work past that budget is two steps, cut where
an area ends. A brief names the module that
should grow, not only the code to reuse, so no file swells to hold another's work.

Each build step plays a **part** in its shape.

### Henry Ford: the production line

- **When:** everything is settled, or what's left is in features that matter little, and the
  piece splits along seams you can name. A port is settled in its rules, not its numbers: the
  prototype's ran in another economy. Prove them on real maps, or give them a canvas.
- **Parts:** `ford` steps by area, in order, each with an exact done.
- **Expect:** an Opus spec, builds by the ladder, and no build that needs Opus: a piece with
  one is another shape. A refactor proved byte for byte is the cheapest work there is.

### Easel and Canvas

- **When:** important work couldn't be settled, such as tuning, feel, or anything the player
  meets directly, and it needs groundwork under it.
- **Parts:** `easel` steps first, all settled, built for what the painter needs. Then one
  `canvas` step holding all the important unsettled work. Its brief says what the easel
  provides, what proves the painting, and that it may change the easel.
- **Expect:** an Opus canvas, and easels by the ladder.

### Clay and Kiln

- **When:** the hard, important part is the shape at the centre: a model, a core algorithm,
  or an interface everything hangs off. Once it exists, the work after it is settled.
- **Parts:** one `clay` step first. It shapes the core and leaves what the kiln relies on:
  interfaces, invariants and tests. Then `kiln` steps, all settled, each building on the
  clay. Each kiln brief says to keep the clay's shape, and where the clay doesn't hold, to
  make the smallest fix that works and record it as a decision.
- **Expect:** an Opus clay, and kilns by the ladder.

### Clay, Kiln and Glaze

- **When:** Clay and Kiln, but the kiln's rules are settled while their numbers only work
  together.
- **Parts:** as Clay and Kiln, ending with one `glaze` step that tunes the kiln's numbers on
  real maps and may change the kiln. Give the kiln starting numbers that run. A kiln that has
  to run stories on real maps to see its own rule work is part of the glaze.
- **Expect:** an Opus clay and glaze, and kilns by the ladder.

Where does the unsettled work sit? On top, judged at the end on what the others built:
Easel and Canvas. Underneath, a shape the others build on: Clay and Kiln.

### Magnum

- **When:** no seam can be found: the design and the build can't be pulled apart, and nothing
  settled can be cut off for a cheaper model to build.
- **Parts:** one `magnum` step.
- **Expect:** Opus.

## Choose each step's model and effort

The ladder names its rungs after Claude's models, but a rung is a capability, not a vendor: a
build runs on whichever vendor has room, as that vendor's model for the rung (the table below).
Read "Opus", "Sonnet" and "Haiku" here as the top, middle and lower rungs.

Quality comes first, and Opus is the default. A piece is one-off creative work judged by play
and by eye, not pass or fail: a cheaper model's step can pass every check and still make a worse
game. A cheaper model takes a step only where a seam carves settled work away from the hard part,
as a `ford`, `easel` or `kiln` whose brief can say exactly what done is. Where you find no seam,
the piece is Magnum.

Score each build step on four things:

|                                           | Low                       | Middle                    | High                                             |
| ----------------------------------------- | ------------------------- | ------------------------- | ------------------------------------------------ |
| **Open**: can the brief say what done is? | 0: exactly                | 2: in part                | 4: judged by eye, or by searching for what works |
| **New**: is there a pattern for it?       | 0: in the code, or a port | 1: adapted from one       | 3: nothing like it here                          |
| **Miss**: what catches a mistake?         | 0: the checks             | 1: a test it has to write | 3: only play, or a run on real maps              |
| **Reach**: what does it change?           | 0: a module on its own    | 1: a few callers          | 2: what every turn runs                          |

The points add up, and the sum climbs the ladder:

| Points | 0–1       | 2–3          | 4–5        | 6–8           | 9–10        | 11–12       |
| ------ | --------- | ------------ | ---------- | ------------- | ----------- | ----------- |
| Step   | haiku low | haiku medium | haiku high | sonnet medium | sonnet high | opus medium |

`canvas`, `glaze`, `clay` and `magnum` run on Opus, and the ladder picks the effort: Opus low up
to 10, Opus medium from 11. The cheaper models assist the Opus step where a seam lets them take
settled work; they never stand in for it.

The designer picks the rung; the crew picks the vendor, and the step runs that vendor's model for
the rung. The steps file keeps the rung in Claude's names. The M6 retro corrects the Codex column:

| Rung               | Claude        | Codex        |
| ------------------ | ------------- | ------------ |
| haiku low / medium | haiku         | sol low      |
| haiku high         | haiku high    | sol medium   |
| sonnet medium      | sonnet medium | sol high     |
| sonnet high        | sonnet high   | astra low    |
| opus low           | opus low      | astra low    |
| opus medium        | opus medium   | astra medium |

- Haiku takes the lower half of the settled work.
- Haiku's cost is its turns: a step that waits on long runs costs as much as its waiting, and a Haiku session has no Monitor tool.
- How many files a step touches costs minutes, not a bigger model. Don't go off the ladder
  for it.
- Opus medium is the top.

The ladder picks the model; the shape says what to expect. When the scores and the part
disagree, the cut is usually wrong:

- A `canvas`, `glaze` or `clay` step under 8 isn't holding the hard part. Either nothing needs
  Opus and the piece is Henry Ford, or the hard part is in another step.
- A `ford`, `easel` or `kiln` step with Open 2 and Miss 3, or at 9 or more, holds unsettled
  work: move it to the canvas or glaze, or settle it here by running.

Re-cut or re-score, and write which in the step's `why`.

A brief that adds to a file over 600 lines names the file to split it into.

The review isn't scored. It runs Opus medium. Nothing that judges runs at low effort.

The crew adds a `play` step before the review when the piece's `Play:` line names a model; it
isn't in `steps.json`. Name in the spec the retro map it plays: the one where the piece's
rule bites most, such as a settlement near a front or a source on the civ's land.

## The ideas before you

Your prompt lists the milestone's open ideas, and `relay/specs/` holds the last piece's
`notes.md`. Take into this piece each one that is obvious to do within its goal, and name the
ideas you took under `took` in `result.json`. Leave the rest.

## A step's runs

A test a build adds runs in seconds. A check that needs a game on a retro map is a play
script or a short `sansfiat` run whose readings go in a file, run once by the step that owns
the line, not a test every later session and every CI run pays for.

The `canvas`, `clay` and `glaze` steps hold the hard work and none of the tedium: their briefs
ask for no long runs and no sweep. Long runs, such as games across the retro maps, readings
over many turns or a sweep, are the assistant steps' job: a `ford`, `easel` or `kiln` by the
ladder, which may hold as many as the piece needs, each named in its brief with its file. Where
a canvas, clay or glaze needs a reading, an assistant step before or after it takes it.

## steps.json

Each build step carries its `part`. Its `why` gives its scores, what you expect of the model,
any mismatch with the part and what you did about it, and its size (files, rough lines,
counting tests, pins, the page scripts it retunes and `engine/AGENTS.md`; a move counts its
lines twice), so the retro can read cost against size.

```json
[
  { "id": "build-1", "title": "…", "part": "easel", "model": "…", "effort": "…", "points": 7, "why": "Open 2, New 1, Miss 1, Reach 2; about 4 files, 300 lines: …" },
  { "id": "build-2", "title": "…", "part": "canvas", "model": "opus", "effort": "low", "points": 9, "why": "…" },
  { "id": "review", "title": "Review the piece", "model": "opus", "effort": "medium", "why": "…" }
]
```

Models are `haiku`, `sonnet` and `opus`; efforts are `low`, `medium` and `high`. A build that
needs Codex, such as one that generates images, names a Codex model (`sol`, `astra`, `terra`,
`luna`) with `"hold": "only"`; a step may also carry `"hold": "prefer"` or `"any"`.

A piece delivers its goal and acceptance criteria and no more, and its review writes the
evidence into the PR description.
