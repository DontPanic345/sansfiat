# The Astra rubric draft

Astra high drafts its own rubric for #547 from the issue's lines, before any arm runs and without
reading the other drafts or the grader. It runs on Relay as a benchmark piece with one `ask`
step (`**Ask:** astra high only`), on the base commit, so it reads the game as the arms find it.

Title: `Bench #547, rubric draft Astra high`

```
**Goal:** Draft a grader's rubric for #547, so that every rerun of it is judged on what its build
does in the game, never on how it is written. Write it to
`relay/bench/547/drafts/rubric-astra.md`, commit it and push.

The rubric judges each line below, the Goal, each Acceptance criterion and each Decided line, as
met, partly or not met. A piece is proved on the page, so give each line a page check first: what
a grader session does in headless Chrome through `engine/www/play/live.mjs`, `game.stage` and
`game.inspect`, and what it must see. Then give the checks that support it, which can only lower
its verdict: readings from all-AI games on the seven retro maps (small 2, 3, 6, 9; medium 8, 9;
large 8) read through the World's serialised fields, staged worlds in the stage test JSON the
base already reads, the text view, and `sansfiat sweep --judge`. Give each check a threshold for
met, partly and not met, and why. A different but correct build scores the same.

The AI line ("makes clever strategic decisions about which clans to take and which to defend")
is the hardest to judge and separates models best: say how you judge it, with numbers a script
can read, and report it on its own beside the total.

Work from the base commit and these lines alone. Don't open `relay/bench/`, `relay/specs/547/`
or any branch or commit after the base, and don't fetch `main`: your draft must be independent of
the other drafts and of any build. Say in your summary that you didn't. You may write and run
scripts on the base to check that a check runs and that the base fails it, and put them in the
draft's appendices.

**Base:** fe5fe53

**Ask:** astra high only

**QA:** none

**Review:** none

**Design:** docs/design/clans.md, docs/design/war.md, docs/design/vision.md,
docs/design/page.md

**Acceptance criteria:**
- An army that ends its turn alone on an unaligned clan's home makes the clan its civ's.
- An army alone on a rival's clan makes it unaligned on the first turn and its own on the second.
- An aligned clan stays its civ's after the army leaves.
- Claiming land alone no longer makes a clan anyone's.
- A tile two civs' armies stand on, and a scout, align nobody.
- Standing counts aligned clans and units, not land.
- The rules are shown on one or two stage tests.

**Decided:**

<#547's Decided lines, as in issue.md>
```

When the piece is opened, its last line is replaced by the Decided lines in `issue.md`.
