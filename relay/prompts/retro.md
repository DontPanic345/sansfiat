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

Writes `ladder.md`, from the step blocks, the specs, briefs and `steps.json`, and the PRs.

- Every step's model, effort, points, list $, minutes and usage.
- What each whole step did itself, and what it handed on.
- What a 5-hour window bought.
- Each spec, brief and `steps.json` against what its builds did.

It ends with a draft of the ladder's next text (the ladder is in `relay/prompts/spec.md`).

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
`engine/CLAUDE.md`, `docs/architecture.md` and the last retro's `architecture.md` first, and the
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
- Each prompt line against what it changed in the sessions, and what could come out.

## `game`

Writes `owner.md`, `game.md` and `players.md`.

The owner's notes come first, written to `owner.md` as they came. Then two angles, which read
them as evidence:

- `game.md`: each piece's question measured on `main`; and the design ledger lines that aren't
  decisions of the ledger's weight (`review.md`, The design ledger), for the proposal to strike.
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
with the lines a piece's issue carries (`relay/README.md`): Goal with its question and control,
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
