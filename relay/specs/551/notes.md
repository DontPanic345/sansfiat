# #551 notes

## spec → builders
- `led.rs` also needs build-1's `Config.pack`; build-2 isn't needed for it.
- `probe.diff` applies to `a116fd3`. Its off row equals main in every column of `probe.md`, checked by building the harness on main without it.
- `packs.rs` compiles only once build-1 and build-2 are in: it reads `Config.pack`, `beasts`, `stretch` and `Fighter::Horsemen`.
- The sketch counts a rival's `outweighs` on an empty capital as true whatever the army's size. That is main's rule, and why a lone rider takes one.
- "Catching a wild herd costs days" stays with the owner: the catch is the herd's rule, not carrying's.
