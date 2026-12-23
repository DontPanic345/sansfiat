# #552 build-1 (easel): the engine

You build what the page of build-2 and the games of build-3 stand on. Every rule is settled here; `spec.md` says why and
`probe.md` what main does. Work in `engine/`. Read `core/src/civs.rs` (`keep`, `gift_reach`, `levy`), `markets.rs`
(`trade`, `clear_at`), `leaning.rs` (`give`), `settle.rs` (`seat`, `store_mut`, `roots`), `units/forage.rs` (`supply`),
`units/scout.rs` (`fill`), `units/muster.rs`, `exchange.rs` (`pay`), `pack.rs` (`load`), `actors.rs` (`upkeep`),
`world.rs` (`alert_key`, `flag_alerts`), `outlook.rs`, `cli/src/view.rs`.

`civs.rs` and `markets.rs` are over 600 lines: the gift moves out of both into a new `core/src/gifts.rs`. The ledger is a
new `core/src/ledger.rs`. New view rows for stores go in a new `web/src/stores.rs`, since `web/src/lib.rs` is near 600.

## 1. Gifts (`gifts.rs`)

- **Where.** A civ gives at the market of its capital and of each settlement of its own. The gift's clans at a market are
  those there that aren't the civ's, a rival's included.
- **How much.** `Civ.gift` stays one number a turn, for the civ. Markets clear in id order. At each of the civ's
  markets the pool is `left x weight here / weight still to come`: `left` is the gift less what was given this turn,
  and a market's weight is the sum of `leaning::give`'s own weights over its clans (people, times `LEANING.starving` when
  starving). So a store that can't give passes its part on to the civ's later markets; what the last can't give stays
  unspent. No new number.
- **From what.** Each market's gift comes from the store there. `leaning::give` takes the store's tile in place of the
  civ's capital store.
- **Units first.** `held_back(w, civ, tile)` is what a store keeps from giving: what the units that draw on it will take this
  turn, and at the capital at least `civs::keep`. A unit's draw is, for an army whose `units::store_line` ends there, its
  pack's room and a turn's eating, at most what that line carries. A scout standing there draws what fills its pack to two turns' eating,
  as `scout_turn` does, or with an errand to `SCOUT.out` of its pack. Never hold back a scout's whole pack: it is 38 food, and
  on the eight maps that stopped nearly every gift an idle led civ gave. The capital posts to its market past the same amount.
- `Civ.given`, `gifted` and `posted` keep their meaning, summed over the civ's markets; `given` starts each `trade` step at 0.
- **`gift_reach(w, civ)`** counts the clans over all its markets. **`gift_places`** lists each: market, tile, clans there now,
  and food given there last turn (derived, `#[serde(skip)]`).
- **`gift_near(w, civ)`**: the market with a clan not the civ's, not one of the civ's own markets, fewest hex steps from any
  of its stores (`settle::roots`); ties to the lower market id. It gives the market, its tile, the store counted from, the
  steps and the number of those clans.
- The planner's `gift` (`units/ai.rs`) reads the clans over all its markets, by the same rule as now.
- With the control `Config.gifts` off nothing is given, as now.
- `relay/specs/552/probe/gift-prototype.diff` is these rules hacked into `markets.rs` to measure them (readings in `probe.md`): read it for
  what they touch, and write yours clean.

## 2. The ledger (`ledger.rs`)

For each store of each civ, a `Basket` of what each cause put in or took out: `levy`, `market` (net of the clearing),
`gift`, `armies`, `scouts`, `pay`, `raises` (packs and blades), `animals` (pack animals taken or sent back), `spoiled` (salt
used up keeping food included), `over` (lost to the cap). It is derived: `#[serde(skip)]` on `World`, never in a digest.
Orders given in a turn count in that turn: the running entry closes at the end of `end_turn` and the view reads the last
closed one. A store that is founded, taken or falls starts afresh.
**The invariant**: for every good and store, before + the entry = after. A place that changes a store and writes no entry
fails the test, so find them all: `grep -rn "store_mut" core/src`, and the direct `w.civs[..].store` writes in
`civs.rs`, `markets.rs`, `exchange.rs`.

## 3. Alerts (`world.rs`, `alert_key`), `me` the led civ

