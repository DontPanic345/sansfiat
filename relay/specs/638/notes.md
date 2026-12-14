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

## From build-2 (the views)

- **Reach line**: `outlook::army_clan(w, civ) -> Option<ArmyClan>` is `Reach.win` (part (b)); `ArmyClan { clan, home, people,
  army: Option<u32>, rival: Option<u32> }` and `.order()` gives `Order::Move{unit,to}` or `Order::Raise{n:1,..}`. Key: steps
  from the army plus 1 for a rival's clan, then lower home, then lower clan id; armies are every one but the largest on the
  capital (ties to the lower id); a home a rival army stands on, or no walk reaches, is out (`units::walkable_from`, a flood).
  With no army that reaches one: the same key from the capital, `army: None`, the raise order. Build-3's Reach player plays
  `reach(w, civ).win.map(|a| a.order())`. On small 2 at the pick the line says "raise a warrior to win clan 2 at (-13, 0)":
  clan 2 is nearer the capital than 429 by the key.
- **Text view**: `won::whose(w, id, me)`, `won::joined`, `won::freed_on` (core/src/won.rs) read a clan's reason from its last
  `ClanJoined` (no join: "since founding"). The clan line says it in place of "on your land"; the unaligned list adds the
  freed text, and clans freed by or from the led civ outside its market's reach are listed after it.
- **Page**: the view's clan row has `reason` (`army|gift|trade|founding`, null unaligned), `joined_on`, `freed` (the civ),
  `freed_on` and `freed_from`. (`since` on a clan row is its walk's, not the join's.) The clan panel's `Civ` tooltip is the
  `whose` words, and an unaligned freed clan has a `Freed` row. The feed's `mine` takes a `clanFreed` whose `other` is the led civ.
- **Stage**: `ArmySpec.another: true` makes a camp of its own beside the civ's first (a stage civ otherwise has one army,
  `Stage::army` moves it). `won.mjs` uses it for its second, third and fourth Red armies; a staged scout with `pack: 0`
  wanders off a clan's home, so `won.mjs` gives it a pack and a `dest` on the home.
- `WON_DEBUG=1 node www/play/won.mjs` dumps the units and clans after the first turn.

## From build-3 (the judge)

- `script::Reach::orders(w)` (core/src/script.rs, beside `Auto`): rule 1 raises one warrior into the largest army
  whose home is the capital while it has under `REACH_GARRISON` (4) people, or a new army at the capital when there is
  none; rule 2 plays `outlook::reach(w, me).win.map(|a| a.order())`. With only the capital's army the part names a raise,
  so the Reach player's second army is a fresh raise at the capital, which the next turn's part sends at a clan. No other order,
  and no `SetGift`: `story reach` does not set gift 0 as the war stories do (the sweep's Reach run gives none either).
- `sansfiat story reach --seed N --size S --civ K --save F [--turns N]` (default small 2 civ 1, to the end). One game, small 2 civ 1,
  is 1.6 s; `judge` on it 4.7 s. Its output is in `relay/specs/638/reach.md`.
- Clan motion: `core/src/judge_clans.rs` (`ClanMotion { won, freed, freed_from, gift, trade }`, `Clans::of(events)`),
  `Scores.clans { civs, total }`, read from the events after the pick: `ClanJoined` by army/gift/trade for the joiner,
  `ClanFreed` for the freer (`freed`) and the civ it was freed from (`freed_from`, the event's `other`). `judge FILE` prints
  the led civ's motion (game / control / idle) and every civ's, game and control.
- Sweep: `LedGame { civ, auto, idle, reach, unled }`; `LedRun.motion` is the led civ's own motion in that run; `Unled { standing, rank,
  motion }` is the map's all-AI run at its `Over` turn (`map_led` takes that world and its scores). `TotalLed` carries `reach_*`
  (rank changes, lead changes, early, fell, won, standing), `reach_over_auto` (Reach's Standing less the planner-led civ's),
  `reach_ahead_of_auto`, and `motion_{auto,idle,reach,unled}` summed over the led civs. The text prints a row a civ
  (Reach, AI, idle, unled: Standing and place), then per map three clan-motion lines (unled, Reach-led, AI-led), then the totals.
  `led_run` leads by `Who { Ai, Idle, Reach }`. A sweep makes 9 led games a map now instead of 6 (three civs): time about 1.5x
  the led part. The sweep was not run here; the ignored `sweep_judge_json…` test reads the new keys.

## From build-4 (the planner)

- The clan part of the planner is `core/src/units/ai_clans.rs` (targets, parties, the capital guard, `claim_plan`, `land`); `ai.rs` is
  624 lines. Numbers are in `PLAN` (`core/src/data/units.rs`): `party`, `parties`, `defend`, `edge`, `answer`, `guard`, `sortie`,
  `low`, `worth`. Each army's planner note names the clan and why; the engine's own notes (line, hunger, marching) are written
  after it in the same turn, so the newest planner note is not the newest note: `relay/specs/638/sample_notes.py FILE` prints the
  newest non-travel note of every camp every 20 turns (small 2: `sample_small2.txt`).
- `sansfiat story auto` plays `script::Auto` (the planner through the player's door): the AI-led control beside `story reach`.
- Readings, findings and the bench are in `canvas.md`. Open for build-5's sweep: frees need contact (medium 8, 9, large 8's civ 1599
  free nothing: a rival's clans lie beyond a party's pack), small 2's border clans change hands 3-4x the base's rate, and a capital
  falls on small 3 as in the base. `army.mjs` stages an army of 8 that marches onto the rival's capital because the AI now takes its
  army home when a rival nears.
- `check.sh` whole passes at this commit (9 min 44 s on the runner).

## From build-5 (the readings)

- `readings.md` has each line's verdict on top; the long runs are `sweep-piece.json.gz` / `sweep-base.json.gz` (`gunzip -c`, then
  `sansfiat judge --compare`), `readings.py` (events, D3 claim cases, D6 answers, the armies' reasons; ~8 minutes on the runner, four
  `sansfiat inspect` calls at a time) and `page-small2.mjs` (run from `engine/`: `node ../relay/specs/638/page-small2.mjs`, ~40 s; it
  starts its own `live.mjs` pages and writes `page.md` and three shots).
- Findings (no engine code changed): a freed clan is almost never answered by the civ it was freed from (9 of 100 with an army within 15
  hexes, `readings.md` D6); the Reach player's lone trek to a rival's clans starves (from Red's capital on small 2 the nearest Blue clans are
  12 to 14 hexes, 24 steps away; three raised warriors starve before they arrive) and on medium 9 and large 8 it wins 4 clans a game;
  medium 8's Blue never raises an army; the judge's `land_joins` still counts a clan joining the civ whose land its home is on, by any cause.
- Repro for the Reach trek: `node ../relay/specs/638/page-small2.mjs`, `page.md` Part 1: armies 490, 514 and 537 never reach their Blue clans.
- The page script uses live.mjs's own HTTP door (`POST {cmd, args}`), so it needs no change to live.mjs; `lead` fails while the pre-game
  still runs on the page, so the script waits for "Pre-game over" first.
