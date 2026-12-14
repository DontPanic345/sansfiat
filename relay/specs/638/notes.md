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

## build-1 (easel): for build-2 to build-4

- `won::step` (`win`, after `claim` in `TURN`) reuses `leaning::come` (now `pub(crate)`, no `quiet` argument). `Clan.freed`, `ClanFreed` and `By::Army` are as spec.md has them; `ClanFreed` is an alert for both civs it names.
- Founding keeps its join as `leaning::founding_claim` (quiet, writes its own note); `By::Land` is gone.
- `outlook.rs`: claim part (b) is deleted whole (`ClaimTo`, `claim_to`, `Reach.claim`, `claimable`), not left for build-2 to replace. `Reach.any` is gift or army. The nothing-in-reach line says "an army that ends its turn on its home wins it" in place of the claim reason. `cli/src/view_land.rs` lost the "claim in reach" order line. Build-2 adds the army part.
- Text view (`view.rs`, `view_land.rs`): only the false claims about claims were cut ("a home on your land makes a clan yours", "or at once when your claim covers their home", "a clan whose home is on it is no longer yours"). The clan lines' words are build-2's.
- Judge: `Parts` is `{clans}`; `CivStanding.land_200`, `StandingScores.on_land_200`, `SoloGain.land` and the sweep's "on land" words are gone. `MotionScores.land_joins` / `land_wait` are still counted from `ClanJoined` against a clan's tile civ; with no join by land they read near 0. Build-3 replaces the motion counts.
- Digest pins (`cli/tests/save.rs`, SAVE_VERSION 35): seeds 1/2/3 at 290/279/308 `209dd2aaf95d0a39`, `307307248c6ed6ca`, `b724d8f25ca749ec`; led seed 2 at 300 `82be13b72271c02c`, its `--state` `9e7084eb9318651b`.
- Stage test facts: `clanFreed {at, civ}` is true while the clan is unaligned and freed by that civ.
- Stage tests need Red's store at 0 (`store0`) so no gift leans the claimed clan to Red inside 8 turns; with a store, the claimed clan joins by gifts at turn 8. Armies move 3 tiles a turn on the stage's flats. In `nobody-wins-a-shared-home` two 12-warrior armies fight on the clan's home; Blue's retreats on turn 5 and Red wins the clan that turn.
- `siege-and-fall.json`: its last hold now has the clan at Blue's capital Red's (Red's army stands on it: D-1), the other Blue clan still unaligned.
- Tests changed: `core/tests/claim.rs` (levy test sets the civ by hand; the Standing test says an unaligned clan on the land adds nothing), `leaning.rs` (the land-join, claim-order and tile-taken tests now say the claim brings no clan and a tile taken leaves the clan; the never-leaves test sets the clan's civ by hand; a freed-clan-joins-by-gifts test added), `exchange.rs` (two levy setups set the civ by hand), `outlook.rs` (the claim-reach test is now "a claim brings no clan"), `cli/tests/play.rs` (the claim-order test no longer follows a reach order that brings a clan; unused `standing` helper removed), `core/tests/save.rs` and `cli/tests/save.rs` (version, pins), `www/check.mjs` (version, parts, list), `www/play/tests.mjs` (list), `www/play/civ.mjs` (Standing tooltip). `AGENTS.md` names `won.rs` (8190 of 8192 bytes).

## build-2 (easel): for build-3 and build-4

- `outlook::army_clan(w, civ) -> Option<ArmyClan {army, clan, home, people, rival, order}>` is the army part (`Reach.army_clan`; `Reach.any` counts it, raise case too). Key: hex steps from the army's `home` (from the capital for the raise) plus 1 for a rival's clan, then lower home, then lower clan id; only homes `units::reachable_from` (a flood over `path_between`'s steps) reaches and no rival army stands on. The capital holder (largest army with home = capital, lower id on ties) is left out. `order` is the JSON string. On small 2 as Red at the pick the raise names clan 2 at (-13, 0), not 429: both are 6 steps off and 2 has the lower home tile.
- `won::whose`, `won::joined`, `won::freed_turn` word a clan's civ and reason from the events; the text view and the page view (`freed_turn`, `why {by, turn}` on a clan row) use them.
- `www/play/won.mjs`: the stage keeps one camp per civ, so Red raises six one-warrior armies as a capital guard (else Blue's AI walks in); Blue's army leaves its clan on its own, so the contested step is checked only if Blue is still there (it was not in the last run), the stage test holds the rule. `inspect` of a clan puts the civ under `.state`.
- New sound name: `clanFreed` in `sounds.json` (file name only, as the others).

## build-5 (readings)

- `readings.md` has the verdicts; `readings.py` reproduces its tables; `page-small2.mjs` writes `page.md` (needs `engine/build-web.sh` first).
- Finding: on small 2, small 6 and medium 8 no army's notes ever say `goes to win/free clan`, `defends clan` or `keeps its capital`
  (0 in every 4th turn over 200 turns): `direct()` in `units/ai.rs` takes the older steps (march on a capital or a rival army,
  forage, home) before `ai_clans::goal`. Clans change hands by army anyway (87 joins on the seven maps), by armies passing and standing.
- Page march: one army, even ten warriors with Keep 45 and a store of 50, arrives 13 steps off at 1.0 people; Blue's army beats it off a freed clan.
