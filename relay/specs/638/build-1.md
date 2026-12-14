# #638 build-1 (easel): the rule

You build the rule that a clan is won by the army that stands on its home, Standing without land,
and the two stage tests. Later steps build the views (build-2), the judge (build-3) and the AI
(build-4) on what you leave. Read `relay/specs/638/spec.md` (The rule, Decisions) first: it is
settled, so build it as written. `engine/AGENTS.md` is the code's map.

## What to build

1. **`core/src/won.rs`**, the `win` step, added to `TURN` in `world.rs` right after `claim`.
   Exactly spec.md's The rule, 1: for each tile where camp armies of exactly one civ stand (by
   `u.home`, people above `EPS`, `u.camp().is_some()`; scouts never count), every clan whose `home`
   is that tile, in id order: unaligned joins (reuse `leaning::come` with a new `By::Army`, made
   `pub(crate)`); a rival's goes unaligned (`ClanFreed`, `freed = Some(civ)`, leanings and gifts
   cleared, `drawn = 0`, notes on the clan and both civs); the civ's own: nothing. Only in
   `Phase::Main`/over-and-playing (`w.phase.playing()`), only for a civ not `is_out()`.
2. **`Clan.freed: Option<u32>`** (`clans.rs`), cleared in `come`; daughters (`dividing.rs`) start
   `None`. Bump `SAVE_VERSION` and the pins in `cli/tests/save.rs` (the digest moves).
3. **Events** (`events.rs`): `EventKind::ClanFreed` (`civ` the freer, `other` the civ it left,
   `clan`, at the home) with its feed text "Clan N is freed from Blue by Red's army: one more turn
   makes it Red's", an alert for the civ it left; `By::Army` worded "won by {civ}'s army standing on
   its home". Remove `By::Land` once nothing emits it.
4. **The claim no longer joins**: remove `leaning::land` from `lean`, from `Order::Claim`'s apply
   (`orders.rs`), from `claim::step` (`claim.rs:182`) and from `settle.rs:300`. Founding keeps its
   join (spec D-3): keep that one call in `civs.rs`'s founding, with the function renamed for it
   (`leaning::founding_claim` or so) and its doc saying it runs only at founding. Update
   `leaning.rs`'s module doc and `lean`'s doc.
5. **Standing** (`stats.rs`): `Parts` loses `land`; `standing_parts` counts aligned clans and units
   only. Fix every reader so it compiles and says no land: `judge.rs`, `cli/src/sweep_text.rs`,
   `sweep_total.rs`, `game_judge.rs` if it reads it, `web/src/lib.rs` (`standing_land` goes; the
   page's Standing tooltip in `www/` that reads it loses the part).
6. **`inspect.rs`**: a clan's extra field that is the tile's civ is renamed `land`; the clan's own
   `civ` and `freed` come from its JSON.
7. **The outlook's claim part (b)** (`outlook.rs`) no longer brings a clan: leave it to build-2,
   which replaces it, but make sure nothing you leave claims a clan joins by a claim at runtime
   (its doc may be updated by build-2).
8. **Stage tests**, data in `core/stage/`, listed in `stage_test.rs`'s `LIST`:
   - `army-wins-a-clan`, claim "An army alone on a clan's home wins it: an unaligned clan at the end
     of the turn, a rival's in two turns, and it stays won after the army leaves; a claim over a
     clan's home wins nobody." Three clans with food on their tiles (the stages' capital clans
     starve on bare flats: `relay/specs/546/notes.md`): one unaligned, one Blue's, one unaligned
     under a tile Red claims. Red's army walks to the unaligned clan (Red's at the end of that
     turn), on to Blue's clan (unaligned with `freed` Red after one turn), steps off for a turn
     and back (still unaligned meanwhile, Red's the turn it is back), then leaves (still Red's
     three turns on). The claimed clan stays unaligned throughout.
   - `nobody-wins-a-shared-home`, claim "Two civs' armies on one clan's home, and a scout, win
     nobody." Red's and Blue's armies on an unaligned clan's home for two turns: unaligned. Red's
     scout on another clan's home: unaligned. Then a case where one side is beaten off the tile
     in the fight and the one left wins the clan that turn, if the fight's numbers make one in a
     few turns (else leave it out and say so).
   Add a fact to `stage_fact.rs` for a clan's `freed` (`clanFreed {at, civ}`) if the holds need it.
