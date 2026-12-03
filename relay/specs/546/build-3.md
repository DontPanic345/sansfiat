# build-3 (kiln): land, settlements, lines; retire; the Tests screen

Read `spec.md`. Keep build-1's vocabulary and stage shape; where it doesn't hold, make the smallest
fix that works and record it.

1. Write tests 9 `army-takes-and-cuts-a-claim`, 10 `settlement-founded-and-fed` (a signpost and
   clans walking there; `storeFood` rising, never past the cap) and 11 `line-finds-another-store`
   (a settlement as the second store; Blue's zone across Red's line, clear of Red's tile), claims and
   holds word for word from issue #546. Fix engine faults against a decided line as build-2's brief
   says (`war.md` Decided 3; `founding.md` Decided 8, 9; `supply.md` Decided 5), sweeping into
   `relay/specs/546/sweep-build-3.md` if engine code changed.
2. **Retire.** For every rule a stage test now shows whole, delete the Rust tests it covers (the
   ones build-2 listed, and for tests 1, 2, 6, 9, 10, 11). A test of a detail stays. Complete
   `relay/specs/546/retired.md`: each deleted test beside its stage test, and each kept one with why.
3. **The Tests screen.** `www/play/tests.mjs` and `www/check.mjs` check the eleven names in `LIST`'s
   order and play `scout-crosses-a-pass` through as today's script plays `scout-errand`; every test
   holds in `check.mjs`. Update `engine/AGENTS.md`'s `core/stage/` row.

Done: `engine/check.sh` and `node www/play/tests.mjs` pass.
