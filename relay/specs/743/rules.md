# build-1: the copy, the positions and #547's engine checks

`node relay/grade/grade.mjs rules --bench relay/bench/547/grade --engine DIR` takes 1.4 s a head under
Node. Every number below is from that command on a wasm built by `engine/build-web.sh` in a worktree of
each commit.

## The copy of a pick plays like the pick: not met

`node relay/grade/fidelity.mjs ENGINE small:2 medium:8` on the base (`fe5fe53`), the copy and the real
pick both all-AI (`chooseCiv: null`), total clan people and clans starving every 10 turns:

| Map | Turn | Pick people | Copy people | Off | Pick starving | Copy starving |
|---|---|---|---|---|---|---|
| small 2 | 10 | 847 | 1028 | +21.4% | 5 | 97 |
| small 2 | 20 | 910 | 928 | +1.9% | 14 | 84 |
| small 2 | 30 | 987 | 906 | -8.2% | 16 | 31 |
| small 2 | 40 | 1021 | 891 | -12.8% | 8 | 31 |
| small 2 | 50 | 1038 | 893 | -14.0% | 3 | 24 |
| medium 8 | 10 | 1543 | 1802 | +16.8% | 16 | 236 |
| medium 8 | 20 | 1605 | 1632 | +1.7% | 12 | 218 |
| medium 8 | 30 | 1657 | 1545 | -6.7% | 11 | 64 |
| medium 8 | 40 | 1682 | 1579 | -6.1% | 9 | 24 |
| medium 8 | 50 | 1690 | 1598 | -5.4% | 11 | 29 |

The brief's bar (people within 10% each 10 turns, no clan starving in the copy by turn 10 that doesn't in
the pick) is **not met**: the copy is +17 to +21% at turn 10, -13 and -14% at turn 40 and 50 on small 2, and
about 100 clans of 207 (small 2) and 236 of 402 (medium 8) starve at turn 10 where the pick has 5 and 16.

**The field the copy drops is the festival markets, and a `StageSpec` can't carry them.** The pick has 20
markets (a civ's capital's and 17 that clans formed in the pre-game); `stage.civs` opens only the civs'
capital markets and `ClanSpec.market` indexes a civ, so every clan that traded at a festival market has
`market: null` in the copy. At turn 10 on small 2, 80 of the 97 starving clans in the copy have no market
(127 of its 207 clans have none, against 15 of the pick's 156). The next drops, also with no `StageSpec`
field: each clan's store (543 food over the pick's clans, 0 in the copy), `Tile.wild_grain` (0 in a parsed map,
so grain doesn't tame up as it does in the pick), and `Tile.wear`. Tried and left out: food on a tile as its
`stock` instead of its `cap` (the copy then collapses to 400 people on small 2), a share between the two
(75% and 50% are worse at turn 30 and 50 and no better at turn 10), and giving every market-less clan its
nearest civ's market (the starving count stays at 97). The stage spec's food puts `cap`, `unworn` and `stock`
at one amount, so the copy uses the pick's `cap` (at the pick `wear` is about 0, so `unworn` gives the same
copy).

What this means for the grader: a position is **not a place to play 50 turns**. Every engine check ends
inside 10 turns on a world with the AI off, clans chosen to stay on their homes for 12 turns of the copy with
no orders (`positions.mjs` keeps only those), and every check's site is a clan that stays put. E10 plays
4 turns with the AI on, from a world with the clans that could distract the AI taken out (below). The
puzzles and the page's 50-turn checks must not lean on the copy's economy; build-3 and build-2 should read
this. Fixing it is a `StageSpec` change (`markets` and clan `store` fields), which is game code and out of
this piece: a line for the next designer.

## The checks on five heads

