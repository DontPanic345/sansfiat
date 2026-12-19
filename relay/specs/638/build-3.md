# #638 build-3 (easel): the judge's Reach control

build-1 made a clan won by the army on its home (`ClanJoined` with `By::Army`, `ClanFreed`) and
took land out of Standing; build-2 made the Reach line name the army that wins the nearest clan,
with its order (`outlook::reach`). You give the judge the Reach player and count clan motion. Read
`relay/specs/638/spec.md`, The judge: it is settled.

## What to build

1. **`script::Reach`** (`core/src/script.rs`, beside `Auto`): the led civ's orders for a turn, in
   `Phase::Main` only, through `World::act`: (1) while the army holding its capital (the largest
   army whose `home` is the capital, ties to the lower id) has under 4 warriors, or there is none,
   raise one (`into` that army, else a new army at the capital); (2) the order the Reach line's
   army part names (`outlook::reach(w, me)`): its move, or its raise. Refusals are ignored. No
   other order. This is `relay/retro/m5/game/reach.py`'s two rules on the new line.
2. **`sansfiat story reach --seed N --size S --civ K --save F [--turns N]`** (`cli/src/story.rs`,
   USAGE in `main.rs`): plays the retro map with civ K led by `script::Reach` and the AI on the rest,
   to the end or N turns past the pick; the save is a normal save `judge F` scores and `play --game
   F` resumes.
3. **The sweep's fourth control** (`cli/src/sweep_led.rs`): `led_run` takes who leads (AI, idle,
   Reach); `map_led` runs all three per civ in parallel; `LedGame` carries `reach`; `TotalLed`
   carries Reach's doubt, ends, won and Standing as it carries idle's, and Reach's lead over the
   AI-led civ. The text gives one row per civ: its Standing and place at the end for Reach, AI-led,
   idle, and the unled game (the map's all-AI run, `MapJudged`'s Standing at the end for that
   civ). The JSON carries the same.
4. **Clan motion** (`core/src/judge*.rs`, the module that fits; split rather than grow a file past
   600 lines): per civ over the judged turns, clans won by army, clans its armies freed, its clans
   freed by a rival, and joins by gift and by trade, read from the events. The sweep's text (a line
   per map), the totals, and `sansfiat judge FILE` print them beside the control.
5. A test that `script::Reach` keeps four warriors on the capital and walks a second army to the
   clan the Reach line names on a staged world, and a CLI test that `story reach` writes a save
   `judge` reads.

Run one `story reach` game on small 2 civ 1 and `judge` it, and put its output in
`relay/specs/638/reach.md`. Don't run the sweep: build-5 does. `check.sh` whole, once.

## What later steps rely on

- build-4 (the AI) reads its games with `story reach` and `judge` one map at a time, and the clan
  motion lines.
- build-5 runs the sweep with the fourth control.

## The lines you own (from `checks.md`, word for word)

- D8: `sweep --judge` runs the Reach player as a fourth control. Each civ's row gives its Standing
  and place beside the AI's, idle's and the piece's.

## Done

`check.sh` passes; `sansfiat story reach --seed 2 --size small --civ 1 --save F` and `sansfiat judge
F` run and print the clan motion; `sweep_led.rs` compiles the four columns (build-5 runs it).
