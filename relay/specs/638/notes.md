# #638 notes

For the builds:

- `relay/specs/638/base.md` holds what the spec ran on the base: clan motion per retro map (all by
  the claim) and what the founding claim brings at the pick.
- Civ ids are not 0..2: small 2's are 453 (Red), 454 (Blue), 455 (Gold). `play --civ K` is 1-based.
- A whole small game, 200 turns past the pick, is about 2 s (`sansfiat run`); `sweep --judge --json`
  about 4 minutes (#546's notes).
- `leaning::founding_claim` runs from `civs.rs` at founding (spec D-3).
- Stage clans on bare flats starve: give a clan to win food on its tiles (`relay/specs/546/notes.md`).

## Build-1 readings

Chrome ran `www/play/tests.mjs` and `www/play/civ.mjs` first. Both stages held on the Tests screen.
The civ script claimed an unaligned clan's home (7 → 8 tiles), saw its `land` become Red with
`civ: null, freed: null` in `game.inspect`, and read the same Standing before and after. Its
Standing tooltip names aligned clans and units.

The small 2 page at the pick, turn 281, gave these shares. Each share matched the sum of the
civ's clan and unit populations divided by the page's total population, within 1e-12.

| Civ | Standing | Benchmark base (`base.md`) |
|---|---:|---:|
| Red (453) | 21.5% | 21.5% |
| Blue (454) | 21.2% | 21.2% |
| Gold (455) | 8.4% | 8.4% |

| Line | Build-1 verdict and reading |
|---|---|
| AC1 | Met. `army-wins-a-clan` has Red's army arrive at U and win its unaligned clan on turn 1. |
| AC2 | Met. V is freed by Red on turn 2, stays freed while Red steps away on turn 3, then joins Red and clears `freed` on turn 4. The core units test also wins a freed clan on consecutive win steps. |
| AC3 | Met. Both U and V stay Red's through turn 7, with the army off both homes on turns 5–7. |
| AC4 | Met. C is claimed yet remains unaligned for all seven turns. Chrome sees the same separation on the civ panel's claim case. The source scan finds zero `By::Land` or `leaning::land` references. |
| AC5 | Met. Both armies stand at X on turns 1–2 and the clan stays unaligned. The scout's clan stays unaligned for all three turns. Blue retreats on turn 3 and Red wins X that turn. |
| AC6 | Met. The core Standing test compares aligned clans plus units over everyone, with an unaligned clan on Red's land, and raising leaves the share unchanged. The small 2 page values above match the base. |
| AC7 | Met. The Tests screen lists both stages and every hold passes. |
| D1 | Met. The stages resolve arrival and retreat in the same turn. The core units test frees and wins two clans sharing a home in id order, leaves a third in the zone alone, and records no new event for the already aligned clan. |
| D2 | Met. The stage holds after departure, and the clan allegiance writes are in founding, division, stage setup, leaning, falling and winning. |
| D3 | Met. The claim-step test sees Blue take the tile while the clan stays Red's and emits no clan event. The D3 check now uses a cut-off tile for the full-turn case, because an army on the taken home acts separately in `win`. |
| D4 | Met. The freed-clan test starts from cleared leanings, gifts and drawn state. Without gifts the clan stays unaligned. Red's gifts bring it back at `LEANING.join`, clearing `freed` and emitting a gift join. |
| D5 | Met. The same Standing arithmetic and raise check as AC6. The source scan finds zero Standing-land readers. |

The readings above cover the build-1 rule and its support. The `won.mjs` views and S2 campaign
proofs in `checks.md` belong to builds 2 and 5.

### Tests adjusted for the rule

- `core/tests/save.rs` uses `SAVE_VERSION` when checking field order and version refusal text.
  The first `check.sh` attempt stopped at its three assertions that still expected 34.
- `cli/tests/save.rs` pins version 35 and all five new digests, listed below.
- `core/stage/siege-and-fall.json` expects Red to win the former capital clan on the turn Blue
  falls, since the taking army stays on its home.
- `core/tests/claim.rs` pins Standing through a raise and checks the population sum on claimed
  land. Its levy test starts with an aligned clan and puts the unaligned control on the same civ's
  land, where it still pays nothing.
- `core/tests/leaning.rs` checks that neither leaning's land pass nor a claim order enrolls a clan.
  The claim-order test keeps levy and muster assertions, now for an unaligned clan. The taken-home
  test isolates the claim step. The leaning-away test starts with an already aligned clan so it
  still tests both the on-land protection and the off-land leave bound.
- Both levy fixtures in `core/tests/exchange.rs` start with an aligned clan. The salt, obsidian and
  store-limit assertions are unchanged.
- `core/tests/outlook.rs` still checks the shortest accepted claim path and now checks that it
  covers the tile while leaving the clan unaligned. The corresponding `cli/tests/play.rs` test
  checks the exact added tiles, no join event and unchanged Standing.
- `core/tests/units.rs` adds shared-home, zone and repeat-win assertions. `core/tests/alerts.rs`
  checks the freed clan's event alerts the civ it left.
- `cli/tests/judge.rs` keeps the Standing and territorial metrics checks and asserts the removed
  Standing-land fields are absent. The sweep-backed test stays ignored as a report.
- `www/check.mjs` recognizes `clanFreed`, verifies the Standing field shape, pins save version 35
  and expects both stages in order. `www/play/tests.mjs` also plays both stages through their holds.
  `www/play/civ.mjs` checks the Standing tooltip and claims the clan's actual home while checking
  that land, allegiance and Standing stay distinct.

### Handoff

- `game.inspect('#ID')` gives a clan's `civ` and `freed` at the top level and in `state`, with
  its home tile's civ in `land`. `game.view().clans` serializes the clan's `freed` field as well.
- `ClanFreed` has the freer in `civ` and the civ it left in `other`. Count army wins from
  `ClanJoined` with `by: army`. The Reach claim part still reports which homes the claim covers.
  Build-2 replaces it with the army part.
- Save version 35 pins the watched small seeds 1–3 at turns 290, 279 and 308 to
  `5a956ec82cef55f9`, `eafda69c415ae350` and `932b92ad3e490ec0`. Small 2 led at turn 300 is
  `4081ab0650efb2c2`, or `9e7084eb9318651b` for state alone.
