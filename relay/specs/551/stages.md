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

# #551 build-2: stages and proof

## Stage test

`horsemen-outmarch-walkers` (`engine/core/stage/`): five warriors and five horsemen of one civ on its capital, each with
a pack of 25, switches off, both sent six steps over plains. After turn 1 the horsemen are there and the warriors aren't;
after turn 2 the horsemen's pack is under 8 and the warriors' over 8 (6.0 and 10.75). Holds.

## Unit tests (`engine/core/tests/horsemen.rs`)

Refused with animals in the store and no herding clan; refused with a herd under `spare`, with `Config.pack` off and with
a store short of the bigger pack; the mount leaves the biggest herd first, one rider a clan; a mixed army walks at a
warrior's pace; what is left after arriving is a day's labour; mounts and animals conserved through disband, surrender
and giving up; a horseman's ring is 1.5 times as tight; `keep` is one pack with one army and both with two.

## The control

build-1's off-digests (`digests-off.txt`) on small 2, small 9 and medium 9, AI, led and state, against this build with
`--no-pack`, every stack's third number (0 everywhere) cut from the hashed JSON by a temporary edit of `stats.rs`:
**identical**, all 9 lines. The save version is not in the hashed world.

## In a game (text view, not the page: build-3's)

- Medium 9, Red (590): at the pick (+0) horsemen are refused, "none of your clans keeps a herd". At +2 the raise is
  listed (pack 7.5, store 16.5); raised, the army is 1 horseman with a pack of 7.5.
- Small 9, civ 349: "no clan at that store's market has an animal to spare" from +1 to +17, warriors listed all along.

## checks.md, build-2's lines

- **AC2:** the page half is **not met** here (the page offers no horsemen until build-3). The rule and the text view
  refuse and raise as it asks, and the stage test shows a horseman marching further and eating more.
- **D2:** met: raised only from a herding clan's animals, a store of animals alone raises none, the mount leaves the
  clan's stock, a mixed army walks. The panel's pack turns is build-3's to show.

## Checks

Everything `engine/check.sh` runs passes (565 Rust tests, 34 page scripts). The whole script now takes just over ten
minutes on the runner, so it was run as two calls: all of it up to the atlas, then `www/play/all.mjs`.
