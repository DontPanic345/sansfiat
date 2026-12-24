# #553 build-1 (easel): beer, brewing and the feast

Make the whole rule: the good, the job, the civ's gift of beer, and what a feast is worth to a clan. The page is build-2's,
the tuning build-3's, the sweep's control build-4's.

**Port from `relay/specs/553/probe.diff`**, a working sketch on this commit's engine; `probe.md` has what it measured. Its
`sk().name` reads become the constants below. Leave out its `core/examples/` and its `REACH`, `ANY` and `YLD` switches, and take `ALL=1`'s path: everyone at the feast drinks.

## The numbers

`core/src/data/goods.rs`: `Use::Feast`, and the ninth row `beer`: weight 0.5, spoil 0.3, not eaten, dig 0; `BEER = 8`.
`core/src/data/beer.rs`, each table with a `note` (tried on the seven retro maps and twelve others, `relay/specs/553/probe.md`):

| `BREW` | | | `FEAST` | | |
|---|---|---|---|---|---|
| `days` | 0.5 `DAY` | days a beer | `gift` | 4 | beer a civ's store gives a turn unless told otherwise |
| `grain` | 1 | grain a beer | `cap` | 20 | the most beer a civ's store holds |
| `hold` | 0.5 | beer a person past which a clan stops | `each` | 0.1 | beer a person for a full feast |
| | | | `worth` | 3 | food a beer counts for in leaning |
| | | | `memory` | 0.8 | how much of last turn's feast is kept |
| | | | `draw` | 20 `DAY` | what a full feast adds to a festival's worth |
| | | | `home` | 1 | food a person a turn a full feast is worth to a home on its tile |
| | | | `least` | 0.05 | beer under which no feast is held |
| | | | `quiet` | 10 | turns without a feast before the next is news |

The sketch's `SHARE`, a cap on brewing days, never binds: `hold` stops a clan first, at about 7% of its days. Leave it out.

## What to build

1. **`core/src/beer.rs`**, the new module that holds the rule: `plan` (a clan's brewing days this turn), `brew` (grain into beer), `feast` (the gift at a
   market), and the two weighings (`draw(market)`, `home_pull(w, clan, home)`). `gifts.rs`, `markets.rs`, `homes.rs` and `clans.rs` call it.
2. **The job.** `Job::Brew`, after `Herd`: its tile is the clan's home, its walk nothing, its days taken out of every other job as the dig job's are.
   Open to a clan that is settled, has fields and isn't starving, with `Config.beer` on.
   - Before the harvest, `plan` reckons the beer from last turn's store and harvest: the grain past `CLAN.diet_share × people`, at most the room under `hold`. `Clan.brew` keeps
     those days, so the next `move` step's valuations spend them too.
   - The planned days are absolute and `actors::split` takes shares: the row's share is those days over what the children's days and the routes leave, at most all of it, and the walk it passes is 0 whatever home is being weighed.
     `jobs::jobs` is called by `of_clan` and by `fields::home_toward`. Both must spend the days; the sketch misses the second, so expect small differences from its readings.
   - After the harvest, `brew` makes at most that, and never more than leaves the clan fed: `(nutrition(basket, people) − people) ÷ CLAN.excess_value` grain, and none of the grain it eats in full. The grain comes off the basket and off `Clan.harvest`, which growth reads.
   - `Clan.brewed` is the beer made this turn: derived, `#[serde(skip)]`. Its lots are dug at the clan's home (`Lots::dug(BEER, home)`), so a store's chain starts at the brewer.
3. **Trade and levy.** A clan keeps no beer back and wants none (`keeps_back`, `worths`). The levy takes it as it takes salt, up to `FEAST.cap` (`civ_holds`). A capital's store wants it as it wants salt (`civ_worths`).
4. **`Civ.beer`**, default `FEAST.gift`, and `Action::SetFeast { beer }`, wire `{"type":"setFeast","beer":4}`, 0 to `FEAST.cap`, refused as `SetGift` is. Follow `SetGift` through `world.rs`, the counts, `game_judge.rs` and `script.rs`. The planner leaves the default.
5. **The feast**, in `clear_at` before the food gift, so the capital's `kept` row, which `pass_lots` mixes lots by, is read after the beer is drunk (the sketch gives it later, and its lots drift), at a living civ's capital market and its settlements' markets, from the store there: the lesser of its beer and `Civ.beer`.
   Taken through the ledger under a new cause, `Feast`. Each clan at the market drinks by its people, and the beer is gone. A clan not the civ's leans by `leaning::gift_leaning(FEAST.worth × its share, …)`, into `leaning` and `gifts`.
