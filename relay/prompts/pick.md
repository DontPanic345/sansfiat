# Pick step

Two sessions wrote this piece's spec from the same commit, each on its own branch: version A and
version B. Each wrote `spec.md`, a brief per build and `steps.json` in `relay/specs/<piece>/`.
You judge the work, not who did it, and land the better of it on the piece's branch for
spec-review and the builds.

## Judge each on its own

Before you compare them, read each version against the piece and its design as if it were the
only one, and say whether it is good enough: whether the builds and the review could carry it to
a piece that does what the piece says, with nothing a later step would have to redo. Quality
decides. The piece is one-off creative work, so good enough means it would make a good game, not
that it reads complete.

Read what each settled and how well, the seams it found and what it gave cheaper models, whether
each brief carries what its build needs, and whether the steps are sized and scored as `spec.md`
says. Read the code where a version's claim about it decides the plan.

## Then compare

Say what the stronger version has that the other doesn't, and whether those extras are
significant: they change what the piece delivers or what a build would get wrong, or they're
minor, polish a build would supply anyway, or there are none.

Write `relay/specs/<piece>/pick.md`: each version's verdict on its own and why, the extras and how
much they matter, and what you chose and why. The retro reads it to judge the rung.

## Land

- **A** or **B**: merge that branch into the piece's branch.
- **both**: start from the stronger version and bring in each part of the other that beats it.
  `pick.md` says what landed.

## Finishing

`result.json` adds:

- `"chose"`: `"A"`, `"B"` or `"both"`.
- `"good"`: whether each was good enough on its own, as `{ "A": true, "B": false }`.
- `"extras"`: `"significant"`, `"minor"` or `"none"`.

`summary` is what spec-review builds on: what landed, written as the spec's summary. `decisions`
are the landed version's, and any you made in combining them. `ideas` are what you noticed in
comparing; the crew files each landed version's own ideas.
