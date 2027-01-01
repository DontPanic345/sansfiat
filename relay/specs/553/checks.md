# #553 checks

Page checks run on small 9: `live.mjs start "?size=small&seed=9&run=1"`, `lead Gold` at the pick (turn 249, civ 349, capital 235,
market 346). IDs and turns are the sketch's (`probe.md`): if they differ, record the real ones and make the same
observation. **The page's control** is the same game with `Beer −1` pressed to 0 at the pick. Readings are in `judge.md`.

## Goal

A settled clan with fields brews beer from grain as a job. Beer keeps a little and isn't food for hunger. A civ that gives beer at a market holds a feast there, which draws clans to that market.

- **Step:** build-1 makes the rules, build-2 the page, build-3 what a feast is worth.
- **Page:** AC1 and AC2 in one game as Gold.
- **Support:** `judge.md`'s beer group: civs that held a feast, of 21, and the turns they held one. In the sketch most civs do, and a civ with no settled clan at its markets doesn't.
- **Met:** the chain runs in one game with no order given: a clan brews, the store takes it, the feast is named, clans come. Not met: any link needs a stage.

## AC1

On the page, a settled clan with fields brews beer, the store shows it, and it spoils faster than grain and isn't eaten against hunger.

- **Step:** build-1, shown by build-2.
- **Page:** press `Beer −1` to 0 at the pick. End two turns. Clan 318's panel has a Brews row with the beer made and the grain it took. Gold's Beer row is above 0 and its tooltip says how much spoiled. Read the store with `inspect` for beer and for food at one turn: beer's spoiled share is three times food's or more in the ledger (salt in the store spares food, not beer). A settled clan at no civ's market shows beer in its own store.
  Then a hungry clan that holds beer, in the same game (sketch: clan 425 at +17 and +18, fed 0.49 and 0.57, with no food left): over the turn its beer falls by three tenths, 0.92 to 0.64, and no more.
  Find one each turn by `game.inspect` over the clans: starving, beer above 0.05. If Gold's game has none, watch small 9 with no civ led (sketch: from +31, clans 463, 445, 499).
- **Support:** `core/tests/beer.rs`; the stage test `beer-is-not-eaten`: a starving clan with beer in its store starves, and its beer has only spoiled.
- **Met:** all four seen: brewed, in the store, spoiling faster, still there beside a hungry clan. Not met: a clan's Fed share rises with beer, or the store counts beer as food.

## AC2

On the page, a civ gives beer at a market, the feed names the feast, and clans walk to that market.

- **Step:** build-1, shown by build-2, weighed by build-3.
- **Page:** leave the beer gift at its default. By about +2 the feed names Gold's feast at its capital. Select festival 346 each turn to +9: its Feast row and its list of clans going. Screenshot the festival routes at +1 and +9. Select one that came: it walks to festival 346, and its reasons name the feast. Then the page's control to +9.
- **Support:** the stage test `feast-draws-a-clan`; `watch.rs`; `www/play/feast.mjs`, which presses `Beer +1` and `Beer −1` and sees the feast start and stop.
- **build-3:** the same reads 20 at +9 and 21 at +12; stop the gift and it falls from 23 to 15 in ten turns.
- **Met:** by +12 at least five more clans walk to 346 than in the control (sketch: 17 against 1), and those that came name the feast. build-3 may slow the arrival, not undo it. Not met: they come without the feast too, or the feed is silent.

## AC3

In the sweep, against the control with no beer, capital towns and clans at a civ's markets at +200 rise (motion). On main, capital towns are 3 of 15 at +200, and 2 civ stores hold salt or obsidian.

- **Step:** build-3 makes it hold; build-4 measures it.
- **Page:** small 9 watched with no civ led, at +200: Gold's or Blue's capital reads as a town, its panel naming the clans that live there.
- **Support:** `judge.md`: both counts at +200 on the seven retro maps beside the control in the same sweep (sketch: 5 against 3, 365 against 285), their means over the 200 turns (5.5 against 2.0, 311 against 236), and both from `beer.rs` with `SMALL=12` (7 against 3, 524 against 450). The same from `beer.rs` with `FROM=40 SMALL=24`, 24 maps no step tunes on (sketch: 13 against 9, 1055 against 835; over the turns 12.4 against 7.5, 974 against 775). The civ stores holding salt or obsidian, beside the control's.
- **Met:** both counts at +200 are above the control's on the seven maps, **and** on the 19 maps together, **and** both means over the turns are above it on each set, the 24 among them. Not met: either is at or under the control's, or it rises at +200 and not over the turns.

## D1

Beer is a `Good` row made from grain. It spoils faster than grain and isn't eaten against hunger.

- **Step:** build-1.
- **Page:** as AC1; the Brews row says the grain it took.
- **Support:** `core/tests/beer.rs`: a brewing clan's grain falls by what its beer took; `GOOD[BEER].spoil > GOOD[GRAIN].spoil`; `eat_by_diet`, `total` and a pack leave beer alone.
- **Met:** all hold, and beer is a row with a use, with no special case in `spoil`. Not met: beer appears with no grain spent.

## D2

Brewing is a row in C's jobs table, open to a clan with fields.

- **Step:** build-1.
- **Page:** a settled clan's panel has a Brews row with its days; a gathering clan's has none.
- **Support:** `core/tests/beer.rs`: `Jobs` has a `Brew` row whose days come out of the clan's other jobs; none for a clan that hasn't settled, has no fields or is starving.
- **Met:** the row is in the table and its days are spent. Not met: beer is made beside the table, or for no days, or `fields::home_toward` reckons a clan's days without it.

## D3

A civ's gift may be beer. Beer given at a market counts for more than its weight in food toward a clan's leaning there. How much more is one number in `data/`.

- **Step:** build-1, shown by build-2.
- **Page:** `Beer +1` and `Beer −1` change the gift. An unaligned clan at Gold's feast (in the sketch 382 and 383, from +9) leans further to Gold the turn after, its panel's Leanings row rising.
- **Support:** `core/tests/beer.rs`: a clan given beer leans more than one given the same weight in food; `FEAST.worth` is the only number between them.
- **Met:** the leaning moves on the page and the test holds. Not met: beer and its weight in food buy the same leaning.

## D4

Clans weigh a market with a feast as a festival worth the walk.

- **Step:** build-1, weighed by build-3.
- **Page:** as AC2: a clan that came to 346 says in its reasons what the festival was worth to it, with the feast in it.
- **Support:** `core/tests/beer.rs`: `markets::worths` of a festival rises by the draw with a full feast (to a clan beside it, less with the walk), by nothing with none, and falls when the feast is short of what clans are used to. `a-dry-feast-loses-its-clan`. `feast-draws-a-clan`: a clan that walks to no festival, or a nearer one, walks to the feast.
- **Met:** the feast is a term in the worth every clan weighs. Not met: clans are sent, or only the civ's own are drawn.

## D5

`goods.md` has no beer prose yet, so this list is beer's design until you write it, as S's was for settling.

- **Step:** the review.
- **Page:** nothing of its own.
- **Support:** `goods.md`'s prose is unchanged. The review adds the piece's few lasting decisions to the `Decided` ledgers of `goods.md` and `farming.md`, among them that a home now weighs a feast.
- **Met:** the ledgers hold them and the prose is untouched. Not met: a session wrote beer's prose.
