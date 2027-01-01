# #549 build-2 (ford): one store

Read `relay/specs/549/spec.md`, §3. You build exactly that. build-1 made the jobs table and the
turn: leave them be. No rule moves, and **the world's JSON doesn't change**. Your done is:

- the 21 digests of `relay/specs/549/digests.sh` (from `engine/`, after `cargo build --release`)
  byte for byte `relay/specs/549/digests-main.txt`;
- `SAVE_VERSION` 38, bumped once;
- the greps below;
- `engine/check.sh` passing.

## 1. A settlement holds an `Actor`

`settle.rs:31`'s `Settlement` has `store: Basket` and `lots: Lots` of its own. Replace both with
`pub actor: Actor`, built at founding (`settle.rs:285`) as
`Actor { market: Some(market), ..Actor::new(tile, 0.0) }`: no people, home and territory its
tile, its market. Give it `Deref`/`DerefMut` to `Actor`, as `Civ` has (`civs.rs:91`), so
`s.store` and `s.lots` read as now. `core/tests/stores.rs`, `settle.rs` and `lots.rs` write
`settlements.get_mut(..).store = …` and must build unchanged.

**Its JSON stays as it is.** Serialize and deserialize `Settlement` through a private flat form
with exactly today's fields, in today's order, with today's serde attributes:
`id, civ, tile, market, founded, store, lost, lots` (`lots` with
`#[serde(default, skip_serializing_if = "Lots::is_empty")]`). Use
`#[serde(from = "SettlementFlat", into = "SettlementFlat")]` as `Civ` does with `CivFlat`
(`civs.rs:103`). Rebuild the actor from `store`, `lots`, `tile` and `market` when it is read.

The civ's actor gets `market: Some(c.market)` where it is made: `From<CivFlat>` (`civs.rs:188`)
and wherever founding builds a `Civ` (`grep -rn "actor: Actor" engine/core/src`). `CivFlat`
doesn't write the actor's market, so the JSON doesn't move. Nothing reads `civ.actor.market`
today. `Civ.market` (the field) still shadows it through `Deref`: leave `Civ.market` as the
civ's market.

## 2. One lookup

Today `settle::store`, `store_mut`, `store_market`, `store_name` (`settle.rs:71-104`) and
`exchange::store_lots` (`exchange.rs:61`) each branch on `capital == tile`. Make one place tell a
capital from a settlement:

- `settle::store(w, civ, tile) -> Option<&Actor>` and `settle::store_mut(w, civ, tile) -> Option<&mut Actor>`.
- What else a store is, its cap (`CIV.store_cap` or `SETTLE.store_cap`) and its name ("its
  capital" or "its settlement at (q, r)"), comes from the same lookup. One function returns what
  the store is, for example `settle::seat(w, civ, tile) -> Option<Seat<'_>>` with
  `Seat { actor: &Actor, cap: f64, settlement: Option<u32> }` and `Seat::name(&self, w)`. Pick
  the shape that reads best at the callers, and say which in your summary.
- `store_market(..)` becomes the actor's `.market`, and `exchange::store_lots(..)` its `.lots`.
  Remove both functions and `store_name` as such. The name may be a method on what the lookup
  returns.

The callers, 35 lines in 10 files. Rewrite each to read the lookup's `Actor` (`.store`,
`.lots`, `.market`):

```
grep -rnE "settle::(store|store_mut|store_market|store_name)\(|store_lots\(" engine --include=*.rs
```

That is `stage_fact.rs`, `exchange.rs`, `units/line.rs`, `camp.rs`, `scout.rs`, `ai.rs`,
`muster.rs`, `forage.rs`, `web/src/lib.rs` and `cli/src/view.rs`. Also read these, which pick a
store by hand:

- `civs.rs:419-423`, the scout's pack at founding;
- `units/ai.rs:138`, the civ's food over all its stores;
- `markets.rs:360` and `378-379`, the capital's row in the clearing. Read it through the lookup.
  Leave the clearing's rows as they are: J rebuilds them;
