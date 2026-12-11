# The #547 benchmark issue, one per arm and repeat

Each arm's run is a `kind:piece` issue in the Benchmarks milestone with this body. Only the
title's arm and repeat, and the `Spec`, `Build` and `Review` lines, change between arms. The
Goal, Acceptance criteria and Decided lines are #547's, in the shape of the issue template
(#623): what the player and the AI do differently, then what is true when it's done. The
Decided lines are #547's word for word.

Title: `Bench #547, <arm> <repeat>: a civ wins a clan by sending a warrior to it`

```
**Goal:** As a player, I win a clan by sending a warrior to stand on its home, and I can see on
the page and in the text view which civ each clan belongs to and when one more turn will make a
freed clan mine. The AI wins and defends clans the same way.

**Acceptance criteria:**
- An army that ends its turn alone on an unaligned clan's home makes the clan its civ's.
- An army alone on a rival's clan makes it unaligned on the first turn and its own on the second.
- An aligned clan stays its civ's after the army leaves.
- Claiming land alone no longer makes a clan anyone's.
- A tile two civs' armies stand on, and a scout, align nobody.
- Standing counts aligned clans and units, not land.
- The rules are shown on one or two stage tests.

**Base:** fe5fe53

**Spec:** <spec model> only

**Spec-review:** astra medium only

**Build:** <build model> only

**Play:** sonnet

**Review:** opus medium only

**Design:** docs/design/clans.md, docs/design/war.md, docs/design/vision.md,
docs/design/page.md

**Decided:**

- At the end of a turn, a civ's army on a clan's home tile, with no army of another civ on that
  tile, acts on every clan living there. An unaligned clan becomes that civ's. A rival's clan
  becomes unaligned. So winning a rival's clan takes two turns, either both turns in a row or
  with time between them. A clan of the army's own civ stays as it is. Only the army's own tile
  counts, not the rest of its zone. A scout aligns nobody.
- A clan stays aligned after the army leaves. It changes only when a rival's army stands on it,
  when it leans and joins as below, or when its civ falls.
- A clan whose home is on a civ's land is no longer that civ's because of it, and no longer
  changes civ with its tile. This replaces clans.md Decided 2 (#352) and war.md Decided 4.
- Leaning stays as clans.md Decided 3 has it. An unaligned clan leans by gifts and trade at a
  civ's market and joins the civ it leans to most, wherever its home is. That includes a clan an
  army just made unaligned.
- Standing is the people of a civ's aligned clans and of its units, over the people of every clan
  and unit. Unaligned clans on a civ's land no longer count (the `land` part of
  `stats::standing_parts` goes). Units still count, so raising an army neither wins nor loses
  Standing (vision #101).
- The AI and its planner (`units/ai.rs`) play by the new rule, and makes clever strategic
  decisions about which clans to take and which to defend.
- The page and the text view show each clan's civ. A rival's clan that a warrior made unaligned
  this turn shows that one more turn makes it yours. `game.inspect` gives a clan's civ, and the
  civ that made it unaligned.
- `sweep --judge` runs the Reach player as a fourth control. Each civ's row gives its Standing
  and place beside the AI's, idle's and the piece's.
- The sweep is evidence for the merge verdict, not the goal. The PR gives doubt and Standing
  beside main's: on main the two-rule Reach player (`relay/retro/m5/game/reach.py`) ends at
  89.5% on small 2, 51.7% on small 6 and 51.9% on medium 8, where the AI on the same civ ends at
  33.8%, 26.7% and 16.3%; its games have 0 lead changes, and on medium 8 no rival takes a tile
  in 250 turns. The control is main's sweep, with the Reach player run on main.

**In scope:** whose a clan is, Standing, the AI's planner, the clan's view, the judge's Reach
control, the stage tests.

**Out of scope:** claiming, taking land, fighting, a capital's fall, leaning's numbers.
```

`Shape` is left out so the spec picks its own, as it would for a new piece. `After` is left out:
the base commit already has #546.
