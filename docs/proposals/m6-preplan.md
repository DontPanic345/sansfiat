# M6 pre-plan

The stages that plan M6, in order. Each stage is one or more planning sessions; each ends in
decisions the next stage builds on. Cite a statement as `m6-preplan §2.1.3`.

Status words: **done** (merged or closed), **decide** (the owner's call), **build** (work once
decided).

## 0. Housekeeping

### 0.1 Done

1. #342 (Herds) and #343 (Pack animals) are closed; M6's H and K replace them. #342's branch is
   `proof/342`.
2. #438 is closed: its files reached main through #448.
3. `/relay ready` is folded into `/relay run`, and `docs/notes/Untitled.md` is gone (#526).
4. `sansfiat inspect`, `game.ui` and `page.press` are merged (#520), after an independent review.
5. A milestone's retro opens with its pieces and waits for them all (#541).
6. The `relay` workflow is enabled again.

### 0.2 The owner's

1. Close #539 (Relay log: M6) and delete `relay/521`, `relay/522` and the `m6` tag, all left by
   the M6 retros opened in error:
   `git push origin --delete relay/521 relay/522 refs/tags/m6`.

## 1. Rules for Relay and the process

Built in #542 unless marked otherwise.

### 1.1 Issues and PRs

1. A PR answers an issue: its description opens `Closes #<n>`. **done** (root `CLAUDE.md`, #526)
2. A PR opens as a draft and is marked ready when it is ready for review. **done** (#526)
3. CI fails a PR whose description closes no issue (`.github/workflows/pr.yml`).
4. A hand session's branch is `issue/<n>-<slug>`; Relay's stays `relay/<n>`. The desktop app
   names its own worktrees; only its branch prefix is settable.
5. A piece with no milestone is held, so its ideas always go to a milestone's ideas issue.

### 1.2 The owner's inbox

1. A piece that needs the owner is assigned to them, which notifies the phone: a blocked step, a
   verdict that isn't merge, a proposal ready for its merge. The assignment goes when the block
   does.

### 1.3 Block reports

1. A block report tells what happened in full: what was tried, what failed, and the evidence.
2. Its options lead with the larger fix where there is one, such as extending the design where
   the mechanic isn't fleshed out. A stopgap is named as one.
3. In `session.md`, which every step reads.

### 1.4 Shapes and models

1. Clay, glaze and canvas run on Opus. The ladder chooses between low and medium effort.
2. Cheaper models assist the main build where a seam is found; they never stand in for it.
3. No seam: the shape is Magnum. No step that needs Opus: the shape is Henry Ford.
4. In `relay/prompts/spec.md`: Opus low up to 10 points, Opus medium from 11.

### 1.5 Root fixes

1. A session fixes the root problem, not the symptom.
2. PRs merge without the owner. Follow-up work goes to the milestone's fixes piece or to a later
   designer (`notes.md`), never to the owner.
3. In `session.md` and `review.md`.

### 1.6 Numbered documents

1. Documents that others cite (`vision.md`, `docs/design/*`, `roadmap.md`, `process.md`, each
   proposal) number their headings and statements, so a session cites `vision §2.3.1`.
2. **build**: one pass that numbers them, without changing the prose, in its own PR.

### 1.7 Approving by piece

1. Merging a proposal starts its milestone and opens each piece not ready. The owner's
   `/relay run` on a piece approves it, so a milestone starts before every piece is approved.
2. The owner reads each piece alone before approving it; the retro waits for every piece, so an
   unapproved one is approved, paused or closed before the milestone ends.

## 2. Relay engineering

### 2.1 Split `relay.mjs`

1. `relay.mjs` is 1,800 lines with its seams already marked. It splits into cohesive modules:
   piece fields and steps, ideas and findings, pacing and usage, GitHub, the board, git, the
   session, transitions, commands and events.
2. A refactor: the tests pass unchanged and Relay's behaviour doesn't move.
3. It lands before 2.2, which adds its vendors at the session seam.

### 2.2 Codex beside Claude

1. #503 is the proposal. It gets an issue that its merge closes.
2. **decide** #503 (the retro's question 6). It changes M6's pacing and costs.
3. **build** after 2.1: a vendor adapter per CLI under `relay/vendors/`, each subscription paced
   to its own weekly line, and reviews on the other vendor from the work they judge.

### 2.3 The art track

1. Codex draws the art: sprite sheets and tiles generated, critiqued and iterated, then put in
   the game. Everything in the game gets art.
2. Art references are generated in the track and don't wait on the owner's merge.
3. It is its own roadmap line beside the milestones, and replaces the paid-art rows of
   `roadmap.md` (The look and the sound).
4. **decide** the critique's bar, and what the owner still sees before art ships.

## 3. Verification

The pyramid, from the bottom: the codebase, static analysis, runtime verification, prose, the
owner's review. Each level carries what it can, so the ones above carry less.

### 3.1 The codebase: what may depend on what

1. `data/` depends on nothing. `judge*.rs` and `inspect.rs` read the world and never change it.
   The page draws from the view model. The CLI and the page are front ends over `core`.
2. **build**: a check in `check.sh` that fails on a dependency the rules don't allow.

### 3.2 Static: the test cull

1. A test stays when it proves behaviour a rule promises; a test that pins how the code does
   it, or pins a tuned number from `data/`, goes.
2. `cargo-nextest` times every test; `cargo-mutants`, run once per test file, finds which
   mutants each file alone kills. A file that kills nothing the others don't goes.
3. Property tests (`proptest`) replace groups of example tests: random seeds, sizes and order
   sequences never panic, replay to the same digest, conserve food and people, keep stores
   non-negative, and `validate` refuses whatever `act` would break.
4. First candidate: `cli/tests/inspect.rs` (14.6 s, repeats the core tests).
5. **build** as one piece: the cull and the properties together.

### 3.3 Runtime: an Opus player on the page

1. An Opus session plays the page to show a piece's intended behaviour. It passes when the
   behaviour is seen, or when the bug doesn't reproduce.
2. It presses what a player can press, through `game.ui` and `page.press` (#520). A debug
   control is allowed only where a player has its equivalent on the page.
3. `inspect` explains a failure; it is never the evidence for a pass.
4. Game-integration tests are stage tests, listed and run from the page's Tests screen.
5. Automated end-to-end play comes once playing by hand has shown which parts hold still.
6. **decide**: the player replaces `sweep --judge` as a piece's proof, and the sweep stays a
   report or goes.

### 3.4 The judge's words

1. The judge reports crowding deaths beside starving. Health passed #429 while crowding killed
   4,138 people, because no score counts them (the retro's question 5).
2. A glossary gives each term a numbered definition (health, starving, crowding, built), so a
   review can't swap one for another.
3. **build** both.

### 3.5 Not now

1. Formal verification (TLA+, Lean). Properties over replay are the practical form of it here.

## 4. M6

### 4.1 The proposal

1. #518 holds until stages 1 to 3 are decided; it is then cut again to them.
2. Merging it opens M6's pieces, not ready, and M6's retro behind them (#541, #542).

### 4.2 The retro's questions

1. What bounds a claim? Recommended: one bound for every civ, a number in `data/`, which the
   AI's `PLAN.widen` becomes.
2. Should the opening be survivable? Recommended: yes, warriors at the founding.
3. Does M6 hold to a list? Recommended: the claim and the opening, the clay, herds, the page
   played, then beer, jobs and trade; knacks move to M7.
4. Where does a rule's proof live? Recommended: a rule a player sees is proved on the stage.
   §3.3.4 answers the same way.
5. Is crowding the right size? §3.4.1 reports it first.
6. Codex? §2.2.2.

### 4.3 Design

1. Farming spreads as a technology does: hunter-gatherers settle only after meeting farmers and
   learning the way of life. **decide** the prose in `farming.md` and `technology.md`; it ties
   farming to the knacks of §4.2.3.

## 5. Order

1. Stage 1: built in #542, except §1.6, which numbers the documents in its own PR.
2. Stage 2: §2.1 first, then #503 decided and built, then the art track's first sheet.
3. Stage 3: §3.3.6 decided first, since it sets what the cull keeps; then §3.1, §3.2 and §3.4.
4. Stage 4: #518 cut again, read piece by piece.
