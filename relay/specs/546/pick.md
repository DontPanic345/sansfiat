# #546 pick

## Version A on its own: good enough

A ran probes on `main` before planning (`probes.md`, with the probe source). I checked the
findings the plan depends on against the code, and they hold:

- **The AI runs in stage tests today.** `Run::step` ends the turn through `TURN`, and that
  includes `units::ai`, which plans for every civ but the player's. So a staged rival gives
  orders the test never gave. A turns this off with `Config.ai` (decision 1), keeping it out
  of the digest so saves don't move. Without this, no army test on the stage is honest.
- **`Skirmish` fires only on the first turn a tile is contested** (`fight.rs:212`). So "a
  fight every turn" has to be read from `w.contested`. A adds the `fought` fact for this.
- **`fight::retreat` keeps the tile it fled in its zone** (`zone_of(to, territory)`). The
  army then bleeds out on that tile, which breaks `war.md` §3.3 and §3.5. A names the fix
  and gives it to build-2.
- One army can't hold all six tiles round a tile it doesn't stand on, whatever its size. So
  the ring and the siege close the remaining ways with sea or mountain, and no number
  changes. The staged clans starve, so surrender would find no clan. On open plains a march
  walks round a zone of five.

It reads the fresh-zone rule honestly. A zone spreads one ring a turn, so the issue's "deep
inside a large fresh zone" can't happen. A shows the held case as a pocket instead, and
records why. It gives the review the exact new line for Decided 13. The vocabulary covers
every hold the issue lists, including "whenever" (`any [not A, B]`). The briefs tell
Sonnet kilns where each test starts, which Rust tests are candidates to retire, how to tell
an engine fault from a map that doesn't play out, and what the Tests screen script must
show. The health control (`judge-main.json`) is already run, and the steps are scored with
their reasons.

## Version B on its own: not good enough

B's shape is sound, and its vocabulary and fresh-zone reading are close to A's. It ran
nothing, though, and three of the plan's premises are wrong or missing:

- It never turns the AI off. Every two-civ test would play with the AI's orders mixed in.
- It reads "a fight every turn" from `count` on events, which `Skirmish` can't give.
- It asks for a ring of one army round a tile, and a deep scout inside a fresh zone. The
  engine can give neither.

Each build would find these the hard way. The likeliest outcome is a wrong fix, or a number
changed to make a picture play out, which the issue forbids. B also leaves the retreat fault
for a build to stumble on.

## Extras: significant

A's extras change what the builds would get wrong: no-AI, `fought`, the ring and siege
maps, the pocket, the retreat fix and starved clans. B has one small idea A lacks. Its
`armyPeople {lt: "start"}` compares to an army's turn-0 people. A's tests can write the
staged number instead, since the stage sets it, so I left it for the clay to add if it
wants it.

## Chose: A

I merged `relay/546-spec-a` into `relay/546` (a fast-forward). Nothing from B is brought in.
