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

## From build-1 (the rule)

- The `win` step is `core/src/won.rs`, after `claim` in `TURN`. `leaning::come` (now `pub(crate)`, no
  `quiet`) joins an unaligned clan; `won::free` unaligns a rival's and sets `Clan.freed`. Founding's
  join is `leaning::founding_claim` (quiet, no event, a note only); `By::Land` is gone.
- `SAVE_VERSION` is 35. Pins in `cli/tests/save.rs`: seeds 1/2/3 at 290/279/308 = `209dd2aaf95d0a39`,
  `307307248c6ed6ca`, `b724d8f25ca749ec`; led seed 2 at 300 = `82be13b72271c02c`; its state digest
  `9e7084eb9318651b`. Standing at the pick on small 2 is the base's (Red 21.5%, Blue 21.2%, Gold 8.4%).
- Standing: `stats::Parts { clans }` only. `judge_scores`' `on_land_200` and `CivStanding.land_200`
  are gone, so are the sweep's `on land` text and `SoloGain.land`; the ignored `sweep_judge_json…` test
  in `cli/tests/judge.rs` is updated for that but was not run (minutes).
- **Outlook, for build-2**: the claim part (b) of the reach line is gone entirely: `outlook::claim_to`,
  `ClaimTo` and `Reach.claim` are deleted, and `view_land::claim_orders` no longer offers "the claim in
  reach". `Reach::any` is gift or army. The `reach_line`'s none-case says "an army of yours ending its
  turn on its home wins it". Build-2 adds the army part. The text view's clan line "(a home on your
  land makes a clan yours)" and "or at once when your claim covers their home" and the claim order's
  "a clan whose home is on it is no longer yours" are already gone; the per-clan "yours: won by…"
  lines are build-2's.
- **Feed/page, for build-2**: `clanFreed` has a placeholder in `www/feed.js` (icon, label), the sound
  map (`sounds.json`, reusing clan-left) and `check.mjs`'s KINDS; the page's Standing tooltips (panel,
  bar) lost the land part. The feed text comes from the engine's event text.
- The alert for `ClanFreed` is for the civ it left (`world.rs` `alert_key`, `other`). Build-2 may
  want the freer's own too ("the led civ's own clan freed" is an alert in the spec).
- `inspect`: a clan's extra field `land` is the tile's civ; its own `civ` and `freed` are in `state`.
- A fall now ends with the taker winning the capital's clan the same turn (D-1): `siege-and-fall`'s
  turn-4 hold reads the capital's clan as the taker's, not unaligned.
- Stage tests: `army-wins-a-clan` and `nobody-wins-a-shared-home` (written by
  `relay/specs/638/gen-army-wins.py`). The stage's clans U/K are small and U merges away around turn 7;
  the test reads K for "stays won". An army moves three open-plains tiles a turn. In the shared-home test
  two 8-warrior armies, one a side of the tile, fight and Blue retreats on turn 6, so Red wins the
  clan the turn the fight clears.
- A tile a claim covers over a civ's clan no longer changes the clan; a civ's clan off its land
  still leaves by `leave_run` turns drawn. The `lean` step no longer pins a civ's clan's leaning to
  `LEANING.join` on its land (that was `leaning::land`), so a civ's clan on its land fades like any
  and only the leave rule skips it.