- `judge_settle.rs`, `judge_goods.rs`, `inspect.rs`;
- three that choose by capital beside a lookup call: `units/muster.rs:90` (`can_raise`'s
  wording), `web/src/lib.rs:233` (`draws_on`'s label and name) and `cli/src/view_goods.rs:67`
  (`settlement_lots`, a settlement's lots found by hand). Each reads what the lookup returns
  (capital or settlement, the name, the lots), with the same strings.

Each keeps its arithmetic in the same order.

## 3. The levy and the upkeep

- `civs::levy` (`civs.rs:495`) finds `(civ, settlement)` by the market, then matches on
  `settlement` three times: for the cap, for the store it fills, and for where the paid goods go.
  Find the store once, through the lookup by the market's tile, and pay into that one
  `&mut Actor`. Its notes ("collected its levy at a settlement's market", "paid a levy to Red's
  settlement"), `w.settle_levied` and `civ.levied`, and the besieged check (the capital only)
  keep their order and text. Mind the borrow: today it copies the store (`stored`) before the
  loop and borrows the clan inside it. Keep the copy, then pay in through `store_mut` inside the
  loop. The lots arrive against the store as it held before this payment, as now.
- The upkeep: `settle::upkeep` and the loop in `civs::upkeep` each spoil a store keeping back
  its pay (`exchange::pay_back`) and cut it to its cap. Make one function, for example
  `actors::upkeep(actor: &mut Actor, back: f64, cap: f64) -> f64` returning what was lost. Call
  it for the settlements, then for each civ with its note, in today's order. The two compute
  `lost` alike: `(total - cap)` when over, else 0.

`civs.rs` is 666 lines and must come out shorter. If it would grow, move the levy into its own
`core/src/levy.rs`.

## 4. The save

`SAVE_VERSION` (`world.rs:184`) goes 37 → 38, once. Its pins:

- `cli/tests/save.rs`, `const VERSION: u32 = 38`. Its four digests and the state digest **stay**
  as they are, since no digest moves;
- `core/tests/save.rs:14, 26, 34`, the `37` in each string;
- `www/check.mjs:489`.

The comment above `SAVE_VERSION` says a bump goes with any change that moves a digest. Leave it.
This bump is the owner's decision for the settlement's new shape (spec decision 1).

## Proof

1. The digests, as build-1 ran them: `diff relay/specs/549/digests-main.txt` against your run,
   empty. Small 2, small 6 and large 8 hold settlements at turn 400. A moved digest there is
   the flat form (field order, a default, `skip_serializing_if`) or a float reordered in the
   levy or upkeep.
2. `sansfiat inspect --seed 6 --size small --turn 400 '#466'` and `'#481'` (small 6's two
   settlements then), piped to `sha256sum`: on main they are `009f21c5…bebb56832` and
   `c07a26ba…4713d2e1` (`bench.md`), and the branch gives the same. Their `state` is the
   settlement's JSON, store and lots, so the flat form shows here first and costs seconds.
3. On the page: `./build-web.sh`, then `node www/play/live.mjs start '?size=small&seed=6&run=1'`
   (in the background, as `page-turn.sh` starts it), `lead watch` once `look` shows "Pre-game over", `end 150` to turn 400,
   `select '#466'`, `stop`. The panel shows `Store 26.8 of 30` and `Levy 2.98 this turn`, as main's
   (`bench.md`). Then `node www/play/settle.mjs` and `node www/play/army.mjs` pass.
4. These greps:
   - `grep -rnE "fn (store_market|store_lots|store_name|settlement_lots)\b" engine` finds nothing;
   - `grep -rnE "capital == (tile|t|store)\b" engine/core/src engine/web/src engine/cli/src` finds only the lookup;
   - `grep -rn "match settlement" engine/core/src/civs.rs` finds nothing.
5. `engine/check.sh`, once, at the end. It runs the save tests with their new version.

The lines of `checks.md` you own, word for word:

- **D2:** A settlement holds an `Actor` with no people, as the civ's store does. The levy, the line, the pay and the clearing read a store through one lookup from a tile. The 29 capital-or-settlement branches go. `SAVE_VERSION` bumps once.
- **AC4, its second half:** the 29 capital-or-settlement branches are gone.
- **AC1:** On the seven retro maps, a game gives the same digest as main, after the one `SAVE_VERSION` bump.

Write the greps' output, the two hashes and the panel's lines into `relay/specs/549/store.md`. build-3 and
the review read it.