| Event | Alert when |
|---|---|
| CampHungry, WarriorsStarved, CampCutOff, LineCut, ScoutHungry, ScoutStarved, ClanFreed, Retreated | its civ is me |
| ScoutKilled, ClanLeft, ClaimTaken, SettlementTaken, ArmySurrendered, CapitalFell | its civ (the loser) is me |
| Skirmish | either side is me |
| ClanJoined | its civ is a rival and the clan's home is on my land (`claim::tile_civ`) |
| CapitalThreatened (build-3, `threat.rs`): rival armies two turns or less from my capital, stronger than what holds it | its civ is me |
| everything else, GameOver and PeopleLeft (build-3) included | never |

A trouble that goes on is still one alert, with one exception: a `WarriorsStarved` that leaves no army is an alert
whatever came the turn before, and its text says so: `Red's last warriors at (q, r) starve: army 750 is gone`.

## 4. Words

- `SettlementFounded`: `Clan 317, daughter of clan 59, founds Red's settlement at (3, 4)`; with no parent, without the middle
  clause.
- `settles` stays for `ClanSettled` alone. In the text view and the notes, `settle` as a verb for coming to live
  somewhere becomes `live` (`cli/src/view_land.rs`, `cli/src/view_orders.rs`, `settle.rs`'s refusals and `found`'s notes).
- `outlook::home_words`: when the clan named is starving or its `fed_ratio` is under 1, add `; it is fed 78%, so people may
  leave it`.

## 5. Raising

`units::raise_adds(w, civ, n, fighter, into, at)` returns the attack and defence the people raised would add, how many the
store's obsidian arms and how much of each figure that is. What they add is the army's strength after the raise less its strength
before (`might` times its people), since `armed` is a share of the whole army; obsidian's part is that less the same raise with none. It shares `arm`'s and `fight::might`'s own arithmetic, so it can't
drift. Obsidian arms warriors only.

## 6. What the views carry

In `Sim.view()`: a civ's `gift_places`, `gift_near` (null when the gift reaches someone) and `ledger`; a settlement's
`ledger`; an army's `attack` and `defence` (`fight::might` times its people, entrenchment left out of the defence and given
as now) and `pays` (`{market, wares}`, or `{none: reason}`: its line feeds it; the store it draws on holds no salt or
obsidian; no market in its reach trades what the store holds); a scout plan's `known` and `possible` gain `turns` from
`units::turns` at a walker's march. `Sim.raiseAdds(action)` gives `raise_adds` for a raise order's JSON.
In the text view (`cli/src/view.rs`): the gift line with each place, or the nearest market in the words of `checks.md` AC2; a
line for each store of what filled and spent it; the army's pay. `cli/tests/play.rs` bounds the view's lines at the pick.

## 7. Proof

- `core/tests/gifts.rs`, `core/tests/ledger.rs`, new cases in `alerts.rs`, `events.rs`, `goods.rs`, and the stage test
  `core/stage/gift-at-a-settlement.json` in `stage_test.rs`'s `LIST`. A test file runs in seconds.
- `gifts.md`: `probe/reach.rs` run with `ai` and `idle` on your build, beside `probe/reach.txt`. Its header says how; 30 s each.
  Remove it from `core/examples` afterwards.
