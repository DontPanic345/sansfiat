# #559 timing on main (9632c05)

Measured by the spec on the Relay runner (4 cores), `cargo nextest run --workspace --no-fail-fast`
after a build: 533 tests, 7 skipped (ignored). Wall 117 s; the tests' own times sum to 368 s.

CI on main (run 47802729330, `./check.sh`, 11 m 59 s in all):

| Part | Time |
|---|---|
| fmt and clippy (cached) | 17 s |
| `cargo test` build | 2 m 15 s |
| `cargo test` run (binaries one after another) | 3 m 32 s |
| web build, cross-build, page checks and play scripts (out of scope) | 5 m 39 s |

A mutant on this runner: about 75 s to rebuild the tests (`CARGO_PROFILE_DEV_DEBUG=0`) and 60–120 s to
run them all, so 2–3 minutes; main has 8,276 mutants outside `core/src/data/` (8,389 in all).

## By test binary (seconds, the sum of its tests' times)

| Binary | Tests | Seconds |
|---|---|---|
| `engine::closed` | 8 | 44.1 |
| `sansfiat::story` | 2 | 39.4 |
| `sansfiat::play` | 9 | 29.2 |
| `engine::scout_errand` | 1 | 28.4 |
| `engine::rivers` | 9 | 20.8 |
| `engine::scout_orders` | 7 | 18.9 |
| `engine::stage` | 14 | 18.2 |
| `engine::map` | 12 | 16.9 |
| `sansfiat::inspect` | 2 | 16.0 |
| `engine::cases` | 3 | 14.5 |
| `engine::units` | 32 | 12.5 |
| `sansfiat::judge` | 1 | 12.0 |
| `engine::pregame` | 20 | 11.3 |
| `engine::events` | 10 | 11.0 |
| `sansfiat::save` | 2 | 10.2 |
| `engine::orders` | 9 | 8.2 |
| `engine::notes` | 7 | 7.8 |
| `engine::script` | 3 | 6.7 |
| `engine::festivals` | 12 | 5.6 |
| `engine::leaning` | 25 | 5.3 |
| `engine::judge` | 19 | 4.1 |
| `engine::civs` | 20 | 4.1 |
| `engine::lots` | 6 | 3.2 |
| `engine::inspect` | 4 | 2.8 |
| `engine::claim` | 15 | 2.5 |
| `sansfiat::sansfiat` | 4 | 2.4 |
| `engine::over` | 12 | 2.2 |
| `engine::clans` | 22 | 1.6 |
| `engine::ring` | 4 | 1.5 |
| `engine::wear` | 15 | 1.2 |
| `sansfiat::bench` | 2 | 1.1 |
| `engine::engine` | 1 | 1.0 |
| `engine::day` | 6 | 0.3 |
| `engine::world` | 6 | 0.3 |
| `engine::stats` | 3 | 0.2 |
| `engine::towns` | 20 | 0.2 |
| `engine::fields` | 16 | 0.2 |
| `engine::land` | 12 | 0.2 |
| `engine::scout` | 10 | 0.2 |
| `engine::fight` | 17 | 0.2 |
| `engine::stores` | 10 | 0.2 |
| `engine::exchange` | 12 | 0.1 |
| `engine::planner` | 10 | 0.1 |
| `engine::save` | 3 | 0.1 |
| `engine::goods` | 9 | 0.1 |
| `engine::actors` | 16 | 0.1 |
| `engine::alerts` | 5 | 0.1 |
| `engine::army` | 12 | 0.1 |
| `engine::settle` | 9 | 0.1 |
| `engine::outlook` | 7 | 0.0 |
| `engine::settling` | 9 | 0.0 |
| `engine::markets` | 7 | 0.0 |
| `engine::stage_list` | 2 | 0.0 |
| `sansfiat::compare` | 6 | 0.0 |
| `engine::pass` | 2 | 0.0 |
| `engine::stage_fact` | 2 | 0.0 |
| `engine::market` | 5 | 0.0 |
| `engine::planner_clans` | 3 | 0.0 |
| `sansfiat::digest_game` | 1 | 0.0 |
| `engine::reach` | 1 | 0.0 |