9. **Tests** (`core/tests/`): a `standing_parts` test (an unaligned clan on a civ's land adds
   nothing; raising a warrior leaves Standing unchanged); a rival taking a tile under a civ's clan
   leaves the clan the civ's; a freed clan with cleared leanings joins by gifts once its leaning
   reaches `LEANING.join`. Then fix every test, pin and page script the rule moves: the claim
   tests in `core/tests/claim.rs`, `leaning.rs`, `units.rs`, `exchange.rs`, `alerts.rs`,
   `cli/tests/judge.rs`, and any `www/play/*.mjs` or `www/check.mjs` case that won a clan by a
   claim. Where a test's point was "a claim brings a clan", turn it into "a claim brings no clan";
   where it used the claim to set up a civ's clan, set it up with an army or the stage's `civ`.
   Don't weaken a test to pass it; say in your summary each test you changed and why.

`check.sh` whole, once, before you finish.

## What later steps rely on

- `ClanFreed`, `By::Army`, `Clan.freed` and the `win` step as above: build-2 words them, build-3
  counts them, build-4 plays by them.
- `stats::Parts { clans }` only.

## The lines you own (from `checks.md`, word for word)

- AC1: An army that ends its turn alone on an unaligned clan's home makes the clan its civ's.
- AC2: An army alone on a rival's clan makes it unaligned on the first turn and its own on the second.
- AC3: An aligned clan stays its civ's after the army leaves.
- AC4: Claiming land alone no longer makes a clan anyone's.
- AC5: A tile two civs' armies stand on, and a scout, align nobody.
- AC6: Standing counts aligned clans and units, not land.
- AC7: The rules are shown on one or two stage tests.
- D1: At the end of a turn, a civ's army on a clan's home tile, with no army of another civ on that
  tile, acts on every clan living there. An unaligned clan becomes that civ's. A rival's clan
  becomes unaligned. So winning a rival's clan takes two turns, either both turns in a row or
  with time between them. A clan of the army's own civ stays as it is. Only the army's own tile
  counts, not the rest of its zone. A scout aligns nobody.
- D2: A clan stays aligned after the army leaves. It changes only when a rival's army stands on it,
  when it leans and joins as below, or when its civ falls.
- D3: A clan whose home is on a civ's land is no longer that civ's because of it, and no longer
  changes civ with its tile. This replaces clans.md Decided 2 (#352) and war.md Decided 4.
- D4: Leaning stays as clans.md Decided 3 has it. An unaligned clan leans by gifts and trade at a
  civ's market and joins the civ it leans to most, wherever its home is. That includes a clan an
  army just made unaligned.
- D5: Standing is the people of a civ's aligned clans and of its units, over the people of every clan
  and unit. Unaligned clans on a civ's land no longer count (the `land` part of
  `stats::standing_parts` goes). Units still count, so raising an army neither wins nor loses
  Standing (vision #101).

Their Support lines in `checks.md` that name build-1 are yours: the stage tests and core tests.

## Done

`check.sh` passes; the two stage tests hold; `grep -rn "By::Land\|leaning::land\|\.land\b" core/src
cli/src web/src` finds no clan-by-land or Standing-land use; Standing at the pick on small 2 is the
base's (Red 21.5%, Blue 21.2%, Gold 8.4%: `relay/specs/638/base.md`). Note in
`relay/specs/638/notes.md` anything build-2 to build-4 should know (a test you couldn't keep, a
digest pin's new value).
