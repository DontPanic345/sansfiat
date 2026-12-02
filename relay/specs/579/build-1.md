# build-1: usage.mjs prints every vendor

Read `relay/specs/579/spec.md` first; it is the whole design. Do exactly this and no more.

1. `relay/usage.mjs`: add and export `usageLines(vendors)` as the spec describes. It starts
   every `vendors[name].usage()` together (`Promise.allSettled`), keeps the registry's order,
   and returns `{ lines, ok }`. A line: `<name>: <session>% of the 5-hour window, <weekly>% of
   the week (resets <weeklyResetsAt ISO>)`. A rejection gives `<name>: can't be read: <message>`.
   Build each line inside its vendor's own promise, so a formatting error is that vendor's
   reason. Keep every existing export unchanged.
   In the `process.argv[1]` entry block, load the registry with a `.then` chain:
   `import("./vendors/index.mjs").then(({ VENDORS }) => usageLines(VENDORS))`, print each line
   with `console.log`, `process.exit(1)` only when `ok` is 0, and `.catch` a load failure to
   `console.error` and exit 1. Don't write `await import(...)` there: it deadlocks (Node exits 13
   with no output). Update the file's header comment.
2. `relay/README.md` (the line near "node relay/usage.mjs prints the subscription's usage windows"):
   say it prints each vendor's usage windows, a line each.
3. `relay/usage.test.mjs`: add three tests with fake vendors, no network: both print in order
   with the right words; one throws and the other still prints, `ok` 1 and the reason line;
   all throw, `ok` 0.

Done: `node --test relay/*.test.mjs` passes (CI's command), and `node relay/usage.mjs` returns
within its timeout and prints a line per vendor, with the crew's log lines among them (a vendor
not signed in prints its reason; that is fine here). Exit 0 or 1 is fine; a silent exit 13 is the
top-level await and must be fixed.
Don't edit the vendors, pace or the board. Commit and push.
