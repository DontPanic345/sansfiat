# build-1: usage.mjs prints every vendor

Read `relay/specs/579/spec.md` first; it is the whole design. Do exactly this and no more.

1. `relay/usage.mjs`: add and export `usageLines(vendors)` as the spec describes. It starts
   every `vendors[name].usage()` together (`Promise.allSettled`), keeps the registry's order,
   and returns `{ lines, ok }`. A line: `<name>: <session>% of the 5-hour window, <weekly>% of
   the week (resets <weeklyResetsAt ISO>)`. A rejection gives `<name>: can't be read: <message>`.
   Keep every existing export unchanged. In the `process.argv[1]` entry block, `await import("./vendors/index.mjs")` (dynamic, to avoid the import cycle with
   the vendor modules), call `usageLines(VENDORS)`, print each line with `console.log`, and
   `process.exit(1)` only when `ok` is 0. Update the file's header comment.
2. `relay/README.md` (the line near "node relay/usage.mjs prints the subscription's usage windows"):
   say it prints each vendor's usage windows, a line each.
3. `relay/usage.test.mjs`: add three tests with fake vendors, no network: both print in order
   with the right words; one throws and the other still prints, `ok` 1 and the reason line;
   all throw, `ok` 0.

Done: `node --test relay/usage.test.mjs relay/vendors.test.mjs` passes, and `node relay/usage.mjs`
runs and prints a line per vendor (a vendor not signed in prints its reason; that is fine here).
Don't edit the vendors, pace or the board. Commit and push.
