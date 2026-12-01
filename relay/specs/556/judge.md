# #556 judge

No engine file changes (`git diff origin/main --stat -- engine` names only `engine/AGENTS.md`,
`engine/CLAUDE.md` and `engine/check.sh`'s file name), so no score the judge reads can move and
no sweep was run. Verdict: **not shown**. The piece's question (steps a week across both
vendors' windows against M5's ~70, with send-backs) is read by the M6 retro from the blocks, as
`control.md` says; the first live Codex run is the owner's §6.9 step 5.

Checked in the review: `node --test relay/*.test.mjs` 108 pass; `node relay/relay.mjs` exits 2;
`grep -n "claude\|codex" relay/*.mjs` outside tests and `usage*.mjs` finds only the role rule,
the Claude defaults in `balance.mjs` and `/relay vendor`'s help text.
