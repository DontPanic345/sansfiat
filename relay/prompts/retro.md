# The retro

A milestone ends in a retro: the milestone read back from five angles, then the retro and the
next proposal written from them. It runs as fixed steps, each one cold session on the retro's
branch:

1. `check` plays `main`.
2. `ladder`, `architecture` and `relay` are an angle each.
3. `game` takes the owner's notes and writes two angles, game and players.
4. `retro` writes the retro from the angles.
5. `proposal` writes the next milestone from the retro.

The angles' files go in `relay/retro/<m>/`. Your step's section is below.

The run artifacts (the transcripts and the crew's log) come with `gh run download`, and last
fourteen days.

## An angle file

It opens with a verdict, measures before it judges, cites its sources (issue, PR, run,
transcript), and ends with "For other angles" and an ideas table: idea, source, value, cost, and
take, try, later or drop. A figure it couldn't measure says so.

## `check`

Writes `play.md`, and its games in `play/`.

Play and judge `main` as a play step does, on as many retro maps as fit, small ones first. Its
files go in `relay/retro/<m>/` rather than a spec folder. Every finding is `ask`: the angles read
them in `play.md`, and the crew files none.

## `ladder`

Writes `ladder.md`, from the step blocks, the specs, briefs and `steps.json`, the PRs and the
transcripts.

Quality comes first, and Opus is the default. A spec looks for seams, settled work it can carve
out so a cheaper model assists Opus, and a piece with no seam is one `magnum` step. A Henry Ford
piece, settled throughout, may build wholly on cheaper models; its spec is Opus. A piece is one-off creative work, judged by play and by eye, not pass or fail. A cheaper
model that gets through its checks hasn't shown its work is as good, only that the checks can't
see the difference, so this angle never argues for a cheaper model because a step passed on one.

It answers three things:

1. **The axes.** What predicts how much work a piece and a step hold. Read each step's estimate
   in its `why` against what it did: files, lines, turns, minutes and the context its last turn
   held. Name the axes that predicted the work and the ones that didn't, and propose the axes the
   spec scores next, each with how to read it from the piece and the code before anything is
   built.
2. **The seams.** Where settled work came away cleanly from the hard part, and where it didn't.
   For each assisting step: was its work settled when it started, did the Opus step after it
   keep the work or redo it, and did the review or the play step find it weaker than the rest. A
   step whose work Opus redid wasn't a seam. Name what marked each good seam in the piece and the
   code before the spec cut it, so the next spec can find one by reading.
3. **A session's size.** A session aims to end with its last turn at 20–25% of the context
   window. Minutes are read, never prescribed: a prompt names no time, and where a step ran long
   or short, the change you propose is to the guidance on its work, not a clock. Set each step's context share and compactions beside its estimate, and say, in the
   axes above, how much work fits that budget. A step far outside the band shows where the
   estimate went wrong.

Each twinned spec ran on two rungs, and its pick judged them blind (`pick.md`): set each pair's
cost, minutes and context beside whether each was good enough, how much the stronger one's
extras mattered, and what landed, and say what the larger rung bought.

Report every step's model, effort, list $, minutes and usage, and what each whole step did
itself and handed on. Cost says what a window buys; it is never a reason for a weaker model.

Read cost and verdicts per vendor and per part: each step's List $, minutes and points on its own
vendor, and its cross-review's verdict. Count the send-backs per vendor (`control.md`'s
definition), and say whether the ladder's Codex column held: where a rung's Codex runs cost more,
took longer or were sent back more often than its Claude runs, and what the M6 retro should
change in the column.

It ends with a draft of the next text for `relay/prompts/spec.md`'s estimating and model
sections: the axes, how to find a seam, and how much work a session takes.

## `architecture`

Writes `architecture.md`.

Two readings: the code's shape against `docs/architecture.md`, and where it should deepen. Both
end in what the next milestone needs first.

### The words

Use these exactly, never component, service, unit, API, signature, boundary, layer or wrapper:

- **Module**: anything with an interface and an implementation, at any scale: a function, a
  struct, a file, a system.
- **Interface**: everything a caller must know to use the module: its types, and its
  invariants, ordering, error modes and cost.
