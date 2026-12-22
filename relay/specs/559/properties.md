# The five properties

`engine/core/tests/properties.rs`, with its generator in `properties/support.rs`, the books in `properties/flows.rs` and the rules in `properties/rules.rs`. All five pass.

```
cargo test -p engine --test properties                       # the default run
PROPERTY_CASES=60 PROPERTY_MAP=small-3 cargo test -p engine --test properties -- --nocapture   # one retro map, wide
PROPERTY_CASES=60 cargo test -p engine --test properties -- --nocapture                        # all seven
PROPERTY_CASES=5000 PROPERTY_MAP=none cargo test -p engine --test properties -- food           # staged games alone
```

`--nocapture` prints what each run met. A run fails if it stops meeting a case on its required list. A failure prints the map or staged seed, the turn and every action tried, and the same command repeats it.

## What is played

- **Real games.** The default run plays small 2, medium 17 and large 23 from turn 0 to the pick, then six turns to the limit and two past it, under drawn orders. A wide run plays N order seeds on each map of `engine::stage::RETRO`. The pre-game stops at `PREGAME.max_turns`.
- **Staged games.** 120 or 160 small worlds, radius 7 to 9, with two or three civs close together, armies face to face, stalls, thin and overfull stores. They reach fights, surrenders and fallen capitals, which real games seldom do in six turns. They have no save to replay, so the replay property plays real maps only.
- **Orders.** Every action family. Parts are mostly the led civ's own, and sometimes a rival's, off the map, not a number or nobody's.

## Run times

Four cores, once built.

| Run | Wall |
|---|---:|
| all five, default | 11.3 s |
| no panic, alone | 6.4 s |
| save replays, alone | 9.4 s |
| food and people, alone | 9.4 s |
| no negative store, alone | 8.1 s |
| the rules hold, alone | 7.3 s |
| all five, 60 cases on small 3 | 23.0 s |
| food and people, 5,000 staged games | 134.5 s |

Alone is what nextest pays, as each process plays its own pre-games. The wide run on all seven maps is build-2's.

## What each covers, and what it doesn't

| Property | It fails when | It doesn't see |
|---|---|---|
| `no_sequence_of_actions_panics` | an action or a turn panics, or the turn limit doesn't end the game | a wrong answer; long games |
| `a_save_replays_to_the_same_digest` | the save, through JSON, rebuilds a different digest halfway or at the end, or a world that differs in any field `World` compares; the 29.609109433276842 gift changes by a bit | a rule that is wrong the same way twice; old versions' saves; what `World`'s equality leaves out |
| `food_and_people_are_neither_made_nor_lost_outside_the_rules` | a step moves goods or people the table below doesn't allow | who should have got them, beyond the group that balances; prices; events, notes and words; the planner's choices |
| `no_store_goes_negative` | any clan, civ, settlement, pack, stall or tile stock is under zero or not finite after any step or action, with no tolerance; or 40,000 generated stores spoil to under zero or to more than they held | an amount that is wrong but not negative |
| `an_action_the_rules_refuse_changes_nothing_and_one_they_allow_does_what_they_say` | `act` or `validate` disagrees with the rules written again in `rules.rs`; a refused action changes the world; a taken one isn't logged once or misses its promised effect | the words of a refusal; a raise into an existing army, which is left open (44 in the default run), though its effect is checked when taken |

`validate` agreeing with `act` proves nothing alone, since `act` calls it. `rules.rs` calls neither.

## The accounting

Each step of a turn runs on a clone and the books are read on both sides. Tolerance is 1e-12 of the size of the sum.

| Step | What may change | Held to |
|---|---|---|
| regrow | tile stock | up by at most its growth, never past its cap |
| harvest | tile stock to clans; field days to grain; sources to salt and obsidian; tool wear | exact per clan and food; dug goods between none and what its days can dig |
| trade | goods between the clans, the store and the armies at one market | exact per market and good, less a stall left behind. When an army buys at two markets the two are read as one, and food may fall by up to its pack's room |
| eat | meals, spoilage, salt used, growth, starving, crowding, death, daughters | exact per clan with its daughters, both stores and people |
| people | people and merged stores between clans at one festival | exact per festival |
| civs | spoilage, salt used, food over the cap | exact per store, given the salt used; the salt used is exact unless the civ has an army, whose pay may hold some back |
| orders, ai | people and packs between a civ's clans, units and stores; obsidian arming warriors; a disbanded army's stall | exact per civ; obsidian up to what the raised need |
| units | forage and pillage from tiles; meals; spoilage; the fallen, starved and surrendered; a fallen capital's stores | people exact when no warrior starves homeless; food exact when no unit is hungry or gone, no stall is left and no capital falls (517 turns in the default run), and between two bounds otherwise |
| founding | each civ's endowment | exact |
| any other step | nothing held by anyone | exact |

Three readings come from the engine: a field's yield (`yield_a_day`) and its room (`ground`), an army's pack room (`cap_of`), and the counters of the fallen, foraged and pillaged. A wrong yield passes. A wrong counter doesn't, since it is held against the tiles or the people.

