# #638 notes

For the builds:

- `relay/specs/638/base.md` holds what the spec ran on the base: clan motion per retro map (all by
  the claim) and what the founding claim brings at the pick.
- Civ ids are not 0..2: small 2's are 453 (Red), 454 (Blue), 455 (Gold). `play --civ K` is 1-based.
- A whole small game, 200 turns past the pick, is about 2 s (`sansfiat run`); `sweep --judge --json`
  about 4 minutes (#546's notes).
- `leaning::land` is called from five places: `lean`, `Order::Claim`'s apply, `claim::step`,
  `settle.rs` and founding (`civs.rs`). Only founding's stays (spec D-3).
- Stage clans on bare flats starve: give a clan to win food on its tiles (`relay/specs/546/notes.md`).
- `inspect.rs` gives a clan an extra `civ` that is the tile's civ, not the clan's: build-1 renames it.

## build-1 (the rule)

- `won.rs` `win` runs after `claim`. A civ's capital falling leaves its clans unaligned and the
  taking army wins the capital's clan the same turn (`siege-and-fall` now holds the clan at the
  capital as the taker's, the other clan unaligned).
- `leaning::land` is now `leaning::founding_claim` (quiet, `By::Founding`, only in `civs.rs`'s
  founding). `By::Land` is gone; `By::Founding` is new and is never emitted as an event. `come` is
  `pub(crate)` and clears `freed`. Standing at the pick on small 2 is the base's (21.5 / 21.2 / 8.4).
- `lean`'s leave rule is unchanged: a civ's clan whose home is on its own civ's land is never drawn
  away; one off it leaves when drawn `leave_run` turns.
- `outlook::claim_to` is gone and `Reach.claim` is always `None` (the type `ClaimTo` stays for
  build-2 to remove or replace). The reach line's "nothing" wording says an army ending a turn on a
  clan's home wins it. The text view's claim line no longer offers "the claim in reach", and the
  "a home on your land makes a clan yours" and "or at once when your claim covers their home"
  phrases are out of `view.rs`.
- Left for build-2: `www/panels.js` `whose()` still words a clan's reason by land and claims, and
  the Reach tooltip still says "a claim that joins a clan's home"; `view.rs`'s per-clan "on/off your
  land" lines.
- Digest pins (`cli/tests/save.rs`, version 35): seed 1 t290 `209dd2aaf95d0a39`, seed 2 t279
  `307307248c6ed6ca`, seed 3 t308 `b724d8f25ca749ec`, seed 2 lead t300 `82be13b72271c02c`, state
  `9e7084eb9318651b`.
- `nobody-wins-a-shared-home`: Red and Blue armies of 6 meet on the clan's home at turn 1 and fight
  to turn 4; Blue retreats at turn 5 and Red wins the clan that turn. The scout stands on its clan
  at turn 1 only (it walks off after), so that clan is held unaligned every turn but the scout is
  not asserted to be there.
- Stage quirk: in `army-wins-a-clan` a turn 8 would see Blue's capital clan divide a daughter onto
  Red's capital, where Red's army frees it: the test ends at turn 7.
- Standing's `land_200`, `on_land_200`, `SoloGain.land`, `TotalSolo.land` and `standing_land` are
  gone; JSON readers of the sweep lose those keys.
