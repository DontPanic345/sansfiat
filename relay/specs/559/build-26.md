# Build 26 — Close the floor, and count what the properties add

Join main's and the branch's records by identity and write `floor.md`:

- **Caught on main only.** This must end empty. For each, put back the test that caught it, or write a focused one, and check
  that identity through the worker with the `verify` suite on the corrected commit. Edit tests only. Recount after each fix.
- **Timeouts.** A timeout row that names a test is a catch, on either side. One that names none is unknown: rerun that
  identity through `verify` with the tests that caught it on the other side, or with the ones most likely to.
- **Held only by the digest pins.** List what main caught by a behaviour test and the branch catches only by
  `sansfiat::save`. That isn't a loss to the floor; it is a promise no test states, so list it and restore it where one line does.
- **What the properties add.** Main's survivors that `engine::properties` catches, by name, apart from those another branch
  test catches too. Check each against the "repaired, old suite" commit in `salt.md`, so the repair isn't
  credited to the properties.

Both suites run on different engines by a few rule lines, and the inventories match by name. If a name is absent on
one side, plant the same fault by hand and record it. Write the final SHA. Run `engine/check.sh` once if you changed an engine test.

Your line of `checks.md`:

> The floor is the mutants `main` catches outside `core/src/data/`: a changed number there is a retune, not a bug.