6. **`Market.feast`**: each turn `memory × feast + (1 − memory) × min(1, given ÷ (each × people there))`, falling the same way with nothing given.
   `markets::desire` adds `draw × feast`. `homes::step` adds `home × feast ÷ (1 + steps to the market)` to each home it weighs. A market that stops being a civ's holds no more feasts, and its memory fades.
7. **The feed.** `EventKind::FeastHeld` (`civ`, `market`, `amount` the clans there) when beer is given and none was in `quiet` turns:
   "Gold holds a feast at (q, r): 9 clans drink its beer". No alert. `Market.feasted: Option<u32>` is the last turn of one. A clan's note, when it takes up a festival with a feast, says so with the worth: "went to the feast at (q, r): worth 14.2 to it". The civ's note says what it gave, and to how many clans.
8. **State.** `Clan.brew`, `Market.feast`, `Market.feasted` and `Civ.beer` are read by the next turn, so they are saved, each left out of the JSON when 0, none or the default. (The sketch skips them. That is wrong for a loaded world.) `SAVE_VERSION` bumps once with its pins, `www/check.mjs`'s among them.
9. **`Config.beer`**, serde default on, written only when off, after `pack`, and left out of both digests as `pack` is (now the last field, so `stats::world_json` strips it first). Off: nobody brews, `SetFeast` is refused, no feast. Add `--no-beer` to `sansfiat digest` and `run`.
10. **The tables of nine.** Tests and `data/map.rs` write baskets as eight numbers: use `[x, y, ..]` helpers or add a zero, whichever is less to read.

`markets.rs` (653 lines) and `civs.rs` (645) take only fields and calls; the words and the arithmetic go in `beer.rs`. If `markets.rs` must grow more, move its clearing to `markets/clearing.rs`.

Name the module, the action and the control in `engine/AGENTS.md`, which must stay under 8 KB.

## Stage tests

Add the facts they need to `stage_fact.rs`'s submodules, not to the file itself (657 lines): a clan's beer, its market, a market's feast. A store entry's `good` 8 is beer.

- **`beer-is-not-eaten`**: a clan with no food and beer in its store. After a turn it starves and its beer is what spoiling leaves, seven tenths.
- **`feast-draws-a-clan`**: a capital with beer, and a clan in reach that walks to no festival or to a nearer one. With the default gift it walks to the capital's market within a few turns; with `setFeast` 0 it doesn't.

## Proof

- `core/tests/beer.rs`: every Support line of AC1, D1, D2, D3 and D4 in `checks.md`; grain and beer conserved from harvest to store to feast; the days come out of the other jobs; a loaded world runs on as the saved one does.
- **The control is main**: baskets have a ninth zero, so digests differ. Compare output instead: `sansfiat run --events-json` to the pick and 200 turns past it, with `--no-beer`, against a build of this commit's parent, on the seven retro maps. Run the maps at once: under a minute. Record it in `relay/specs/553/stages.md`.
- `relay/specs/553/beer.rs` and `watch.rs` compile against the finished engine and read near `probe.md`'s bold rows. A gap wider than its neighbouring settings show is a port error: find it. Write both readings in `stages.md`.
- `engine/check.sh` passes. It runs past ten minutes: start it in the background and wait with one call.

**Yours from `checks.md`** (the page side is build-2's):

- Goal: A settled clan with fields brews beer from grain as a job. Beer keeps a little and isn't food for hunger. A civ that gives beer at a market holds a feast there, which draws clans to that market.
- AC1: On the page, a settled clan with fields brews beer, the store shows it, and it spoils faster than grain and isn't eaten against hunger.
- D1: Beer is a `Good` row made from grain. It spoils faster than grain and isn't eaten against hunger.
- D2: Brewing is a row in C's jobs table, open to a clan with fields.
- D3: A civ's gift may be beer. Beer given at a market counts for more than its weight in food toward a clan's leaning there. How much more is one number in `data/`.
- D4: Clans weigh a market with a feast as a festival worth the walk.

Commit as `#553 build-1: beer and the feast`.
