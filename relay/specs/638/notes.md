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

## build-2 (the views)

- `outlook::army_clan` (type `ArmyClan`, `Reach.clan`; `ClaimTo` and `Reach.claim` are gone): the army not holding the capital
  that wins a clan soonest by key (steps + 1 for a rival's clan, home, clan id; army id last); the order is a JSON string in
  the struct (`{"type":"move","unit":U,"to":T}` or `{"type":"raise","n":1}`) so build-3's Reach player can parse or reuse it.
  With no free army (or none that reaches a clan) it names the clan nearest the capital and the raise.
  `units::reach_map(w, from)` is the public flood fill the reach test uses.
- On small 2 at the pick the raise names clan 2 at (-13, 0), not 429: both are 6 steps from the capital and clan 2 has the lower home.
- Page: the view's clan row has `why` (`army|gift|trade|founding`, civ'd clans), `joined_turn`, `freed_turn`; the clan's own
  `since` is the settling turn, so the join turn is not `since`. Panel rows: Civ (rule tooltip), Whose, Freed.
- `won.mjs` stages one Red army per civ (a stage has one camp a civ), so the shared-home check is a second stage where T is an
  island with Red's and Blue's armies on it (the AI otherwise walks Blue's army away).

## build-5 (the readings)

- Files: `readings.md` (the verdicts on top, then the sweep tables and the event readings), `readings.py` (`python3 -I`; `--tables`
  for the sweep part from the two gzipped JSONs), `page-small2.mjs` and `page.md`, `sweep-piece.json.gz`, `sweep-base.json.gz`.
- Found, no engine change made: a clan the Reach line points at beyond a pack's walk can't be won by one warrior. At the pick on
  small 2 the nearest rival clan to Red's capital is 17 steps (Gold's) and a warrior's pack carries about 12, so a Reach player
  never frees a rival's clan before the rivals' land has grown toward it (S2 waits 40 turns). It is the "needs a rule: a longer
  pack or a way to feed a party abroad" build-4 named for medium and large; small 2 has it too.
- Found: the AI answers few freeings of its clans (9 of 40 it could reach, `readings.md` D6): its armies are keepers or parties
  on their own trips; nothing sends an army back to a clan just freed. A planner step for it is the next change to D6.
- `inspect --turn N` shows the world as turn N begins (what turn N-1's step did): an event stamped T is seen at `--turn T+1`. Its
  help says "at the end of turn N". `readings.py` reads it that way.
- Clans merge: a clan an army is marching to (or a freed clan) can be gone the next turn (`clanMerged`); the page script re-aims.
