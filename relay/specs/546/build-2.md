# build-2 (kiln): armies and combat

Read `spec.md`. build-1 left the hold vocabulary (`stage_facts.rs`), the stage's `zone`,
`settlements` and `claims`, and `ring-starves-an-army.json` as the pattern. Keep that shape; where
it doesn't hold, make the smallest fix that works and record it as a decision.

Write, in `engine/core/stage/`, with claims and holds word for word from issue #546: tests 3
`zones-meet-and-skirmish`, 4 `zone-blocks-a-march`, 5 `entrenched-camp-holds`, 7
`ringed-army-breaks-out` (built from 6's map), 8 `siege-and-fall`. Armies that meet are the same
size. No AI, no number changes. A test with no strict end holds what's true every turn and at the end.

Where a test shows the engine breaking a line `war.md` or `supply.md` already decides (prose or
Decided), fix the engine there (likely `units/fight.rs`, `units/camp.rs`, `units/line.rs`), add a
Rust test at the fault where one helps, and record a decision naming the line. Where the design is
silent, it's an `ask` idea and the test holds only what's settled.

If you changed engine code, sweep before and after into `relay/specs/546/sweep-build-2.md`. Add to
`relay/specs/546/retired.md` the combat Rust tests these cover (in `core/tests/` and `units/`), but
don't delete them: build-3 does. Done: `engine/check.sh` passes, every test holds.
