# #551 build-1: stages and proof

## Stage test

`animals-widen-a-line` (`engine/core/stage/`): five warriors on their capital, ten animals in its store, a tile six
steps out. Turn 1: the tile is past the army's ring. `Pack` on at turn 1: at turn 2 it is inside and the army holds
more than 4 animals. `Pack` off at turn 2: at turn 3 it is past it again and the army holds none. Holds.

## The control is main

`relay/specs/549/digests.sh`'s 21 digests (turn 400, AI, scripted lead, state), the maps at once: a build of this
step's parent (`4f3f2bf`, `digests-parent.txt`) against this build with `--no-pack` (`digests-off.txt`).
**Identical**, all 21 lines.

## In a game (text view, not the page: build-3's)

Medium 9 from the pick (turn 294), Red (590): raise two warriors, `pack` on, end turns on the capital. The army's row
reads pack animals 0.7 at +3 and 2.0 (one a person) from +7; its pack goes from 10.0 to 15.0 food; keeping 0.1 days
a turn. Its note: "took 0.7 pack animals from the store". On its capital the line has no walk, so it saves 0.0 days.

## Unit tests (`engine/core/tests/pack.rs`)

The line carries three times as much and the pack holds 1.5 times with a full train; a herding clan's festival takes
fewer walkers; `saves` is the line's days bare less with animals; keeping comes off the labour; animals conserved
through load, send back, disband, surrender and a fall; wear; a cut line moves nothing; off refuses and loads
nothing; the planner packs, and not when off.

## checks.md, build-1's share

- **Goal (animals carry):** the engine half is met (rule, order, AI's use on a line). Page half is build-3's; horsemen build-2's.
- **AC1:** met on a stage (`animals-widen-a-line`); the page is build-3's.
- **D1:** met: the line, the pack and the festival walk all read `pack::carries`.
- **D3:** met in the engine and the text view (`saves`, `keeping`); the page row is build-3's.

## Checks

`engine/check.sh` passes. Two fixtures followed the new game: `script.rs`'s coverage test (seed 4) and `win.mjs` (clan 60); see `notes.md`.
