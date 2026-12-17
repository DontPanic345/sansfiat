# Checks, #702

Each line of the piece word for word, with its check.

## Goal

> As a player, I win a clan by sending a warrior to stand on its home, and I can see on
> the page and in the text view which civ each clan belongs to and when one more turn will make a
> freed clan mine. The AI wins and defends clans the same way.

- **Step:** whole
- **Page:** `node www/play/align.mjs`: a staged game, End turn; clan unaligned then the led civ's, panel says one more turn makes it yours.
- **Support:** `play.md` (text-view game, Standing 12.9% to 16.4%); stage test `army-wins-a-clan`; AI joins by army in 450-turn games.
- **Met:** Panel/inspect/text view name the civ; the clan changes hands on the map and the feed ("Clan N joins Red: Red's army stood on its home").

## AC1

> An army that ends its turn alone on an unaligned clan's home makes the clan its civ's.

- **Step:** whole
- **Page:** align.mjs; `leaning::align`.
- **Support:** Stage `army-wins-a-clan` (clan x); `core/tests/leaning.rs` first test.
- **Met:** Clan's civ is the army's civ after End turn.

## AC2

> An army alone on a rival's clan makes it unaligned on the first turn and its own on the second.

- **Step:** whole
- **Page:** align.mjs: after the first End turn civ null, freedBy led civ; after the second, the led civ's.
- **Support:** Stage hold `count` (unaligned exactly once, then Red's); leaning test.
- **Met:** civ null then led civ.

## AC3

> An aligned clan stays its civ's after the army leaves.

- **Step:** whole
- **Page:** align.mjs / stage: army returns to its capital; clans stay.
- **Support:** Stage `army-wins-a-clan` end hold; leaning test.
- **Met:** civ unchanged after the army leaves.

## AC4

> Claiming land alone no longer makes a clan anyone's.

- **Step:** whole
- **Page:** Text view claim help says land alone makes no clan yours.
- **Support:** Stage `land-and-company-align-nobody` (claim over x, y: still unaligned); `claim.rs` test.
- **Met:** Clans on the claim stay unaligned.

## AC5

> A tile two civs' armies stand on, and a scout, align nobody.

- **Step:** whole
- **Page:** —
- **Support:** Stage `land-and-company-align-nobody` (two armies); Rust test `a_tile_two_civs_armies_stand_on_and_a_scout_align_nobody...` (scout).
- **Met:** Clan stays unaligned with both armies on it.

## AC6

> Standing counts aligned clans and units, not land.

- **Step:** whole
- **Page:** Standing in the bar / civ panel tooltip: "aligned clans".
- **Support:** `standing_counts_aligned_clans_and_units_not_land`; `stats::Parts` has no `land`.
- **Met:** An unaligned clan on a civ's land adds nothing.

## AC7

> The rules are shown on one or two stage tests.

- **Step:** whole
- **Page:** Tests screen lists both (`www/play/tests.mjs`).
- **Support:** `army-wins-a-clan`, `land-and-company-align-nobody` in `stage_test::LIST`.
- **Met:** Both held by core's verdict.

## D1

> At the end of a turn, a civ's army on a clan's home tile, with no army of another civ on that
> tile, acts on every clan living there. An unaligned clan becomes that civ's. A rival's clan
> becomes unaligned. So winning a rival's clan takes two turns, either both turns in a row or
> with time between them. A clan of the army's own civ stays as it is. Only the army's own tile
> counts, not the rest of its zone. A scout aligns nobody.

- **Step:** whole
- **Page:** align.mjs.
- **Support:** `align` iterates the army tiles only; Rust tests; stage tests.
- **Met:** As AC1/AC2/AC5.

## D2

> A clan stays aligned after the army leaves. It changes only when a rival's army stands on it,
> when it leans and joins as below, or when its civ falls.

- **Step:** whole
- **Page:** —
- **Support:** Leaning test; `civs::fall` unchanged. Decision: the leave-by-leaning rule stays for non-own clans (see summary).
- **Met:** Clan stays after the army goes.

## D3

> A clan whose home is on a civ's land is no longer that civ's because of it, and no longer
> changes civ with its tile. This replaces clans.md Decided 2 (#352) and war.md Decided 4.

- **Step:** whole
- **Page:** —
- **Support:** `leaning::land` removed; `claim::step` no longer calls it; Rust tests `civs.rs` (a clan on a first claim is not Blue's).
- **Met:** A taken tile moves no clan.

## D4

> Leaning stays as clans.md Decided 3 has it. An unaligned clan leans by gifts and trade at a
> civ's market and joins the civ it leans to most, wherever its home is. That includes a clan an
> army just made unaligned.

- **Step:** whole
- **Page:** —
- **Support:** `lean` unchanged for unaligned clans; leaning tests pass. `freed` cleared by `come`.
- **Met:** Clan 13 of the stage joins by gift when leaning, else by army.

## D5

> Standing is the people of a civ's aligned clans and of its units, over the people of every clan
> and unit. Unaligned clans on a civ's land no longer count (the `land` part of
> `stats::standing_parts` goes). Units still count, so raising an army neither wins nor loses
> Standing (vision #101).

- **Step:** whole
- **Page:** Standing bar.
- **Support:** `claim.rs` test `raising_an_army_leaves_standing_as_it_was...`; `Parts` has only `clans`.
- **Met:** Raising an army does not change Standing.

## D6

> The AI and its planner (`units/ai.rs`) play by the new rule, and makes clever strategic decisions about which clans to take and which to defend.

- **Step:** whole
- **Page:** —
- **Support:** `clan_target` (value by people, rivals' worth half again, nearer, avoiding rival armies); defence via the hold-the-land threat now counting own clans' homes. 450-turn runs: 21-51 joins by army, 21 clans freed on seed 2 (`play.md`).
- **Met:** AI armies stand on clan homes in the feed.

## D7

> The page and the text view show each clan's civ. A rival's clan that a warrior made unaligned
> this turn shows that one more turn makes it yours. `game.inspect` gives a clan's civ, and the
> civ that made it unaligned.

- **Step:** whole
- **Page:** align.mjs asserts panel text and `game.inspect('#id')` `civ` / `freedBy`.
- **Support:** Text view "clans not yours" in `play.md`.
- **Met:** Panel doing line carries the hint.

## D8

> `sweep --judge` runs the Reach player as a fourth control. Each civ's row gives its Standing
> and place beside the AI's, idle's and the piece's.

- **Step:** whole
- **Page:** —
- **Support:** `script::Reach`, `sweep_led.rs` prints `ai ...; idle ...; reach ...` beside the planner's run.
- **Met:** Row shows four standings with places.

