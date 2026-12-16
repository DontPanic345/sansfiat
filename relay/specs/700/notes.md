# #700 builder's notes

- `units/ai.rs` is 660 lines with `ai_clans.rs` beside it; the next piece that grows the planner
  splits `direct` (its six steps) out of `ai.rs`.
- The ring (`units::ring`) is about two steps on bare land: a clan reach read off it leaves most
  clans out, so `units::clan_reach` (two turns' march of a store) is what the Reach line, the text
  view and the planner use for clans. `army_to` (rival land) still reads the ring.
- The planner chased a far capital with any party (step 3's `party ||`), back and forth to fill its
  pack; a far capital now waits until no clan is in reach. The ping-pong itself (a party turning
  back to fill its pack each time `outweighs` flips) is still there for far capitals.
- A staged page game runs the AI for the civs it doesn't lead (`Sim.stage` has no AI switch);
  `stand.mjs` puts the rival across a strait so its armies can't reach the clans.
- `sweep_led` plays the AI's game once per map (no civ led) and reads every civ's row from it.