## What the default run met

Every action family is both taken and refused. No panic: 163 games to their end, 1,304 turns, and orders tried at the pick, in play and after the end. The rules: 34 separate reasons to refuse. Food and people:

| Case | Times | Case | Times |
|---|---:|---|---:|
| a clan grows | 8,463 | people raised | 312 |
| a clan starves | 1,972 | people sent home | 138 |
| a clan divides | 2,043 | food foraged or pillaged | 353 |
| a clan merges | 602 | a unit goes hungry | 398 |
| a clan dies | 5 | warriors starve | 82 |
| a home is crowded | 846 | people fall in a fight | 105 |
| people move at a festival | 936 | an army surrenders | 16 |
| fields sown | 4,619 | a capital falls | 97 |
| a gift given | 399 | an army trades | 110 |
| a levy paid | 2,430 | an army buys at two markets | 8 |
| a store posted | 1,718 | a stall left behind | 15 |
| a store over its cap | 5 | salt keeps a store | 1,438 |

## The breaks

Each was planted alone in a disposable worktree, seen to fail, and restored. The food and people breaks ran before the books learnt their last two allowances (an army at two markets, a warrior starved with no home). None of the failures below is in a turn or a check those allowances touch.

| Property | The break | Case | What failed |
|---|---|---|---|
| no panic | the bounds check leaves `check_move` | staged 13, turn 0 | index out of bounds: the len is 271 but the index is 278 |
| replay | `float_roundtrip` leaves `Cargo.toml` | small 2, orders 1 | the gift reads back to the bit |
| replay | replay starts from another `rng` | small 2, orders 1 | the digest halfway |
| food and people | a raised scout takes nobody from a clan | staged 1, turn 0 | civ 13's people through its orders: 19.06 became 20.06 |
| food and people | supply reaches a pack without leaving the store | medium 17, turn 269 | the world's food gone: 8.5 is outside 9 to 9 |
| food and people | a harvest leaves some of its take on the tile | small 2, turn 182 | clan 1's harvest of game, 1.0e-3 out |
| food and people | a daughter copies her mother's store | small 2, turn 227 | clan 391's store after eating |
| food and people | a gift stays in the store that gave it | medium 17, turn 272 | market 224's game |
| food and people | the fallen are counted twice | staged 0, turn 3 | people lost: 1.30795 is outside 1.295 to 1.295 |
| food and people | a festival's room makes people | small 2, turn 179 | festival 170's people |
| food and people | excess food counts for more than its worth | small 2, turn 255 | clan 5's people after eating |
| food and people | the cap reports a loss it doesn't cut | staged 58, turn 0 | civ 21's game after upkeep |
| no negative store | the `.min(1.0)` leaves the salt rule | generated store 0 | salt −7.771561172376096e-19 |
| rules | a refused action bumps `next_id` | small 2, turn 287 | a refused Route changes nothing |
| rules | **`validate` and `act` both** take a keep under zero | staged 0, turn 5 | `SetKeep(-1e-300)` was taken, but no amount to keep |
| rules | **`validate` and `act` both** take a claim on a rival's land | staged 54, turn 3 | Claim was taken, but a rival's |

## What the properties replace

A property replaces a promise, not a file. Most examples below hold a conservation line and an outcome; only the line goes. This table is from reading the bodies. The matrix has the last word on what else a test catches.

**The whole example is covered:**

| Example | By |
|---|---|
| `world.rs` `replaying_a_save_rebuilds_the_world`, `replaying_a_save_with_markets_rebuilds_the_world` | replay |
| `festivals.rs` `a_save_with_merges_and_moves_replays_to_the_same_world` | replay (merges and moves happen in the pre-games it replays) |
| `orders.rs` `every_order_is_refused_before_the_game_has_begun`, `a_watcher_gives_no_orders`, `every_order_is_refused_for_a_unit_that_is_not_there` | rules, but for the words of the refusal |
| `cases.rs` `disband_all_sends_every_person_home` | food and people for conservation, rules for the unit gone; it stages units of 4.6 and 1.5 people, and generated armies are not checked to hit those sizes |

**One line of it is covered; the rest stays or needs another holder:**

