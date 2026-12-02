# #579 Probe: Codex builds, Claude reviews the piece

## What it delivers

`node relay/usage.mjs` prints one line per vendor in `VENDORS` (`vendors/index.mjs`), each from
that vendor's own `usage()`. Today it prints Claude's alone. The piece is a probe: its small
code change is the vehicle, and it passes when the PR merges with every step's vendor, model,
List $ and points filled in the steps table. That exercises Codex's sign-in and write-back, the
reader, the rollout's windows, List $ from `prices.json` and the board's Vendor, end to end.
The review's answer to the PR is that table, plus any step that fell back to another vendor and why.

## Shape and why

Henry Ford, one build, as the piece says. Everything is settled: the line and its test are
named below, and `VENDORS[v].usage()` already exists for both vendors with the same result shape
(`{ session, weekly, weeklyResetsAt, sessionResetsAt }`, see `vendors/index.mjs`). Nothing is
unsettled, so there is no Open item and no canvas.

## The scores, and the control

None of the game's scores moves: no engine code changes, and `Play:` is none. The probe's
measure is the steps table, read in the PR: each row has a vendor, a model, a List $ and
points. The control is a Claude-only piece's table (e.g. #556's), where Codex columns are
empty. No retro map is played.

## The change

`relay/usage.mjs`:

- Keep `parseUsage`, `oauthToken`, `probeInfo`, `readUsage` and their behaviour: `vendors/claude.mjs`
  and `usage-hook.mjs` import them.
- Add and export `usageLines(vendors)`: reads every vendor's `usage()` (all started together,
  results kept in the registry's order, a rejection never stopping the rest) and returns
  `{ lines, ok }`, where `ok` is the count read. A vendor's line is
  `<name>: <session>% of the 5-hour window, <weekly>% of the week (resets <ISO>)`, the same
  words the Claude line has today less the "from the … route" tail, which `claude.usage()`
  already logs. A vendor that throws prints `<name>: can't be read: <message>`.
- The entry point loads `./vendors/index.mjs` with a dynamic `import()` inside the entry block,
  not at the top: `vendors/claude.mjs` and `vendors/codex.mjs` import `usage.mjs`, and a static
  import back would be a cycle. `usageLines` takes the registry as an argument (defaulting
  to nothing; the entry passes `VENDORS`) so the test needs no import of the real vendors.
- Print each line to stdout in order; exit 1 only when `ok` is 0, with nothing printed to
  stderr beyond the lines themselves.
- Update the header comment: it now prints every vendor's windows.

`relay/README.md`: "prints the subscription's usage windows" becomes "prints each vendor's usage
windows, a line each".

`relay/usage.test.mjs`: add tests with fake vendors (`{ usage: async () => ({...}) }`): two vendors
both print in order with the right words; one that throws prints its reason and the other still
prints with `ok` 1; all throwing gives `ok` 0. No network, no CLI.

## Decisions

- The Claude line drops "from the <route> route": the route is `claude.usage()`'s log line, and
  a line per vendor says the vendor instead. The reader of the output sees the route in the log
  as the crew does.
- Vendors are read together, not one after another: the Claude probe route can take minutes and
  Codex's reading needs a sign-in; neither waits on the other.
- `codex.mjs`'s own entry block (its one-line probe) stays as it is; it is that module's.

## Left unsettled

Nothing.

## Measuring the probe (for the review)

Read the PR's steps table: every row's vendor, model, List $ and points are filled, and the
review's verdict says which steps ran on Codex. Run `node --test relay/usage.test.mjs`. Run
`node relay/usage.mjs` once and say what it printed; in CI-like conditions a vendor with no
sign-in prints its reason line and Claude's still prints.
