# #782 notes

## spec → builders
- `units::turns` never returns on a path with a step nobody can take (a pass with no trail). Nothing calls it on one now; a route's turns come from `units::route_turns`.
- The sketch's whole test suite, before its last edits, failed only on the two herd tests that pin the old rule and the two save pins. The page scripts weren't run on it.
- The clearing now runs `market::clear` once a market, where a heavy visitor used to cost up to 13. Worth a `bench` beside #554's reading.
- `choose` doesn't foresee the levy, so a clan can pick a route, stay home and drop it. It loses no days.

## spec-review → build

Use reviewed.diff from clean main for the herd and trade work. The review in `spec-review.md` records why the first sketch's empty trips matter. The pack loader still needs the excess return in the brief. The route and gift save in #552 reads version 45. The fresh medium 8 route in the review runs on current main.