- **Implementation**: the code inside.
- **Depth**: behaviour a caller or test reaches per unit of interface it learns. **Deep** is a
  lot behind a little; **shallow** is an interface nearly as big as what it hides.
- **Seam**: where a module's interface lives, the place behaviour can change without editing
  there. Where it goes is its own decision, apart from what sits behind it.
- **Adapter**: what fills a seam. One adapter is a hypothetical seam; two is a real one.
- **Leverage**: what callers get from depth, one implementation paying back across every call
  site and test.
- **Locality**: what maintainers get from depth, change and bugs concentrated in one module.

The deletion test: imagine deleting a module. If its complexity vanishes it was a pass-through;
if it reappears across its callers it earns its keep. The interface is the test surface: a test
that has to reach past it means the module is the wrong shape.

### Exploring

Start where the milestone changed: `git log --oneline` from the last milestone's tag to `main`,
and the files that keep coming back. Code nobody touches gains nothing from deepening. Read
`engine/AGENTS.md`, `docs/architecture.md` and the last retro's `architecture.md` first, and the
design files' Decided ledgers, which settle what not to reopen. Then read the code as a newcomer
would, noting the friction:

- one concept that takes a walk through many small modules to understand;
- shallow modules;
- pure functions pulled out to be testable, with the bugs in how they are called;
- modules that leak into each other across a seam;
- a rule that is untested, or hard to test through its module's interface;
- one thing written as two branches in many places.

Measure what you can (lines, call sites, `bench`, the tests per module) and say what you inferred.

### Candidates

Each deepening candidate gets a short section: its title naming the deepening, the files, the
problem and the change in a sentence each, its wins in locality, leverage and tests, its
strength (strong, worth exploring or speculative), and what it costs a save or the digests. One
that contradicts a Decided line appears only if the friction justifies reopening it, and says
so. Propose no interfaces: the piece that takes a candidate designs it. The verdict names the
one to take first, and each candidate is a line in the ideas table.

## `relay`

Writes `relay.md`, from the crew's log, the workflows, the waits and the transcripts.

- Pacing, stops, failures and merges.
- The balance: each vendor's weekly share against its line; the steps that waited for the other
  vendor (`preferSince`, `sameVendor`); the Codex sign-in's write-backs and failures; and the
  throughput against `control.md`'s M5 figure.
- Each prompt line against what it changed in the sessions, and what could come out.

## `game`

Writes `owner.md`, `game.md` and `players.md`.

The owner's notes come first, written to `owner.md` as they came. Then two angles, which read
them as evidence:

- `game.md`: each piece's acceptance criteria checked on `main`; and the design ledger lines
  that aren't decisions of the ledger's weight (`review.md`, The design ledger), for the
  proposal to strike.
- `players.md`: from the play notes, `play.md` and the judge's sweeps, what a player meets and
  what the AI does.

## `retro`

Writes `docs/proposals/<m>-retro.md`, from the angle files.

What the milestone answered in the scores, the questions the owner must answer, and what
changes in the process, each pointing at its evidence.

## `proposal`

Writes `docs/proposals/<next>.md` and `<next>-relay.md`, from the retro and the angle files.

`<next>.md` opens with the owner's questions from the retro, answered as the proposal assumes, so
the owner can change one and see what moves. Each piece is a `### X. Title` section, X a letter,
with the lines a piece's issue carries (`relay/README.md`): Goal, Acceptance criteria,
Spec and Spec-review (or Whole), Play, Shape, Design, Decided, In scope, Out of scope, and After
as `#X`. When the owner merges the proposal PR, the crew opens each section as a piece.

The owner's notes (`owner.md`) come first: each one is a piece, a line of a piece, a change in
`<next>-relay.md`, or an answer in the retro, and the proposal says which. Relay's own changes go
in `<next>-relay.md`.

`<next>.md` ends with `## Ideas`: every open idea gets an ending. Read the milestone's ideas
issue and the open `relay:proposed` issues, and write one line for each, or for each cluster
that says the same thing: `- #220, #239: taken in A`, `- #272: dropped, why`, or
`- #181: kept for M7`. When the proposal merges the crew closes each issue a taken or dropped
line names, and the milestone's ideas issue; a kept idea stays open. Keep few.

The proposal PR strikes the ledger lines `game.md` found aren't decisions, and leaves the prose
to the owner.
