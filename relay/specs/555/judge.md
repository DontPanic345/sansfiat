# #555 judge

Verdict: **same**. No engine file changes (`git diff origin/main --stat -- engine` is empty), so
`sweep --judge` on the branch is main's to the byte: no sweep was run. Standing, doubt, decisions,
motion and health are main's.

The review's own proof, on the branch at 829d44c against main at 9a10612:

- `moved.mjs` against main's relay.mjs: `197 statements, 13 files: moved byte for byte`, exit 0.
- An independent check not written by the piece: every non-comment, non-import line of main's
  relay.mjs, `export ` stripped and sorted, equals the same over the thirteen new files. The diff is
  empty.
- `node --test relay/*.test.mjs`: 60 of 60. The test bodies from `const resets` match main's.
- `node relay/relay.mjs` prints its usage and exits 2 (all twelve modules load).
- Largest modules: `steps.mjs` 459, `transitions.mjs` 455. `relay.test.mjs` is 735 (the stated exception).
- Files changed: only `relay/*.mjs`, `relay/README.md` and `relay/specs/555/`.
