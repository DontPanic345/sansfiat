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

- `won::step` (`core/src/won.rs`) is the `win` step right after `claim`. It reuses `leaning::come`
  (now `pub(crate)`, no `quiet`), which clears `freed`. Founding's join is
  `leaning::founding_claim`, built on the same `align` helper. It isn't gated by `Config.fight`:
  the spec gates it only on `playing()` and `is_out()`.
- A freed clan: `Clan.freed = Some(civ)`, leanings and gifts cleared, `ClanFreed` (`civ` the freer,
  `other` the civ it left), an alert for `other`. Stage fact `clanFreed {at, civ}`: with a civ, the
  clan is unaligned and freed by it; with `civ: null`, freed by nobody, whatever its civ.
- `SAVE_VERSION` 35. Pins in `cli/tests/save.rs`: 1/290 `209dd2aaf95d0a39`, 2/279 `307307248c6ed6ca`,
  3/308 `b724d8f25ca749ec`, 2/300 led `82be13b72271c02c`, state `9e7084eb9318651b`.
- Standing has one part: `stats::Parts { clans }`. Gone from the judge's JSON: `on_land_200`,
  `CivStanding.land_200`, `SoloGain.land`, `TotalSolo.land`; from the page's view, `standing_land`.
  `judge --compare` against the base shows those as missing on one side, nothing more.
- `inspect` on a clan: top-level `civ` and `freed` are the clan's own, `land` the tile's civ.
- For build-2: `outlook::reach` leaves `claim: None` (part (b) says nothing until you replace it);
  `claim_to` still works and `core/tests/outlook.rs` reads it. `view.rs`'s clans line lost
  "a home on your land makes a clan yours" for a stopgap sentence; `view_land.rs`'s reach order
  never prints now. Still yours to reword: `www/panels.js` `whose()` (it says a claim covers a clan),
  the Reach tooltip, `outlook.rs`'s "no claim joins its home" line, `view.rs`'s other clan lines.
- Tests moved: `siege-and-fall` turn 4 now holds the capital's clan as Red's (the taking army wins
  it the turn the capital falls, spec D-1). `cli/tests/play.rs`'s reach-order test became "no claim
  is offered for a clan; the claim order is accepted and moves nothing". The rest are listed in
  build-1's result.
- A capital's own clan (`civ.clan`) can be freed if an army stands on its home off the capital
  (D-9). Nothing breaks: `markets.rs` reads the civ link through `c.civ`, `repair` only fires
  when the clan is gone. Worth watching in build-4's games.
- One game on small 2, every civ on today's AI, 200 turns past the pick: 9 clans joined by army,
  10 freed, 1 joined by gift, 1 left by gift (the base: 30 joined and 8 left by land). So the
  current planner already wins some clans by walking over them.
- The stage tests are written by `gen-army-wins.py` and `gen-shared-home.py` here (each takes the
  output path), on `relay/specs/546/stagegen.py`. In `army-wins-a-clan` the claimed clan sits at
  (-2, 1), three steps off Red's market: at (-5, 1) it leaned to Red by trade and joined in about
  nine turns, which muddied the picture.

## From build-2 (the views)

