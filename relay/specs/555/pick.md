# #555 pick: B

## A on its own: good enough, narrowly

A maps the seams well (13 flat modules, acyclic order, `usage()` to pacing, prompt apart from the runner) and its
`moved.mjs` is a sound line-multiset check. But it hands two Haiku-low sessions a hand-cut of 2,000 lines by line
range, with "the build's call" wherever a range and its reader disagree, and nothing ran to find where they do. Its
proof can't see a missing import: ESM only fails when the line runs, and most of the side effects run in no test. B's
trial hit exactly that (`WHOLE_STOP` in `stopOf`) and `atLevel`'s cycle, which A's table leaves in `prompt.mjs`
(`pieces → prompt → pieces`, since `stepBody` reads it). Build-1's brief also drifts from the spec: it puts `withTable`
in `github.mjs`, below `pieces.mjs` that reads it, and starts `session.mjs`, which the spec's step list doesn't. A build
could carry it, with a decision or two and some luck on the untested paths.

## B on its own: good

B settled the plan by running it: `split.mjs` with `layout.json`/`heads.json` makes the move, and `moved.mjs` checks
every statement in exactly one file unchanged, nothing new but imports and comments, every used name declared or
imported, and no cycle. I re-ran it on a fresh worktree of `relay/555-spec-b` against main: 197 statements moved byte
for byte, 60 of 60 tests (55 in `relay.test.mjs`), test bodies identical to main's, `node relay/relay.mjs` prints usage
and exits 2. As a check not anchored on B's own, A's `moved.mjs` on B's output also passes: 0 code lines missing or
added (9 and 24 comment lines, the module heads). One Haiku-medium ford at 2 points is right for running one generator
and three hand edits. Its brief is complete (README table, the usage-hook comment, the four proofs into build-1.txt), and
`notes.md` hands the vendors piece the `ls-tree` without `-r` and the three Claude lines outside `session.mjs`.

## Extras: significant

B has the name-import check (A's proof would pass a build that breaks an untested side effect), the cycles found and
settled rather than left to a Haiku-low build, and a generator so nothing is retyped. Those change what a build could
get wrong in a refactor of the code every crew run loads.

## Landed

B, merged whole. Nothing in A beats it: A's extra content is the same seams by line range.