## The 40 slowest tests

| Seconds | Test |
|---|---|
| 36.8 | `sansfiat::story$each_story_saves_a_game_that_replays_to_the_same_digest` |
| 28.4 | `engine::scout_errand$every_scouts_first_errand_is_survived` |
| 16.1 | `engine::closed$every_size_has_each_kind_kept_apart` |
| 13.9 | `engine::stage$retro_maps_round_trip_at_the_pick` |
| 12.2 | `engine::cases$settled_scouts_leave_nothing_unrevealed_that_could_beat_them` |
| 12.0 | `sansfiat::judge$judge_has_an_idle_led_civ_the_same_on_every_run` |
| 11.7 | `engine::scout_orders$search_view_to_the_rival_orders_its_open_mountains_by_best_case` |
| 11.1 | `engine::closed$the_open_land_always_holds_three_sites` |
| 8.5 | `sansfiat::inspect$a_unit_by_id_at_a_turn_and_its_changes_since` |
| 8.4 | `engine::events$every_kind_fires_in_real_runs` |
| 8.0 | `engine::units$a_real_map_replays_with_the_camp_under_orders` |
| 7.4 | `sansfiat::inspect$a_tile_by_hex_or_index_and_a_new_world` |
| 7.0 | `sansfiat::save$the_save_version_pins_the_rules` |
| 6.6 | `sansfiat::play$judge_prints_the_claim_lines_for_the_led_civ` |
| 6.2 | `engine::rivers$river_tiles_are_richer_than_their_banks` |
| 5.6 | `engine::rivers$floodplains_are_the_richest_land_and_deltas_are_marsh_on_the_ocean` |
| 5.5 | `engine::festivals$a_save_with_merges_and_moves_replays_to_the_same_world` |
| 5.5 | `sansfiat::play$a_second_call_resumes_the_same_game` |
| 5.4 | `engine::map$every_size_has_a_sea_rim_and_a_fair_share_of_land` |
| 5.3 | `sansfiat::play$judge_prints_a_score_line_and_the_control_for_the_led_civ` |
| 4.9 | `engine::pregame$large_pregames_always_end_with_three_spaced_centres` |
| 4.8 | `engine::closed$a_valley_is_entered_only_by_its_passes` |
| 4.7 | `engine::rivers$rivers_run_down_to_the_water_and_never_double_back` |
| 4.0 | `engine::closed$a_sealed_valley_has_no_way_in_but_a_bridge` |
| 3.9 | `engine::closed$a_peninsula_hangs_on_a_neck_one_or_two_wide` |
| 3.9 | `engine::rivers$rivers_start_inland_and_never_touch_a_mountain` |
| 3.7 | `engine::map$hidden_costs_follow_the_terrain` |
| 3.5 | `engine::script$two_leads_on_equal_worlds_end_equal` |
| 3.5 | `sansfiat::play$the_view_says_whether_a_gift_reaches_each_clan_in_reach` |
| 3.3 | `engine::leaning$old_saves_load_with_gifts_on_and_the_actions_replay_to_the_same_world` |
| 3.2 | `engine::pregame$small_pregames_always_end_with_three_spaced_centres` |
| 3.1 | `sansfiat::save$the_led_game_state_digest_is_its_baseline` |
| 3.1 | `engine::closed$a_sealed_valley_stays_empty_through_the_pregame` |
| 3.0 | `engine::pregame$medium_pregames_always_end_with_three_spaced_centres` |
| 2.9 | `engine::map$every_size_has_its_features` |
| 2.6 | `sansfiat::story$conquest_plays_to_the_end_and_judge_prints_the_end` |
| 2.5 | `engine::judge$a_played_game_scores_the_same_twice` |
| 2.4 | `engine::claim$replaying_a_save_with_claims_rebuilds_the_same_world` |
| 2.4 | `sansfiat::sansfiat$game_judge::tests::the_idle_led_civ_is_given_no_order_and_is_the_same_on_every_run` |
| 2.3 | `engine::stage$a_route_order_replays_to_the_same_world` |