- `judge.md`: one `sansfiat sweep --judge --json` on yours, compared by `sansfiat judge --compare` with main's, which is already in
  `relay/specs/551/review-sweep.json.gz` (unzip it to `/tmp`; its Standings match main's to the digit). It takes about 7 minutes: start it in the
  background once the rules are in and go on working. It is a report: give the old and new of every score that moved past its floor.
- The digests move, so `SAVE_VERSION` goes to 45 with its pins (`cli/tests/save.rs`, `www/check.mjs`).
- `www/play/feed.mjs`, `game.mjs`, `settle.mjs` and `www/check*.mjs` read the alerts and the founding line: update them.
- `engine/AGENTS.md` names the new modules and stays under 8 KB.
- `engine/check.sh` once before you finish. It passes ten minutes: run it in the background.

Done is: every item above in, the tests green, and `gifts.md` and `judge.md` written. If a score falls past its floor, say so in
your summary with the likely cause; don't tune numbers for it.

## The lines you own (from `checks.md`)

### AC2

A gift that reaches nobody names, on the page, the nearest market where clans that aren't the civ's trade.

- **Step:** build-1 (the engine), build-2 (the page).
- **Page:** `gift.mjs`: on a stage whose led civ has no visitor, the civ's Gift row names the market by its hex, the steps and the store they run from, and the clans there; clicking the map there selects that festival. Also seen on medium 9 as Red at the pick, where the market is at (18, -7), 4 steps from the capital, with 2 clans.
- **Support:** `core/tests/gifts.rs`: the nearest of two markets is named from a settlement nearer than the capital; no such market says so (on the eight maps, every turn for 100, there is one). The text view gives the same words.
- **Met:** the row itself names it, without the tooltip. Not met: only `reaches no clan`.

### AC3

The page says what spent the store this turn, and its alerts are only the led civ's trouble or a rival's gain from its land.

- **Step:** build-1, build-2; seen over 100 turns in build-3.
- **Page:** `store.mjs`: after a turn that levied, gave, fed an army, raised and spoiled, the rows name each amount and their sum is the store's change. Every alert of both games is read against `build-1.md`'s table.
- **Support:** `core/tests/ledger.rs`: before + the ledger = after, good by good, for every store on small 2 over 60 turns. `core/tests/alerts.rs`: each row of the table. `play/alerts.md`: the alerts of both games by kind.
- **Met:** the amounts add up to the store's change, and no alert in either game is a rival's gain elsewhere or the led civ's own gain. Not met: food leaves with no line, or one such alert.

### D1

A civ gives at every market where it has a store, now that a settlement's store is an actor. A gift that reaches nobody names the nearest market where clans that aren't the civ's trade.

- **Step:** build-1, build-2.
- **Page:** `gift.mjs`: a led civ with visitors at its capital and at a settlement; a turn ends and the Gift row gives what each place gave; both visiting clans' panels say they received a gift and lean to the civ.
- **Support:** a stage test, `gift-at-a-settlement.json`; `core/tests/gifts.rs` on the split, the passing on and conservation; `gifts.md`, from `probe/reach.rs`: the turns with a clan to reach and the food given, on eight maps, before and after.
- **Met:** a settlement's store pays its visitors, and on small 61288 and small 2 the food Red gives on the AI rises (the prototype: 0.03 to 0.21 a turn, and 0.00 to 0.46). The turns with a clan to reach may fall, since a clan given to joins. Not met: only the capital gives.

### D2

A store feeds its civ's units before it gives, and the view says what spent the store this turn.

- **Step:** build-1, build-2.
- **Page:** `store.mjs`: Keep at 0, a gift of 10 and a hungry army on a store with less than both; after the turn the army is fed and the gift gave only the rest, and the rows show it.
- **Support:** `core/tests/gifts.rs`, at a capital and at a settlement; `core/tests/ledger.rs`; the text view's store lines.
- **Met:** the army eats and the gift takes what is left. Not met: an army goes hungry for food its store gave away: the store ends the turn with less than the army was short of, and its line could have carried it. An army that starves because it marched, or because its line carries too little, while its store still holds food, is not this fault.

### D3

An alert is the led civ's own trouble, or a rival's gain from its land. A rival's clan joining elsewhere goes to the feed.

- **Step:** build-1; the script in build-2.
- **Page:** `alerts.mjs`: staged, a rival's army wins a clan far off and one on the led civ's land in the same game: the feed has both, the alert box has the second alone.
- **Support:** `core/tests/alerts.rs`; `play/alerts.md`.
- **Met:** as the page says. Not met: the box holds the far one, or misses the near one.

### D4

The feed says "founds" when a daughter founds a settlement, and "settles" only for the way of life.

- **Step:** build-1.
- **Page:** `settle.mjs`: the founding line reads `founds`, names the clan and its mother, and no line about it says `settles`.
- **Support:** `core/tests/events.rs`; no other `settle` as a verb for coming to live in the page's or the view's words, tooltips and notes included.
- **Met:** both words are used as the line says. Not met: either crosses over.

### D5

A raise shows the strength obsidian adds. The fill order shows greyed, with the reason, when the store holds no salt.

- **Step:** build-1 (the numbers), build-2 (the page).
- **Page:** `raise.mjs`: a capital with obsidian for one of two warriors: before Go the count shows the attack and defence they add and obsidian's part; after Go the army's Attack is that number. An army whose store holds no salt has a greyed Pay row that reads `none` with the reason; with salt, and a market in reach that trades it, it says what it would be paid.
- **Support:** `core/tests/goods.rs`: the preview equals `fight::might` after the raise. The Fill order is gone since #356 (`spec.md`, decision 1).
- **Met:** the preview and the army agree, and the Pay row gives the reason. Not met: the strength shows only after the raise, or salt's absence says nothing.
