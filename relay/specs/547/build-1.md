# build-1 (easel): the Reach control in the sweep, and main's control run

Read `relay/specs/547/spec.md` first: "The question, the scores and the control" and decisions 8
and 9. You change no rule. Your sweep is the control every later step reads.

## What to build

1. **`script::Reach`** in `engine/core/src/script.rs`, beside `Auto`: the M5 retro's two-rule
   player (`relay/retro/m5/game/reach.py` is the original, played through the text view). Each turn
   of `Phase::Main` with a led civ, through `World::act` so it is logged:
   - while the civ's armies standing on its capital (`kind() == Camp`, `home == capital`) have
     fewer than 4 people together (what `outlook::capital_line` sums), raise one warrior: into its
     lowest-id army that `validate` accepts `Order::Raise { n: 1, kind: Camp, fighter: Warriors,
     into: Some(id), at: None }` for, else a new army at the capital (`into: None, at: None`), else
     nothing;
   - when `outlook::claim_to(w, civ)` gives tiles, send `Order::Claim` with the civ's claim plus
     those tiles (sorted, deduped), as `cli/src/view_land.rs` builds "the claim in reach".
   The 4 goes in `data/game.rs` (or wherever the judge's numbers live) with a `note`: it is the
   retro script's number, not a rule.
2. **A fourth led run** in `engine/cli/src/sweep_led.rs`: `led_run` takes a player (planner, idle,
   Reach: an enum) instead of `auto: bool`. `LedGame` gains `reach: LedRun`; `map_led` runs the
   three in parallel per civ as it runs two now. `TotalLed` gains the Reach totals beside idle's
   (place changed, changes, lead changes, early, fell, won, mean Standing).
3. **Each civ's row**: the text report (`print_led`) prints, for each civ of each map, its Standing
   and place at the end led by Reach, by the planner and idle, and in the watched game (every civ on
   the AI: the map's own run; take its Standing at the end and the civ's place in it). The JSON
   carries the same. Keep the line short: `Red reach 89.5% #1 · AI 33.8% #1 · idle 28.2% #2 ·
   watched 30.1% #1`.
4. The sweep's `--json` keeps its keys; `judge --compare` reads two reports, so check it still
   reads them (`cli/src/compare.rs`).
5. A test in `engine/cli/tests/` (or `core/tests/`) that `script::Reach` on a staged world raises
   into the capital's army while it has fewer than 4 and sends a claim reaching a clan: a few turns,
   seconds.

## The control run

Build release and run `cargo run --release -p sansfiat -- sweep --judge --json >
../relay/specs/547/judge-main.json` and the text form into `relay/specs/547/judge-main.txt` (one run
each, or one run and derive the text if the CLI can; about 5 minutes each on the runner, wait on it
with one call). Then write `relay/specs/547/control.md`: the Reach row for Red on small 2, small 6
and medium 8 beside the retro's (89.5 / 51.7 / 51.9; AI-led 33.8 / 26.7 / 16.3), the Reach games'
lead changes, and the mean of each column over the 21 civs.

**Done:** the Reach rows land within a few points of the retro's on those three games (it is the
same player through the engine, not the text view, so small gaps are fine). A gap of tens of points
is a fault in the port: find it (compare a game turn by turn against `reach.py` on the same map,
`relay/retro/m5/game/play/p-small2-1.lines.jsonl` holds the retro's orders). `engine/check.sh`
passes. Commit `judge-main.json`, `judge-main.txt` and `control.md`.

Don't change any rule, the planner or the views. `engine/AGENTS.md` is near its 8 KB cap: if you add
to its sweep line, trim something first.
