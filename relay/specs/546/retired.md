# #546 retired Rust tests

## build-2 (armies and combat)

| Rust test | What happened | What covers it |
|---|---|---|
| `fight.rs` `an_entrenched_defender_costs_the_attacker_more_and_holds` | retired | `entrenched-camp-holds`: an equal army sent onto a still one loses more, retreats, and the defender holds its tile. The old test's open-ground control (the defender retreats when it hasn't dug in) is the same rule's other side; `two_armies_lose_by_the_others_strength_and_the_weaker_retreats` still plays the open duel. |
| `fight.rs` `a_capital_ringed_by_rival_armies_is_besieged_and_its_clans_harvest_nothing` | cut down to `a_siege_lifted_lets_the_levy_come_in_again` | `siege-and-fall` holds the besieged capital, its clan's harvest and the levy at 0, and the fall. The lifting (the levy comes in again once the ring goes) is an edge no stage test plays, so it stays. |
| `fight.rs` `an_army_whose_line_a_rivals_land_cuts_surrenders_to_it_before_hunger_takes_a_warrior` | cut down to `a_surrender_conserves_people_and_is_told_to_both_civs` | `ring-starves-an-army` holds the cut line, the hunger, the one surrender and its civ, recipient and people. Conservation of people, `fallen` staying 0, no warrior starved and both civs' notes are details a stage can't read, so they stay. |
| `units.rs` `a_camp_cut_by_an_army_eats_its_pack_then_forages` | kept | The stages show the pack running down under a cut line (`ring-starves-an-army`), but none has a camp forage once the pack is short, which is the half this test holds. |

New Rust tests at the fixes: `fight.rs` `a_retreat_drops_the_tile_it_fled_from_the_zone`,
`units.rs` `a_march_that_lost_its_tile_does_not_walk_on_through_the_winner` and
`a_march_that_won_its_tile_walks_on`.

## build-3 (scouts, land, settlements and lines)

| Rust test | What happened | What covers it |
|---|---|---|
| `scout.rs` `a_mountain_pass_is_crossed_by_the_camp_only_once_built` | retired | `scout-crosses-a-pass`: the army can't reach the far side before the scout bridges the pass, crosses by it after, and the pass keeps its trail. |
| `claim.rs` `a_rival_army_ending_its_turn_on_land_takes_it_and_nobody_loses_people` | retired | `army-takes-and-cuts-a-claim`: an army ending its turn on a rival's land takes the tile (`ClaimTaken`, no fight). Its "nothing taken the next turn" is the same rule a second time. |
| `claim.rs` `taking_a_tile_that_cuts_the_claim_takes_the_cut_off_part_and_the_tile_joins_only_where_it_touches` | cut down to `a_taken_tile_touching_none_of_the_takers_land_is_nobodys_with_the_part_it_cut_off` | The stage holds the cut-off spur going unaligned and the tile joining the taker's claim where it touches. The half where the tile touches none of the taker's land (nobody's) is a branch no stage plays, so it stays. |
| `fight.rs` `an_army_that_ends_its_turn_on_a_rivals_land_takes_the_tile_without_a_fight` | retired | `army-takes-and-cuts-a-claim` holds the take, the `ClaimTaken` and `not fought`. |
| `settle.rs` `the_first_clan_to_settle_at_a_signpost_founds_a_settlement_and_the_signpost_goes` | cut down to `a_rivals_clan_founds_nothing_at_a_signpost_and_a_settlements_market_never_fades` | `settlement-founded-and-fed` holds the founding by a daughter clan, the signpost going and the settlement standing. A rival's clan founding nothing, the market that never fades and the town rule are details, so they stay. |
| `settle.rs` `clans_that_walk_to_a_settlement_pay_its_levy_into_its_store_which_spoils_and_is_capped` | cut down to `a_settlement_store_over_its_cap_is_cut_to_it_and_a_full_one_takes_no_levy_and_the_capitals_takes_none` | `settlement-founded-and-fed` holds the levy filling the store to its cap, spoiling and staying within it. The cut of an over-full store, a full store taking no levy and the capital's store taking none of a settlement's levy are edges, so they stay. |
| `stores.rs` `a_line_ends_at_the_nearest_store_that_holds_a_turn_of_food` | cut down to `an_empty_store_feeds_nobody_and_with_none_stocked_the_nearest_is_the_line` | `line-finds-another-store` holds a line ending at the nearer settlement store. The empty store and the no-store-holds-a-turn cases are edges, so they stay. |
| `stores.rs` `a_cut_line_looks_for_another_store` | kept | The stage cuts the line with a rival's zone; this test cuts it with a rival's land closed round the settlement, a different way a line is cut. |

The two tests moved back to Rust, in `core/tests/scout.rs`: `a_rival_army_on_a_scouts_tile_kills_it_on_the_turn_it_stands_there`
(from `scout-killed`) and `a_scout_outside_a_rivals_zone_walks_round_it_and_never_onto_a_held_tile` (from
`scout-walks-round`), each on a `Stage` of the JSON's map and orders.

`scout-errand`'s homing story had no Rust test: `scout_errand.rs` plays every retro map's first errand and
counts the scouts that live, and `scout_orders.rs` and `scout_routes.rs` read the routes and the trips off. It is now
`scout.rs` `a_scout_with_five_turns_in_its_pack_walks_to_its_store_once_and_builds_its_routes_trails`. Its stage
file is deleted.

New Rust test at the fix: `units.rs` `an_armys_march_wears_each_tile_it_steps_on_by_its_people`.
