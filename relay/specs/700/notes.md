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

## build-1

- `inspect` on a clan has a top-level `civ` that is its home tile's civ (`inspect.rs` line 67),
  next to `state.civ`, the clan's own. Now that land makes no clan anyone's, the two disagree often
  (clan 10 on small 2: `civ` null, `state.civ` Red). A reader takes the top-level one for the
  clan's civ. Renaming it to `tileCiv` (and reading `state.civ` wherever a script wants the clan's)
  would end the confusion.
- An army left standing on a clan's home two turns from its store starves there (small 2, army 459,
  282 → 298). Neither the Reach line nor the army's panel tells the player to bring it home once the
  clan is won.
