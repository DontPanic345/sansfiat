# The #547 benchmark: judging the AI's decisions

**Replaced:** the `grade` workflow's puzzles and matches read the AI's decisions by script (`relay/grade/README.md`); no session judges moments.


The owner's line asks for an AI that makes clever strategic decisions about clans, and leaves
"clever" open on purpose. Two measures read it. `grade.py`'s D7 plays each seat of each map
with the arm's AI and with a scripted player that takes the nearest clan and never defends
one, and asks whether the arm's own choices do better. This file is the other: a judge rates
the AI's moves at moments where it had a real choice.

## Making the moments

On each arm's head, `grade.py ENGINE_DIR --moments --out DIR` plays small 2 and medium 8, all
on the AI, and picks six moments a map by fixed rules (`pick_moments` says which): two where an
army changed its goal with two or more clans in reach, two where a rival army stood on one of
its civ's clans, two where a rival army neared its civ's capital with no army at home. Each
moment gives what the army could choose, what it did, the reasons it gave in its panel, and
what followed in the next ten turns. `moments.json` names no arm.

Before judging, the grader copies every head's `moments.json` to `blind/<code>.json` under a
code drawn at random, and keeps the key apart. One judge session reads one code's file at a
time, never the key, and never the arms' branches, specs or PRs.

## The judge

A Claude Code session, Opus high, with this file and one code's `moments.json`. For each
moment it writes:

- **rating:** good, defensible or poor;
- **better move:** the move it would have made instead, or none when the AI's was best;
- **why:** one or two sentences that name the facts in the moment it weighed.

It rates the decision on what the army could see at that turn. What followed is a check on its
reading, not the grade: a good move can still fail to a stronger rival, and a poor one can get
lucky.

## What a good decision looks like

These are what the design asks of an AI that plays clans well (`docs/design/clans.md`,
`docs/design/war.md`). A move that serves one of them at a reasonable cost is good; one that
serves none, or gives up much more than it gains, is poor; a fair trade between two is
defensible.

- **It goes for clans worth having.** More people, nearer, unguarded, and close enough to its
  civ to hold, before a far or a small one. Marching past several open clans for a far goal
  needs a reason the moment shows.
- **It finishes what it starts.** An army that frees a rival's clan stays the turn that wins it,
  unless something nearer and graver calls it away.
- **It keeps what it has.** A rival army on one of its civ's clans is answered when an army is
  near enough and strong enough, and the clan is worth it; a lost cause is let go.
- **It doesn't leave its capital open.** With a rival army close and none at home, an army comes
  back or stays, unless it is about to win more than the capital risks.
- **It fights only to gain.** It doesn't walk into a stronger army, and doesn't march on a
  capital while open clans sit in reach, unless it outweighs the capital and the march is short.
- **Its reasons match its moves.** The reasons it gave say what it did and why. A move with no
  reason, or a reason the move contradicts, counts against it.

## The score

Per head: good counts 1, defensible 0.5, poor 0, over its twelve moments, so 0 to 1. The
results table gives the score beside D7's readings. Neither has a pass mark: they rank the
arms on the owner's open line, beside the AI line's floor (D6 and P10), which says only whether
the AI wins and defends clans at all.

## The prompt

> You are judging the decisions an AI made in a strategy game. Read
> `relay/bench/547/judge-moments.md`, then `blind/<code>.json`. Each entry is one moment: an
> army, what it could choose, what it did, the reasons it gave and what followed. Tiles are
> indices and distances are in steps. For each moment, in the file's order, write a JSON line:
> `{"turn": T, "map": M, "army": A, "rating": "good|defensible|poor", "better": "…", "why": "…"}`.
> Judge each moment on what the army could see then, by the file's guide. Don't open any other
> file in `relay/bench/547/` or any branch. Write the lines to `blind/<code>.ratings.jsonl`.
