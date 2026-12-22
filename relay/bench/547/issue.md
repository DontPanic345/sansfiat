# The #547 benchmark issues

Each run is a `kind:piece` issue in the Benchmarks milestone. The Goal, Acceptance criteria and
Decided lines are #547's, in the shape of the issue template (#623): what the player and the AI
do differently, then what is true when it's done. The Decided lines are #547's word for word,
less its last, which asked the review to put the sweep's doubt and Standing beside main's in the
PR: no run has a review, and the grader reads the judge's numbers itself. No run has a
spec-review, QA or a review: the fixed grader judges every build.

The runs differ only in the lines between `**Base:**` and `**Review:**`:

| Run | Title | Lines |
|---|---|---|
| Spec O | `Bench #547, spec Opus medium` | `**Spec:** opus medium only`, `**Build:** none` |
| Spec A | `Bench #547, spec Astra medium` | `**Spec:** astra medium only`, `**Build:** none` |
| Build | `Bench #547, <spec> spec, <builder> <effort> builds` | `**Spec:** from #<spec run>`, `**Build:** <sonnet or sol> <low, medium or high> only`, or `opus medium only` on Opus's spec |
| Whole | `Bench #547, whole <model> medium` | `**Whole:** <opus, astra, sonnet or sol> medium only`, `**Build:** <the same> medium only` |

A build run starts once its spec run has ended. A whole run that hands on to builds keeps them on
its own model by its `Build` line. The rubric draft is its own piece (`ask-astra.md`).

The body, here for a spec run:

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

**Spec:** opus medium only

**Spec-review:** none

**Build:** none

**QA:** none

**Review:** none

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

**In scope:** whose a clan is, Standing, the AI's planner, the clan's view, the judge's Reach
control, the stage tests.

**Out of scope:** claiming, taking land, fighting, a capital's fall, leaning's numbers.
```

`Shape` is left out so the spec picks its own, as it would for a new piece. `After` is left out:
the base commit already has #546.
