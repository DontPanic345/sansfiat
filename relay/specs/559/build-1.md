# Build 1 — Repair salt keeping and exact gifts, then shape the properties

Three commits in this order, so later steps can time and compare each: salt alone, then the JSON reader with the
page fixture, then the properties. Write the first two SHAs in `relay/specs/559/salt.md` as **salt-only** and
**repaired, old suite**. Each builds and passes its tests.

**Salt.** In `actors::spoil_keeping` the share of free salt used can round above one and leave a negative store
on all seven retro maps. Bound it: `let used = if free > 0.0 { kept / KEEPING.keeps / free } else { 0.0 }.min(1.0);`.
In that position the mutant inventory stays main's to the byte. Bump `SAVE_VERSION` from 38 to 39, with the
versions in `cli/tests/save.rs`, `core/tests/save.rs` and `www/check.mjs`. The five digest pins in `cli/tests/save.rs`
become the repaired ones in `salt.md`; check the CLI prints them.

**The reader.** `serde_json = { version = "1", features = ["float_roundtrip"] }` in `engine/Cargo.toml` covers core, CLI
and wasm. Without it a legal gift of 29.609109433276842 reloads one bit off and the save replays to another
digest (`check-replay.rs`). Test that value through a save and load in Rust, and in `www/check.mjs` through wasm
`Sim.act`, save and load.

**The fixture.** The repair moves small 2's opening, so refresh `www/play/win.mjs`. `salt.md` ("The existing page
checks on the repair") gives two encounters played in Chrome: from the pick at turn 287, capital 506, one warrior
to 291 wins clan 134 by turn 289; from a fresh pick, three warriors to 219 meet Blue's camp on clan 92's home by
turn 293. Keep every promise the script checks now: Raise and Move to… through the page, the clan won by army,
the defended clan still its civ's, `inspect`, and the panel's Civ. The other 32 page scripts pass on the repair as
they are. P (#552) owns the page fixtures after this piece.

**The properties.** Implement the five promises in engine/core/tests/properties.rs. Use a small seeded generator and existing helpers. Put shared case generation and accounting in core/tests/properties/support.rs if the test file would pass 600 lines. The cull relies on an explicit statement of what each property covers. Preserve the seed and attempted action prefix for any other engine failure.

1. No generated sequence panics. Draw legal orders deliberately from a led world with units, mix in bad IDs, off-map targets, wrong owners, phase errors and nonfinite or negative amounts. Include each order family a removed example relies on. Print the seed, size, turn and action prefix, including the attempted action on a panic.
2. Serialize a real save and load/replay it from config and logged actions. Compare digests after an intermediate prefix and at the end. Generate fractional gifts, and include 29.609109433276842. Keep the canonical world advancing through `act`. Manually running `TURN` misses the end-of-turn work and does not log actions.
3. Check food and people against independent sources, sinks and transfers. At sampled turn boundaries run the steps on a **clone** for observation. Include clan baskets after harvest and trade, clan stores elsewhere, civ and settlement stores, unit packs and stall food. Count tile stock when tracing food taken from land. A field measures days, lots give provenance shares, and harvest/take counters describe flows. Count actual people in clans and units once. Use the live goods definitions. Check exact transfers to floating-point precision. Account for permitted changes such as the founding endowment, meals, spoiling, growth, crowding, clan death, starvation and combat. For mixed steps use participants or source/sink amounts, so an extra person or an unbacked transfer can fail. A sign check alone cannot show a transfer balances. Keep a focused example where the property proves less.
4. Check each actual store component for finiteness and non-negativity after actions and observed steps. Use tolerance on sums where rounding accumulates. The store promise is strict: no tolerance, and no seed skipped. Include a store of 100 grain and 0.0035 salt, which goes negative on main, beside generated food-limited, salt-limited, empty and reserved stores.
5. Classify generated actions independently where the rules specify a refusal or acceptance. Then compare validate and act. A rejected action leaves the full world (including derived state and log) unchanged. An accepted action logs once, preserves the applicable invariants and has its promised effect. Agreement alone is circular because act calls validate. At game over EndTurn still works. Use a short Config.limit in a generated led case to reach the end.

The default run includes all sizes and takes under 30 seconds of wall time once built. PROPERTY_CASES gives a repeatable wide run on every map in engine::stage::RETRO; build it and try it on one map, and build-2 runs it on all seven. Bound progress to the pick. Record accepted and refused orders, phases and transfer cases exercised. Plant one meaningful break per property in a disposable worktree, show a failing seed/assertion then restore it. Make at least one break agree with validate while wrongly accepting an action. Write the accounting table, run times, coverage, breaks, and each candidate example with what the property actually replaces in `relay/specs/559/properties.md`. Run engine/check.sh once at the end.

Your lines of `checks.md`, to report met or not met:

> The properties, over random seeds, sizes and order sequences: no panic; a save replays to the same digest; food and people are neither made nor lost outside the rules; no store goes negative; `validate` refuses whatever `act` would break.
