# #700 checks

Each owner line word for word, with what proves it. "The page script" is
`engine/www/play/stand.mjs` (in `www/play/all.mjs`, so CI runs it); "the stage tests" are
`engine/core/stage/army-wins-clans.json` and `nobody-wins-a-contested-clan.json` (in the Tests
screen and `core/tests/stage_list.rs`). The retro-map readings on the page and the sweep are
build-1's (`build-1.md`), into `relay/specs/700/page.md` and `relay/specs/700/sweep.md`.

## Goal

As a player, I win a clan by sending a warrior to stand on its home, and I can see on the page
and in the text view which civ each clan belongs to and when one more turn will make a freed clan
mine. The AI wins and defends clans the same way.

- **Step:** whole (built), build-1 (the retro map on the page).
- **Page:** `stand.mjs`: Move to… onto an unaligned clan's home, End turn: `game.inspect` gives the
  clan the led civ's, its panel's Civ names it, the feed says "Clan N joins Red: Red's army stands
  on its home". Move to… a rival's clan: after one turn its Civ reads "None · freed by Red" and its
  Next turn line "One more turn makes it yours"; after the second it is Red's. build-1 does the
  same with `live.mjs` on small 2, Red, beside the control (the same seed, no move).
- **Support:** the text-view game on small 2, Red (`game/textplayer.py`, `game/judge-s2.txt`): a
  player reading only the view copies "the clan in reach" move each turn and keeps four warriors
  home: 30.1% at +200 (rank 1) against 16.4% idle and 35.4% on the AI; motion: 53 clans changed
  hands against 34 on the AI. The view's "clans your armies can reach" lists each clan with its
  civ ("unaligned: your army freed it from Blue on turn T; your army stands on it: one more turn
  makes it yours"). The AI: `ai.md` (people in civs' clans 3608 on the seven maps at +200 against
  3240 on the base, where claims brought clans); `core/tests/planner.rs`.
- **Met:** the clan's civ changes on the turn the army ends on its home, and the panel and view say
  so; **not met:** the clan stays unaligned, or the panel shows no Next turn line.
- **build-1:** `page.md`. On small 2, Red's army won unaligned clan 10 on the page (feed, Civ Red,
  `state.civ` 453; Standing 12.9% → 14.0%). No rival clan came into Red's reach in 34 turns, so the
  freed state is read on `stand.mjs` (all ok). Control: 17.7% played against 15.7% with no order at 315.

## AC1

An army that ends its turn alone on an unaligned clan's home makes the clan its civ's.

