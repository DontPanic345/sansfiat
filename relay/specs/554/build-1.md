# #554 build-1 (clay): the clearing's rows and the trading job

Shape the core the other steps rely on: one row type for a clearing, and trading as a job. The page is build-2's, the tuning build-3's, the sweep's control build-4's.

`relay/specs/554/probe.diff` is a working sketch on `263a1d2`; read `probe.md` for what it measured and how to run it. Take its rule. Its code is a sketch: env switches (`k("…")`), clones, and no cut state.

## 1. The clearing, first, on its own

Move `clear_at` out of `markets.rs` (670 lines) into `core/src/markets/clearing.rs`, as `beer.rs` and `exchange.rs` call and are called today.

- `Row { owner, brought, kept, worth }`, `owner` being `exchange::Owner`. One builder a kind of owner returns rows; `clear_at` gathers them, clears, and hands each row its result. No parallel vectors, no index arithmetic by kind.
- Keep the order things happen in: the feast before the gift, the gift before the civ posts.
- This part changes nothing: `sansfiat digest` is identical to `263a1d2`'s on the seven retro maps. Commit it before you go on.

## 2. The trading job

`core/src/trading.rs` holds the rule, `core/src/data/trading.rs` its numbers (`TRADE`, with a `note`). `Config.trade`, after `beer`, wired as `beer` is (`stats::world_json`, the digests, `--no-trade` on `run` and `digest`).

| Number | Start | |
|---|---|---|
| `reach` | 20 `DAY` | the most one walker's walk there and back may cost |
| `notch` | 0.05 | how far a share moves a turn |
| `margin` | 0.02 | food a person by which trading must beat not |
| `stay` | 1.15 | what the route it has counts for beside another |
| `trust` | 0.7 | the share of an estimate a clan believes |
| `learn` | 5 | turns before the route's own returns replace the estimate |
| `rest` | 10 | turns after giving a route up before another |
| `buy` | 0.1 | the share of a market's supply an estimate reckons on buying |
| `purse` | 0.1 | the share of its food an estimate reckons on spending |
| `most` | 5 | the highest price, in food, an estimate gives a ware |

1. **State.** `Clan.trade`, the share of its days after its routes and brewing. `Clan.trading: Option<Trading>`: the far market, the path between the two markets' tiles, one walker's cost there and back, the days, the load, what went out and came back, the smoothed return and the turns it has run. A rest count, and the last cut (`market, path, at, by, turn`). `Market` gains what its last clearing wanted and was brought. What the next turn reads is saved, and left out when empty.
2. **When.** In the `go` step after festivals are chosen, once civs are founded. Not the civ's own clan. A starving clan takes up no route.
3. **Where.** Markets in `reach` of its festival's tile over tiles `line::may_cross` allows its civ (`passable` for a clan of no civ), but for a civ's clan never `exchange::rival`'s. Search once for each festival and civ.
4. **The price of a ware at a market**: the food a unit buys there with `q` more of it: `want × √(food ÷ (supply + q))`, `food` being the mean a food was brought, `want` the root mean square of the rows' worths by the food each brought. It gives a price where the ware isn't traded.
5. **The estimate** for a load is the sketch's `returns`: out, what it can spare and might buy; back, what that would fetch in wares worth more at home.
6. **The return** is the goods back less the goods out, a food at 1 and a ware at its price at the clan's festival, smoothed 0.7 to 0.3.
7. **The share** goes up a notch, stays or goes down one, whichever feeds the clan best with the return counted as food and the days taken from the other jobs. It rises only while its loads are full. Giving it up starts the rest.
8. **In the clearing.** A clan is a row at its festival and, if it trades, at the far market. At both a trader's worth for salt and obsidian is the more of its own and the ware's price at the other. At the far one it brings spare wares worth more there, best for their weight first, up to its loads, and no food. Attendance, people, levy, gift and feast count home clans only. The food a trader gains at a civ's market leans it to that civ, as a home clan's does: the sketch leaves this out.
9. **The cut.** Read each turn before the shares move. When the market it traded with can't be reached and the old path is barred by a rival (`civs::holder`), or that market is now a rival's: the clan sends nothing, the cut is recorded, and `EventKind::RouteCut` (`clan`, `other` the civ, the tile) says "Blue's land at (q, r) cuts clan 134's trading route". No alert. A route that can go round does, with a note.
10. **`trading::trader(clan)`**: a share of 0.95 or more.
11. **Lots** pass through both markets as they do now. Each `Cleared` says, a row, how much ware it sold and how much of that was last traded at another market (the sketch's `crossed`), for the judge.

**Fast.** `sansfiat bench --size large 8 --after 50`, alternating with a build of `263a1d2`, five runs each: the median at most 5% over. The sketch is 30% over, from cloning clans and weighing land up to five times each. Weigh a route's estimate first and the land only where it could win; share prices between the clans of a festival.

## What the later steps rely on

`Clan.trade`, `Clan.trading`, the cut, `trading::trader`, `Market`'s want and supply, `Cleared`'s crossing, every number in `TRADE`. Write their meanings where they are defined.

## Tests

- Stage: `rival-land-cuts-a-route` and `trading-makes-no-goods` (`checks.md`, AC2). They need, in `stage_spec.rs`, markets that are no civ's, and on a clan its wares and trading share; and facts on a clan's trading, its cut and its harvest. Put facts in `stage_clans.rs`: `stage_fact.rs` is at 657 lines.
- `core/tests/trading.rs`: every Support line of AC2, D1, D2, D3 and D4 that names it.
- With `--no-trade`, `run --events-json` to 200 turns past the pick is `263a1d2`'s on the seven retro maps, run at once.
- `relay/specs/554/trade.rs` and `who.rs`: the sketch's harnesses on the finished rule, reading near `probe.md`'s bold rows. A wide gap is a port error or a thing you did better: say which. Readings go in `clay.md`.
- Bump `SAVE_VERSION` once with its pins. `engine/check.sh` passes: run it in the background and wait with one call.

`engine/AGENTS.md` is 3 bytes under its 8,192: shorten a row to name the new files, action and control.

**Yours from `checks.md`** (the page side is build-2's, the weighing build-3's):

- Goal: A clan's days split into named jobs, and trading is one of them: a route between two markets that carries the clan's spare wares out and what it values more back, and produces nothing. A clan that trades with all its people is a trader. A rival's land across its route cuts it, as it cuts a line.
- AC2: On the page and in a stage test, a rival's land across a route cuts it, and trading makes no goods.
- D1: The clearing builds every row one way: one row per owner, with what it brought, what it kept and its worth. A clan is listed in every market its routes reach, so a trader sits in two (`relay/retro/m5/architecture.md` §4.3). The clearing moves to its own file.
- D2: Trading is a row in the jobs table. Its share follows what the route returns a day, like any job.
- D3: A route is cut as a line is, by a rival's land across it.
- D4: A clan's second festival is a trading route. This ends `goods.md`'s #356 clause that clans don't walk to a second festival. The review rewrites that line.

Commit as `#554 build-1: the clearing's rows and the trading job`.
