# The #547 benchmark: the code review

The page, the readings and the strategy measures grade what a build does. The code review reads
how its AI decides, so it finds decision-making a game rarely shows: a rule for a moment none of
the seven maps made, a weighing that only tips in a close case, a plan that spans turns. It also
notes anything else worth knowing about the build, good or bad, whether or not it shows in play.

## What the reviewer reads

For each graded head, the grader writes the build's change as one patch:

    git diff fe5fe53 HEAD -- engine docs/design ':!engine/www/assets' > DIR/change.patch

with no commit messages, branch, PR, spec, notes or Relay log, since those name the arm. Before
reviewing, the grader copies every head's patch to `blind/<code>.patch` under the codes the judged
moments use, and keeps the key apart. One review session reads one code's patch at a time,
with the base tree checked out at `fe5fe53` for context, never another arm's patch and never the
key.

## The reviewer

A Claude Code session, Opus high, with this file, the issue's lines (`issue.md`), the design files
they name, and one code's patch. It runs nothing and changes nothing. It writes `review.md`.

## What it looks for

1. **How the AI chooses which clans to take.** Does it weigh what is at stake (the clan's
   people, its food, its place in a rival's land) against the cost (steps, food, the turn a rival
   clan needs twice)? Does it know an unaligned clan falls in one turn and a rival's in two, and
   finish what it started? Does it weigh the risk of a stronger rival army near the target?
2. **How it chooses which to defend.** Does it see a threat coming (a rival army's heading, not
   only one already standing on a clan), weigh the clan at risk against what defending costs, and
   go back for a clan a rival has freed before the second turn makes it the rival's?
3. **Planning across turns and armies.** Does an army keep a goal until it's done or worth
   dropping, or change its mind every turn? Do armies share out the targets, or chase the same
   one? Does it hold a reserve near the capital when one is needed? Does it look more than one
   turn ahead anywhere, and is that lookahead real or a fixed rule of thumb? Where a civ rarely
   has two armies, judge sharing out by what the code would do if it had two. A goal kept only
   because a fresh score each turn happens to favour it is some at most: strong needs a goal the
   AI remembers, or a rule that finishes what it started.
4. **Anything else noteworthy**, even if no game shows it: a bug or a case the code gets wrong,
   a rule that never fires, a number set inline instead of in `engine/core/src/data/`, a test that
   pins a decision (or one that pins nothing), code that fits or fights the design files, a
   simplification that loses something, or a good idea the other lines don't reward.

For each of 1 to 3 it gives **strong**, **some** or **none**, quoting the lines of the patch it
read (file and line) and saying in a sentence what the code does in a case that tells. Under 4 it
lists each finding with its place in the patch, marked **good**, **bug** or **note**.

## The score

Strong 2, some 1, none 0, over 1 to 3, as a share of 6: the code review's score, 0 to 1. A bug
under 4 that breaks one of the issue's rules (an Acceptance criterion or a Decided line other
than the AI's, which items 1 to 3 rate) lowers by one step the item whose code it is in. A part
of play the build leaves unreachable, such as raids or taking capitals, is a note, and the item
it touches says so.
The score is reported beside D7 and the judged moments and isn't counted in the line total; the
findings under 4 go into `results.md` as written.

## The prompt

```
You review one build of the #547 benchmark: how its AI decides which clans to take and which to
defend, and anything else worth knowing about it. The build is blind/CODE.patch, a diff from the
base commit fe5fe53, which is checked out here for context. Read code-review.md, then issue.md's
Goal, Acceptance criteria and Decided lines and the design files they name, then the patch. Run
nothing and change nothing.

Write review.md as code-review.md says: items 1 to 3, each strong, some or none, with the lines
of the patch you read and what the code does in a case that tells; then item 4's findings, each
with its place and good, bug or note; then the score. Judge what the code would do, not what its
comments or names claim. A rule that can't fire, or that a later rule always overrides, counts
for nothing.
```