| Example | Covered | Not covered |
|---|---|---|
| `market.rs` `goods_are_conserved_and_nobody_loses` | the goods | nobody trades to a loss; the prices' mean |
| `festivals.rs` `a_clan_at_its_festival_brings_it_all…trade_conserves` | the goods | what each brings, traders, activity |
| `festivals.rs` `people_move_from_a_starving_clan…` | people at a festival | who moves, how many, the room |
| `festivals.rs` `a_small_clan_merges_into_the_nearest…` | people and stores merged | into whom, the freed claim, the event |
| `leaning.rs` `a_civ_posts_what_it_holds_beyond_keep…` | every good | the amount posted |
| `leaning.rs` `the_pool_is_at_most_the_gift…` | given is at most the gift | the store beyond keep as the bound |
| `leaning.rs` `the_actions_are_the_leaders_and_replay` | who may set, bad amounts, the value set | the JSON |
| `fight.rs` `the_fight_conserves_people…` | people and the count of the fallen; nobody falls with fights off (a tenth of staged games) | that somebody falls in this fight; the retreat; who holds the tile |
| `fight.rs` `a_surrender_conserves_people…` | people | to which clan, the event, the notes |
| `civs.rs` `the_store_spoils_and_is_capped`, `a_cut_store_says_how_much_was_lost` | spoilage, the cut and the loss reported | nothing known; the case is thin (5 stores), so keep one |
| `civs.rs` `the_pick_and_the_phases` | which phase takes the pick and the turn | the JSON |
| `civs.rs` `watching_and_leading_replay_to_the_same_world` | the led replay | the events; the JSON's fields |
| `clans.rs` `the_store_is_what_is_left_less_spoilage`, `a_starving_clan_shrinks`, `a_clan_grows_on_its_harvest_beyond_need`, `a_clan_that_harvests_just_its_need_holds`, `a_store_alone_does_not_make_a_clan_grow`, `a_clan_short_of_food_holds_steady` | the people and the store, by the same rule | `fed`, `since`, `hungry` and `fed_ratio` as the page reads them |
| `clans.rs` `a_clan_under_one_person_dies` | it dies with its store (5 times) | its land goes free |
| `clans.rs` `reaping_keeps_to_labour_stock_and_target…` | no more than `take_rate` of a tile's stock | the labour and the target |
| `orders.rs` `every_order_is_refused_for_a_unit_of_another_civ`, `…of_the_wrong_kind` | refused, and nothing changes | the words; an AI civ's order given directly |
| `orders.rs` `the_players_order_is_logged_and_act_refuses…` | all but the words | the words |
| `world.rs` `every_action_is_logged_and_counts_turns` | logged once and the turn counted | `run`'s own turns |

**Not replaced, though it looks it:**

- `world.rs` `same_seed_same_world` and the replay cases in `units.rs`, `claim.rs`, `scout_orders.rs` and `over.rs` each stage or script one mechanic. The default replay takes one move, two raises and no zone or pillage. Drop one only on a wide run whose counts show its order taken.
- `leaning.rs` `old_saves_load…`: the properties write only new saves.
- `actors.rs` and the levy tests in `exchange.rs`: they fix which goods a function takes, and the books balance either way.
- `leaning.rs` gift splits, `festivals.rs` `two_growing_clans_share_the_offer_by_room`, `civs.rs` `a_daughter_belongs_to_her_mothers_civ`: who gets it, which no book holds.
- `orders.rs` `the_ais_orders_are_not_in_the_log`, `world_order_works_for_an_ai_civ…`: the properties give no AI order themselves.
- `over.rs`: who wins and why. The properties check only that the limit ends the game and that orders stop.

## The wide run, on all seven retro maps (build-2)

```
PROPERTY_CASES=200 cargo test -p engine --test properties -- --nocapture     # at 37fbac7
```

Run on the finished build-1: the engine is the tree of `7e9559a`, since `37fbac7` changes only `relay/specs/559/`. 200 cases on
each of the seven `RETRO` maps (small 2, 3, 6 and 9; medium 8 and 9; large 8), and at least 200 staged games per property.
Four cores; the test binary ran 2,034.86 s. **All five pass.** None failed, so no break needed a fix. A run fails when it stops meeting a case on its
required list, so a pass means every required case was met; the counts below are totals over the seven maps.

What the run met (its `--nocapture` counts):

| Case | Times | Case | Times |
|---|---:|---|---:|
| a game to its end | 1,600 | a clan divides | 51,304 |
| salt keeps a store | 14,132 | people raised | 9,570 |
| food foraged or pillaged | 4,076 | a clan dies | 979 |
| a capital falls | 481 | warriors starve | 161 |
| an army surrenders | 27 | a stall left behind | 20 |
| an army buys at two markets | 10 | a store over its cap | 14 |
| a raise into an existing army, left open | 202 | turns watched, no store negative | 12,800 |

The planted breaks in the table above were not rerun here: they were run on build-1 and stand.

## The page, on the finished build-1

Engine `37fbac7` (`./build-web.sh` first), the three page checks D1 names, from `engine/`:

| Command | Reading | Exit |
|---|---|---|
| `node www/play/win.mjs` | clan 134 is Red's by turn 289, won by Red's army on its home; six turns on (turn 293), army 447 stands on clan 92's home 219, and its civ's army 451 with it; the clan stays its civ's (442) | 0, 18 checks |
| `node www/play/game.mjs` | leads Red from turn 287, raises and moves, saves at turn 317: digest `38316125e9c06e86` | 0, 11 checks |
| `native digest` of that save | `317 38316125e9c06e86`, the page's digest; `sansfiat judge` reads it | — |
| `node www/check.mjs` | a fractional gift (29.609109433276842) loads to the bit and its save replays to the same digest (asserted at `check.mjs:494`) | 0 |

`node www/check.mjs` and the two play scripts pass on this build. The wide run's properties are the proof of the
rules; these are the page's.
