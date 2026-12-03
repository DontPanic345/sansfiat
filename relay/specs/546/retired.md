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
