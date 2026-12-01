# #556 build-4 (kiln): the words

Read `relay/specs/556/spec.md`, `docs/proposals/m6-relay.md` §6.2 to §6.7, the earlier steps'
summaries and decisions, `relay/specs/556/notes.md` and `balance.md`, and `relay/vendors/`,
`relay/balance.mjs` as they stand. You describe what builds 1 to 3 built: where their summaries
say a rule differs from §6, the code is what you describe. Change no `.mjs` but `prompt.mjs`'s
window line, and no test but that line's.

Write as the repo writes (`CLAUDE.md`, "Write plainly"): present tense, what is, short.

## What you change

1. **`AGENTS.md`.** `git mv CLAUDE.md AGENTS.md` and `git mv engine/CLAUDE.md engine/AGENTS.md`,
   then write `CLAUDE.md` and `engine/CLAUDE.md` as the one line `@AGENTS.md`. In the moved texts
   and wherever else the repo points at `engine/CLAUDE.md` as the map (`AGENTS.md`'s table,
   `docs/architecture.md` line 3, `relay/prompts/spec.md`'s size line, `relay/prompts/retro.md`'s
   architecture angle), point at `engine/AGENTS.md`. `engine/check.sh` checks the 8 KB budget on
   `AGENTS.md`. `grep -rn "CLAUDE.md" --include=*.md --include=*.sh --include=*.mjs . | grep -v
   "relay/specs\|relay/retro\|docs/proposals\|relay/runs"` then finds only the two one-line
   files' names, if anything. Run `engine/check.sh` once, since it changed.
2. **`relay/prompts/session.md`.** "agreed with Claude" becomes "agreed with the owner's
   assistant" or the like, naming no vendor. The runner's usage bullet says the top of the prompt
   gives the windows as the session starts and how it hears them again, and keeps "At 85% stop:
   commit, push, write `result.json` and end." No other line changes. Read the other prompts
   (`relay/prompts/*.md`, `relay/players/*.md`) for any line that names a vendor a session may
   not be; `whole.md`'s "The window" paragraph says the hook repeats them, so it gets the same
   change as `session.md`.
3. **`prompt.mjs`'s window line.** For a vendor with a hook, as now; for one without:
   "… as you start. No hook repeats them: the crew stops the session itself as the 5-hour window
   passes 85%, so commit and push as you go." Built from `vendor.hook`; its test covers both.
4. **`relay/prompts/spec.md`.** The ladder keeps its rungs and gains a sentence and a table: the
   designer picks the rung, the crew picks the vendor, and the step runs that vendor's model for
   the rung, with §6.5's table (both columns, the opus low row included) and "the M6 retro
   corrects the Codex column".
5. **`relay/prompts/retro.md`.** The `ladder` angle reads cost and verdicts per vendor and per
   part: each step's List $, minutes, points on its own vendor and the cross-review's verdict, the
   send-backs (`control.md`'s definition) per vendor, and whether the ladder's Codex column held.
   The `relay` angle reads the balance: each vendor's weekly share against its line, the steps
   that waited for the other vendor (`crossSince`, `sameVendor`), the Codex sign-in's
   write-backs and failures, and the throughput against `control.md`'s M5 figure.
6. **`relay/README.md`.** Its opening paragraph says sessions run on `claude -p` or `codex exec`.
   A new **Vendors** section after "What a session gets": the adapters in `relay/vendors/` and
   their shape in a few lines; how a session runs on each (the hook on Claude, the crew's own 85%
   stop on Codex, the rollout beside the transcript); the balance (pacing per vendor, the role
   rule for M6, most room and the tie, pins by `**Vendor:**` and `/relay vendor`); the
   cross-review (`**Review:** same`, the six hours, `sameVendor`); the sign-in, its refresh and
   write-back, what happens when it fails, and the two tokens. Then update **Pieces and steps**
   (the `Vendor` and `Review` lines in the field list), **Commands** (`/relay vendor`), **Spend**
   (list $ on one footing, points on each step's own vendor, the run log's two windows, the
   crew stops when no ready step has a vendor with room), **The board** (Vendor, Model's sol and
   astra, the Vendors view grouped by Vendor summing List $ and points), **Files** (the vendors'
   modules, `balance.mjs`) and **Running it** (`CODEX_AUTH_JSON`, `node relay/relay.mjs
   install`, the App's Environments write). Keep §6.8's guidance for the owner out of the README
   but for one line under Spend: read List $ to compare, the points for spend.

## Done

`node --test relay/*.test.mjs` passes, `engine/check.sh` passes, the grep in 1 is clean, and
`grep -n -i "claude" relay/prompts/*.md relay/players/*.md` finds no line that tells a session it
is Claude. Commit and push.