- **Step:** whole. **Page:** `stand.mjs` ("one turn on U makes clan 12 Red's").
- **Support:** stage `army-wins-clans` (at 1: the clan at u is civ 0's, one ClanJoined);
  `core/tests/leaning.rs` `an_army_alone_on_an_unaligned_clans_home_makes_it_its_civs_…`.
- **Met:** `clanCiv u = 0` after turn 1.

## AC2

An army alone on a rival's clan makes it unaligned on the first turn and its own on the second.

- **Step:** whole. **Page:** `stand.mjs` (freed with `freed: {by, from, turn}`, then Red's).
- **Support:** stage `army-wins-clans` (at 2: v unaligned, one ClanFreed of civ 1 by civ 0; at 3:
  v civ 0's); `leaning.rs` `an_army_alone_on_a_rivals_clan_frees_it_the_first_turn_and_wins_it_the_second`.
- **Met:** unaligned after one turn, its own after two.

## AC3

An aligned clan stays its civ's after the army leaves.

- **Step:** whole. **Page:** `stand.mjs` ("clan 12 stays Red's after the army left").
- **Support:** stage `army-wins-clans` (u civ 0's at 2, 3 and the end with the army on v).

## AC4

Claiming land alone no longer makes a clan anyone's.

- **Step:** whole. **Page:** the text view's claim line ends "land makes no clan yours".
- **Support:** stage `nobody-wins-a-contested-clan` (the clan at e, under civ 0's claim, unaligned
  every turn); `leaning.rs` `a_home_on_a_civs_land_no_longer_makes_the_clan_that_civs_…`;
  `civs.rs` (founding's first claim makes no clan anyone's).

## AC5

A tile two civs' armies stand on, and a scout, align nobody.

- **Step:** whole. **Support:** stage `nobody-wins-a-contested-clan` (c, with both civs' armies,
  fought and unaligned every turn; d, with civ 0's scout, unaligned); `leaning.rs`
  `two_civs_armies_on_one_home_and_a_scout_align_nobody`.

## AC6

Standing counts aligned clans and units, not land.

- **Step:** whole. **Support:** `stats::standing` (no `land` part); `claim.rs`
  `raising_an_army_leaves_standing_as_it_was_and_an_unaligned_clan_on_the_land_counts_for_nobody`;
  the page's Standing tooltip.

## AC7

The rules are shown on one or two stage tests.

- **Step:** whole. **Page:** the Tests screen lists `army-wins-clans` and
  `nobody-wins-a-contested-clan` (core's verdict: held).

## D1

At the end of a turn, a civ's army on a clan's home tile, with no army of another civ on that tile, acts on every clan living there. An unaligned clan becomes that civ's. A rival's clan becomes unaligned. So winning a rival's clan takes two turns, either both turns in a row or with time between them. A clan of the army's own civ stays as it is. Only the army's own tile counts, not the rest of its zone. A scout aligns nobody.

- **Step:** whole: `leaning::stand`, the `stand` step after `claim`. **Support:** AC1, AC2, AC5;
  `leaning.rs` (two clans on one home both won; a tile beside wins nothing).

## D2

A clan stays aligned after the army leaves. It changes only when a rival's army stands on it, when it leans and joins as below, or when its civ falls.

- **Step:** whole. **Support:** AC3; `siege-and-fall` (a fallen capital's clans go unaligned, and
  the army standing on the capital wins its clan the same turn).

## D3

A clan whose home is on a civ's land is no longer that civ's because of it, and no longer changes civ with its tile. This replaces clans.md Decided 2 (#352) and war.md Decided 4.

- **Step:** whole (`leaning::land` gone; the ledger lines clans.md 7, war.md 15). **Support:** AC4;
  `leaning.rs` `a_clan_whose_home_tile_is_taken_keeps_its_civ`.

## D4

Leaning stays as clans.md Decided 3 has it. An unaligned clan leans by gifts and trade at a civ's market and joins the civ it leans to most, wherever its home is. That includes a clan an army just made unaligned.

- **Step:** whole. **Support:** `leaning.rs` (the gift and trade tests unchanged); a freed clan
  keeps no leaning, so it leans afresh (`an_army_alone_on_a_rivals_clan…`: `lean` doesn't take it
  back). Ledger clans.md 8.

## D5

Standing is the people of a civ's aligned clans and of its units, over the people of every clan and unit. Unaligned clans on a civ's land no longer count (the `land` part of `stats::standing_parts` goes). Units still count, so raising an army neither wins nor loses Standing (vision #101).

- **Step:** whole. **Support:** AC6 (`standing_parts` and `Parts` are gone; the judge's
  `on_land_200`, `clans_200` and `land_200` with them).

## D6

The AI and its planner (`units/ai.rs`) play by the new rule, and makes clever strategic decisions about which clans to take and which to defend.

- **Step:** whole: `units/ai_clans.rs` (which home: its own clan a rival stands on ×2, the
  unaligned ×1, a rival's ×0.5, over the steps plus one; no home another of its armies sees to;
  only where it outweighs the defenders), the step order in `direct` (a near capital, then clans,
  then a far capital), and up to two bands of one warrior. **Page:** the control in `stand.mjs`'s
  first draft showed it: the rival's AI raised a band and won the unaligned clan in two turns.
  **Support:** `ai.md`; build-1's sweep: the AI's Standing beside idle and the Reach player.

## D7

The page and the text view show each clan's civ. A rival's clan that a warrior made unaligned this turn shows that one more turn makes it yours. `game.inspect` gives a clan's civ, and the civ that made it unaligned.

- **Step:** whole. **Page:** `stand.mjs` (Civ, "None · freed by Red", Next turn; `game.inspect`
  `state.civ` and `state.freed`). **Support:** the text view's "clans your armies can reach" and
  the unaligned list's `whose` words; `sansfiat inspect` prints the same `freed`.
- **build-1:** `page.md` (clan 10's panel and inspect on small 2, `shots/clan-10-red.png`; the freed
  panel from `stand.mjs`, `shots/stand-freed.png`).

## D8

`sweep --judge` runs the Reach player as a fourth control. Each civ's row gives its Standing and place beside the AI's, idle's and the piece's.

- **Step:** whole (`script::Reach`, `cli/src/sweep_led.rs`), build-1 runs it. **Support:** the led
  games' rows read `Red 0.xxx #r … (AI 0.xxx #r, idle …, reach …)` and a `controls:` total line;
  build-1's `sweep.md`.
- **build-1:** `sweep.md`. Every led row reads planner, AI, idle and reach, followed by the `controls:` line
  (AI 0.1403, Reach 0.1110; the planner above them in 12 and 16 of 21). Health: panics 0, mismatches 0.