- `outlook::army_clan(w, civ)` is the Reach line's army part (b), in `Reach.clan` (`ArmyClan { army,
  clan, home, people, rival, order }`); `outlook::capital_army` is the army it leaves out. `ClaimTo` and
  `claim_to` are gone. Reachability is `units::reachable` (`paths::flood`, now `pub(crate)`), one
  flood per army. With no army free, `army: None` and the order is `Order::Raise { n: 1, .. }` from the
  capital; a clan no army (or the capital) can walk to, or with a rival army on its home, is never named.
- Small 2 as Red at the pick: "in reach: raise a warrior to win clan 2 at (-13, 0)". Clans 2 and 429
  are both 6 steps from the capital (-8, -6), and the key breaks the tie on the lower home (57 < 307).
- `won::came(w)` reads, in one pass over the events, every clan's latest join (`by`, turn) and latest
  freeing (turn, the civ it left). The text view, `web/src/lib.rs`'s view rows (`came`, `came_turn`,
  `freed`, `freed_turn`, `freed_from`) and the panel read it. `By::key()` gives `army`/`gift`/`trade`.
- The text view's unaligned list puts first every clan freed by the led civ or freed from it, wherever
  it lives, then the market's. The feed's `about` counts a `ClanFreed` whose `other` is the led civ, and
  so does the page feed's `mine`.
- The page's Civ row reads "Red (yours): won by your army on turn N" / "Red (yours) since founding" /
  "Blue: won by gifts on turn N"; its tooltip is the rule. A freed clan has a `Freed` row: "Freed by you:
  one more turn with an army on its home makes it yours" (or "…makes it Blue's").
- `StageSpec.ai` (`Option<bool>`, `None` on) sets `Config.ai`: `won.mjs` sets it off, so Blue's army
  holds still and build-4's AI can't change what the script reads. A stage gives a civ one army
  (`Stage::army` moves the civ's camp), so `won.mjs` raises its marching army through Raise….
- `clanFreed` has a feed kind (⚑) and reuses `clan-left.ogg` in `assets/sounds.json` (`art.mjs` needs
  a file for every kind).

## From build-3

- `script::Reach` (core/src/script.rs) gives no gift order; `story reach` alone among the stories leaves the gift as it is. The guard number is `JUDGE.reach_guard` (4).
- Clan motion is `judge_clans` (core/src/judge_clans.rs): `Scores.clans.civs[]` with `won freed lost gift trade` per civ, read from the events after the pick. `judge FILE` prints a `clan motion civ N (game / control / idle)` line per civ, with the led one marked `(led)`.
- The sweep: `LedGame` has `auto`, `idle`, `reach` (each a `LedRun` with the led civ's `clans`) and `unled` (Standing and rank at the end of the map's all-AI run, and its clans). `TotalLed` adds `reach_*`, `unled_standing`, `reach_over_auto`, `reach_ahead_of_auto` and `clans_{reach,auto,idle,unled}` sums. The led part of the sweep now plays three games per civ, not two, so it takes about half as long again.
- Reading for build-4: `relay/specs/638/reach.md` (Reach 46.9% vs AI-led 32.9% on small 2 civ 1).

## From build-4 (the AI)

- The clan part of the planner is `core/src/units/ai_clans.rs`. It has:
  - `targets`: a clan home per aim (Win, Back, Hold, Free, Defend);
  - `assign`: a party to each home, best first;
  - `party_store`: where the next party is raised;
  - `send`: each party's turn;
  - `idle`: a party with no target disbands at home;
  - `feed` and `go`, which `direct` also uses.

  `ai.rs` keeps the first army (`units::camp`, the lowest id). Its new step 2 holds the capital
  while a rival army is within `PLAN.watch`. The numbers are `PLAN.guard … keep` in
  `data/units.rs`.
- `units::camp(w, civ)` is "the first army". Code that reads "the civ's army" through it now reads
  only that one, while a civ may have up to three parties beside it.
- `Paths` caches a bounded cost flood per start tile for the turn (`paths::in_walk`, `PLAN.walk`
  turns of `UNIT.labour`).
- `sansfiat story auto` plays the led civ by `script::Auto` (the AI-led civ) and leaves its gift
  as it is. With `judge FILE` it gives AI-led against all-AI and idle; `story reach` gives the
  Reach player.
- `relay/specs/638/canvas-read.py` counts clan motion per civ from `replay F --events-json` or
  `run --events-json`: won (and won back), freed, lost, answered, taken by the freer.
- Bench (`bench --size large 8 --after 50`): the base is 36.5 ms a turn and build-4 is about
  40.3. The planner itself adds about 1 to 1.5 ms (timed by part: targets 12 ms, parties 37 ms
  over 50 turns). The rest is the game running more armies.
- A civ whose levy can't fill a pack raises no party. Blue on small 3 and on medium 8 is like that.
  Its first army then sits on its capital (the watch), and it wins next to nothing all game.
- Page scripts that stage a rival army and expect it to stay put need `ai: false`. `army.mjs`
  needed it: the AI's first army now goes home to hold its capital while a rival army is within
  8 steps.

## From build-5 (the readings)

- `readings.md` and `page.md` hold the readings; `readings.py` and `page-small2.mjs` make them. The sweep JSONs are
  `sweep-piece.json.gz` and `sweep-base.json.gz`; `sweep-compare.txt` is `judge --compare base piece`.
- `live.mjs list clans` gives where a clan is, not its home: use `inspect('#id').at` for the home.
- A freed clan can move its home the next turn ("moved its home to the middle of its land"): an army standing on the
  old home then wins nothing until it follows. On small 2 led as Red, clan 528 was freed on turn 304 at (-6, 3), moved
  to (-5, 2) on 305, and joined Red on 306 once the army followed. Not a bug, but the panel's "one more turn makes it
  yours" can mislead for a turn; a later designer may want the freed line to name the home.
- The Reach line after Raise… of one warrior at the capital still says "raise a warrior": the new army is
  `capital_army` and so never the Reach line's army part (build-2's rule). A player who raises the warrior the line asks
  for is told to raise another.
- A lone warrior sent 5 or more turns from Red's capital on small 2 is cut off and starves within a few turns; Blue's
  clans are 13+ steps away early, so the page script waits for one within 6 turns' march.
- D3 on medium 9 and large 8 and D6's "within 5 turns' walk" were not read: each replays the save per inspect.
