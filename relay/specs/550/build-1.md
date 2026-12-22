# #550 build-1 (ford): `clans.rs` splits

Herds are about to change how a clan reaps and values its land. `core/src/clans.rs` is 740 lines, so
that part moves to its own module first, with no rule changed.

Move out of `clans.rs` into a new `core/src/reap.rs` (`pub mod reap;` in `lib.rs`), with the same calculations and iteration order (adjust crate visibility and imports across the boundary): `walks`,
`Reaped`, `reap`, `reap_within`, `at_target`, `reckoned`, `worth`, `could_reap`, `value_at`, `value`,
`site_value`. `clans.rs` keeps the `Clan`, seeding, `nutrition`, the `harvest`, `eat` and `move` steps, growth and sites.

- Callers name the new path (`grep -rn "clans::" core cli web`); no re-exports.
- Give `reap.rs` a module doc: what a clan's labour on its tiles yields, and what land is worth to it.
- Name the file in `engine/AGENTS.md`'s `core/src/` row; the file stays under 8,192 bytes.
- No signature, number or `SAVE_VERSION` changes.

**Yours from `checks.md`:** D4, "`clans.rs` splits when herds touch it."

**Done:** the 21 digests are `relay/specs/550/digests-main.txt` byte for byte (from `engine/`, after
`cargo build --release`, `../relay/specs/549/digests.sh | diff - ../relay/specs/550/digests-main.txt`);
`engine/check.sh` passes. Commit as `#550 build-1: reap.rs out of clans.rs`.