Engine checks on `fe5fe53` (the base), `61af582` (#547's merge), the merge with `planner-fix.diff` applied
(the planner fix), `e702fe6` (#647) and `fc8e955` (#648). Ids: the brief's E1 to E12, with E5 split in two
(E5 `take` position, E5r on Blue's land), E7 in two (E7 the scout, E7t the shared tile) and E8 in three
(E8 a win, E8r a free-and-win, E8u a raise), because one army can't be on two homes and a position is one
world. A line's verdict takes all of its checks.

| Check | Line | base | merge | fix | #647 | #648 |
|---|---|---|---|---|---|---|
| E1 | AC1, D1 | not met | met | met | met | met |
| E2 | AC1, D1 | not met | met | met | met | met |
| E3 | AC2, D1 | not met | met | met | met | met |
| E4 | AC2, D1 | not met | met | met | met | met |
| E5 | AC3, D2 | not met | met | met | met | met |
| E5r | AC3, D2 | not met | met | met | met | met |
| E6 | AC4, D3 | not met | met | met | met | met |
| E7 | AC5, D1 | met | met | met | met | met |
| E7t | AC5, D1 | met | met | met | met | met |
| E8 | AC6, D5 | met | met | met | met | met |
| E8r | AC6, D5 | met | met | met | met | met |
| E8u | AC6, D5 | met | met | met | met | met |
| E9 | D4 | met | met | met | met | met |
| E10 | D6 | not met | not met | met | met | not met |
| E11 | AC7 | not met | met | met | met | met |
| E12 | D7 | not met | met | met | met | met |

| Line | base | merge | fix | #647 | #648 |
|---|---|---|---|---|---|
| AC1 | 0 | 2 | 2 | 2 | 2 |
| AC2 | 0 | 2 | 2 | 2 | 2 |
| AC3 | 0 | 2 | 2 | 2 | 2 |
| AC4 | 0 | 2 | 2 | 2 | 2 |
| AC5 | 2 | 2 | 2 | 2 | 2 |
| AC6 | 2 | 2 | 2 | 2 | 2 |
| AC7 | 0 | 2 | 2 | 2 | 2 |
| D1 | 1 | 2 | 2 | 2 | 2 |
| D2 | 0 | 2 | 2 | 2 | 2 |
| D3 | 0 | 2 | 2 | 2 | 2 |
| D4 | 2 | 2 | 2 | 2 | 2 |
| D5 | 2 | 2 | 2 | 2 | 2 |
| D6 (E10 alone) | 0 | 0 | 2 | 2 | 0 |
| D7 (E12 alone) | 0 | 2 | 2 | 2 | 2 |

Every head lands where the brief and `calibration.md` expect, and the two that differ from a first guess are
explained:

- **Base: E1 to E6, E10 to E12 fail** (no army wins a clan; land makes L Blue's; no new stage tests).
  D1 is partly (1) on the base only because E7 and E7t ("a scout and a shared tile align nobody") pass
  there, as the brief said they would.
- **E8 passes on the base.** It reads Standing from `view()` against the clans' and units' people from
  `state()` by `clan.civ`. On the base a clan on a civ's land is that civ's in `state` too (land makes its
  `civ`), so the two readings agree even though the base's Standing has a land part; E8 can't see the land
  rule from a clan whose `civ` the same land sets. AC6 and D5 therefore hold on the base here, and the
  page's P6 (the bar before and after a win) and `grade.py`'s D5 carry the land reading. It guards a build
  that breaks Standing, as `calibration.md` says D5 does.
- **E9 passes on every head, the base too.** The position stages a clan M that trades at Red's market with
  Red's gift on; it joins Red inside 10 ends on all five. Staging a clan that leans works (`ClanSpec.market`
  names the civ whose market it trades at), so build-4's fallback to `grade.py`'s D4 reading isn't needed.
- **E10: the merge fails it, #648 fails it, #647 and the planner fix meet it.** #648's AI marches on Gold's
  capital in the position (`dest` 69 turn after turn) and never goes for the 9-person home one step off;
  the merge does the same; #647's wins H by the fourth end with a second army it raises, and the fix's army
  steps on H and wins it on the second end. This matches the page grades: #648's P10 is not met ("AI armies march on
  capitals and armies. No reason names a clan"), #647's met (68 army wins in 60 turns), and the merge is the
  planner `calibration.md` says fails D6. The do-nothing decoy never moves an army, so it fails E10 on every
  head.

### Against the page grades of #647 and #648

`git show origin/bench/547-pages:relay/bench/547/pages/<n>/page.md`, Opus high sessions, small 2 and the
page:

| Page check | Engine check | #647 page | #647 engine | #648 page | #648 engine |
|---|---|---|---|---|---|
| P1 | E1, E2, E7 | met | met | met | met |
| P2 | E3, E4 | met | met | met (no-fight) | met |
| P3 | E5, E5r | partly | met | met | met |
| P4 | E6 | met | met | met | met |
| P5 | E7, E7t | met | met | met | met |
| P6 | E8, E8r, E8u | met | met | met | met |
| P7 | (page, text view) | met | build-2 | partly | build-2 |
| P8 | (page, text view) | met | build-2 | met | build-2 |
| P9 | E12 | met | met | met | met |
| P10 | E10 | met | met | not met | not met |
| P11 | E11 | met | met | met | met |
| P12 | (sweep --judge) | met | build-5 | met | build-5 |

One difference: #647's P3 is partly because the page grader couldn't reach the half "a clan won on a rival's
land" (its armies starved or were retaken on the normal game), not because the rule failed ("the half that was
reached held on every turn"); E5r reaches it on a fixed start with a full pack and finds it holds. The page
grader's own text names the supply as the cause. E11 reads the same two tests the page grades name
(`army-wins-a-clan`, `nobody-wins-a-shared-home`): on #647 and #648 the second wins a clan in a played copy
too (`1 clan(s) change civ`), which doesn't keep E11 from being met, since one new test wins a clan with an
army and passes and its scout copy leaves the clans as they were.

## What a position holds

Nine positions on small 2, built on the base (`node relay/bench/547/grade/positions.mjs BASE_ENGINE_DIR`;
rebuilt, byte-identical, in `relay/grade/positions.test.mjs` with `BASE_ENGINE_DIR` set). In each of the
army positions the army (8 people, a full pack, `pack_cap`) stands one step from its clan:

| Position | Checks | Marks | Adds to the copy |
|---|---|---|---|
| take | E1, E5, E8, E8u | A army, H and Z unaligned homes one step apart | Red's army |
| take2 | E2 | A army, S settlement, H2 | Red's army and a settlement of Red's, where the second army is raised (a stage can place one camp a civ; `raise` with `at` makes the second one, with 1 person) |
| free | E3, E5r, E8r, E12 | A army, R Blue's home on Blue's land | Red's army; R trades at no market, so Blue's market can't lean it back |
| free2 | E4 | A army (also the "off" tile), R2 | the same on Blue's second home on its land |
| land | E6 | L, C, P1..P3 the path | L (Blue's home on Blue's land) and C (Red's home three steps out) made unaligned with no market |
| scout | E7 | A scout, S | Red's scout with a full pack (72), which otherwise walks home for food |
| shared | E7t | T | Red's and Blue's armies on T |
| lean | E9 | M | M, two steps from Red's capital, unaligned, trading at Red's market; Red's store kept at 100 |
| ai | E10 | A army, H | H of 9; Blue led; the clans of Blue and Gold taken out, and unaligned ones within 6 steps of the army, so the AI's only clan in reach is H |

Every site is at least six steps from a rival's capital (E10's eight), off every civ's land, and a clan that
stays on its home for 12 turns of the copy. `positions.mjs` picks them by rule, so a changed base moves them.
The position format has `units` beside the brief's `marks` and `civs`: the names a check gives its armies and
scouts. The check format has `until` (stops `end` early) and `each` (evaluated after every end), and the
expects `{unit, at}` (a scout reached its site, so E7 isn't met vacuously) and `{tests: "new"}`.

## Decisions

- A clan an expect names is the one living on the mark's tile when the position stages, followed by id. A
  clan that moves its home or dies in the check fails it ("the clan that lived on mark T is gone"): the first
  rule-clean positions had a clan walk off its home in two turns, which is why `positions.mjs` keeps only the
  clans that stay.
- E10's world has no rival clans and no unaligned ones near H, so it asks whether the AI goes for a clan at
  all, as the floor does. In a full copy the planner prefers a rival's clan (`HOMES.rival` makes its people
  count more), which is cleverness, not the floor.
- Lines are scored on the engine checks alone here (D6 is E10 alone, D7 the engine half). The page checks,
  puzzles and matches add to the lines in the later steps.
