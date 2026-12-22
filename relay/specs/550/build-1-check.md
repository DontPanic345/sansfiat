# #550 build-1 readings (ford: `clans.rs` splits)

Run from `engine/` after `cargo build --release`:

- `../relay/specs/549/digests.sh | diff - ../relay/specs/550/digests-main.txt`: no output, exit 0. All 21 digests match byte for byte.
- `engine/check.sh` (whole, after `cargo fmt --all`): exit 0, every stage passes.
- `wc -l core/src/clans.rs`: 530 (was 740; D4's bar is under 600).
- `wc -l core/src/reap.rs`: 222 lines, 9,535 bytes.
- `wc -c engine/AGENTS.md`: 7,503 (under the 8,192 budget `check.sh` holds).
- Module boundary, in source: `reap.rs` holds `walks`, `Reaped`, `reap`, `reap_within`, `at_target`, `reckoned`, `worth`, `could_reap`, `value_at`, `value`, `site_value`, moved as one contiguous block, unchanged. `clans.rs` keeps `Clan`, seeding, `nutrition`, `harvest`, `eat`, `adjust` (move), growth, sites. Callers name `reap::` (src and tests); no re-exports.
- Page watch (D4's Page line, medium 9 at turn 294) was not run. A refactor that moves no number is shown by the digests, which include medium 9 at turn 400 with every civ on the AI, the lead and the state digest.

Not met: nothing on D4. The 8 KB figure is read as `engine/AGENTS.md`'s budget; `reap.rs` itself is 9.5 KB.
