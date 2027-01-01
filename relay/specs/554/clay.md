# #554 clay · The clearing and the load

The refactor-only commit is **7d7ab80**: compare it with main (263a1d2). On small 2, `digest --turns 400` and
`digest --turns 600 --lead --state` match main's build line for line after that commit, and again with the visits
in (no clan visits yet). Turn 400 reads `a81c69538d5f7168`, the led state at 600 `ed30316dea7c6f7e`. One seed only;
build-4 owns the broad parity runs.

## The interface: `core/src/markets/clearing.rs`

- `Row { owner, brought, kept, worth }` is one owner in one market. `markets::clan_row`, `exchange::unit_rows`,
  `clearing::visit_row` and `civs::post` make them. `settle` gives a row's part back to its owner. Order: the
  festival's clans, units, visitors, the capital. The levy comes before the rows, then the feast, the gift, the post.
- `Visit { from, to, capacity, days, gain, worth, worth_home }` is what the job gives. `capacity` is weight each way
  (walkers × load). `gain` is what a unit of each ware gains by going, which orders the load. `worth` and
  `worth_home` replace the clan's row worths at the far market and at its festival this turn.
- `trade_with(w, &visits)` takes visits by clan id and returns `Trip { clan, from, to, capacity, days, offer, back }`
  by clan id, with `unsold()` and `net()`. The `trade` step passes none. Build-2 has the step pass the job's visits
  and writes the trips back to the job. `Visit` and `Trip` aren't saved. A visit that doesn't count (`members`: not
  from its own festival, to the same market or one that's gone, no capacity) has no trip, so a missing trip is a
  trip that wasn't made.
- `members(w, &visits)` is every market's clans, `home` and `visiting`, from one pass. Attendance, the feast, the
  gift, the levy, people and `World.traded` read `home` only. `by_market` stays the festival's count.
- `Market.cleared[].rows` is the derived record: owner, `from` (a visitor's festival), brought, kept, worth, net,
  `crossed` (by good) and `crossing`. It is skipped by serde, so digests and saves don't hold it. `inspect` on a
  market gives it as `cleared`; the page's view JSON does not, to keep each turn's view small.
- `crossed` is what a row sold whose lot last changed hands at another market, read before `pass_lots`. A lot with no
  market hasn't crossed. `crossing` is a row with more than 1e-9 of it: AC3's numerator. The denominator stays
  `judge_trade`'s changed rows.

## One balance, two markets

Each row is posted from the clan's live basket as that market clears, in market id order, so what one market did is in
the next one's row and a receipt is never overwritten. A ware that comes back unsold from one market may be offered at
the other. Lots follow the same order. A visitor offers salt and obsidian beyond `actors::keeps_back`, never food or
beer. It leans to a posting capital as every clan row does, from the food it gained there.

## A return that fits

The outward load is filled up to capacity. The market then clears. If a visitor's part (bought and unsold) weighs more
than its capacity, its offer is cut to 0.99 × capacity ÷ weight of itself, the cut stays in its basket, and the whole
market clears again from the last prices. Nothing is settled until every visitor fits, so no part is ever cut after it
is allotted and nobody is short. After 12 rounds a visitor still too heavy offers nothing (`VISIT`, `data/goods.rs`).
A smaller offer sells dearer, so the excess about halves (by ratio) each round. A market with no visitor clears once.
In the tests a load over twice its capacity settles at more than 80% full.

**For build-2 and build-4:** a cut market costs a full clearing a round. The cost on real maps isn't measured. If it
shows in the turn's time, fewer rounds need a better first guess: the job can offer less through `capacity`.

## Tests

`core/tests/trading.rs`, nine cases, most in both market id orders: a two-sided sale with its lots, a dug ware that
hasn't crossed, a heavy return, two traders sharing buyers, no buyer, the household's reserves, attendance, an army's
stall, and the levy, gift and store at a capital.
