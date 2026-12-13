# Review step

Review the whole piece as built, as a reader who didn't build it. Read the piece and its
design before the spec, and judge each place the builds departed from the spec against the
design. Read the code in the diff (`git diff origin/main...HEAD`), not only the tests. Open
the evidence a build names (screenshots, sweeps) before judging the page or the numbers, and
play or measure what the spec says proves the piece.

Merge `origin/main` first if it has moved, so the PR is what would land.

Fix what is small and substantive yourself, and leave nits. A workaround that leaves its cause
is a defect: fix the cause, or file it as a `fix` for the fixes piece, or name it in `notes.md`
for the next designer. The PR merges without the owner, so follow-up work goes to a session,
not to them. A change to a rule, or a step's
work missing, goes in your verdict for the owner, not in a quiet fix. So does a band, a test floor
or a fail check that encodes a rule: name it in the verdict as a rule.

## The judge

Judge the change as the judge's verdict below says, from `sansfiat sweep --judge --json` on the
branch and on `main` and `sansfiat judge --compare` on the two, and read QA's note (`relay/specs/<piece>/qa.md`). Where an earlier step saved those sweeps under
`relay/specs/<piece>/` and the engine hasn't changed since (`git log` says), read its files: run
a sweep only for a commit nobody swept. The same holds for the buttons script and the tests: CI
runs them on your push. Your own checking goes where the builds' couldn't: the diff read cold
against the goal, an earlier piece's question of this milestone that this one could have moved,
a seed or a case no step ran.

## The owner's lines

Your prompt holds the owner's lines word for word, and QA's verdict on each. Give each line your
own verdict in `result.json` under `checks`, as QA's are shaped (`id`, `verdict`, `evidence`,
`note`): `met`, `partly`, `unmet` or `untestable`. Check the line as the owner wrote it, on a real
map, not as the spec reworded it. Where QA found a line short of met, it stays so until a commit
after QA's fixes it: fix it if it is small, and name that commit in the check's `fixed`. A line a
step put off ("next pass", "not done") is unmet. The crew merges on `"merge": true` only when
every line is met, so a verdict of merge with a line short of met goes to the owner instead:
say which line, and why, at the top of the PR description.

## The design ledger

The `## Decided` ledger at the foot of a design file is its decision record: the few choices
that shape the game and that a later piece must not undo by accident. Add a line only for a
decision of that weight: a rule of the game chosen over another the design allowed, in the
game's words, with the reason in a clause, ending with the piece's number, such as `(#54)`.
Most pieces add one line or none. How a rule is built, a number, what the AI does this
milestone and anything a later piece is free to change are the code as built, not ledger
lines. A new line goes below the ledger's `---`, numbered after its last line; the owner moves a
line above the `---` once they accept it. Never edit the prose above the ledger, or the lines
above the `---`.

## The PR description

The owner reads it once, on a phone. Rewrite it (`gh pr edit --body`) so it's enough on its
own: the owner's lines, a row each with your verdict, then the judge's block (the verdict and a
line per score), then the answer to
the piece's question in the scores with its control, the ledger lines you added,
QA's findings, the screenshots a page piece took, linked at the commit and not
the branch, the play link
`https://dontpanic345.github.io/sansfiat/b/<branch>/`, and last your verdict: merge, or don't
and why.

## Finishing

CI runs on every push to the PR. After your last push, wait for the CI run of that commit
(`gh run list --commit "$(git rev-parse HEAD)"`, then `gh run watch` on it), not the checks
of an earlier one. Finish `done` when it's green, with `"merge": true` in `result.json` if
your verdict is merge: the crew then merges the PR, and pieces waiting on this one start from
it. With `"merge": false`, the owner decides: a verdict that leaves the merge to the owner is
`"merge": false`, with the choice in the PR description. Prose in the summary is not a verdict.

The crew writes the steps table under the `Closes` line, your row included, after you finish:
leave it to the crew, in the description and in the evidence.
