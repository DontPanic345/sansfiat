# #550 build-3 (ford): the judge's herds group

The herd is built (`core/src/herds.rs`, `spec.md` items 1 to 12). You measure it: a `herds` group in the
judge, the no-herds control in the sweep, and the piece's readings. Compare like cohorts and report discrepancies against the sketch. Tune no number.

The pattern is fields: `core/src/judge_fields.rs` read by `Watch` (`judge.rs`), and `cli/src/sweep_fields.rs`
against `Config { fields: false }` in `cli/src/sweep_judge.rs`.

## `core/src/judge_herds.rs`

Per civ and in total, from the pick:

- clans that herd, their animals and what their land carries, at +100 and +200;
- animals' share of the civ's food (`harvest[ANIMALS]` over the harvest's food), summed from the pick to +200;
- its mean Standing over +101 to +200;
- tiles a person at +200, and reach (steps from home to the furthest territory tile, mean over the clans), for herders,
  farmers (`fields::farmer`) and gatherers. The total counts unaligned clans; the civs' rows don't;
- herders' and other clans' starving clan-turns and clan-turns;
- festival-turns where animals traded (`Market.ware[ANIMALS]`).

A test in `core/tests/judge.rs` reads the group on a staged clan with a herd.

## `cli/src/sweep_herds.rs`

- `Config { herds: false, ..base }` joins the configs in `judge_map`; `no_herds` and `herds_vs_control` join
  `MapJudged`, and the total joins `sweep_total.rs`.
- A **grass civ** has a farming share under a tenth at +200 in the control. Report each civ's gain (mean
  Standing over +101 to +200 less the control's); the grass civs' count, mean gain, standard error (the
  standard deviation over the civs ÷ √n) and how many gain; the same for the rest; starving over the control's, overall and the worst map.
- Print it beside its control as the fields group prints, with no verdict. USAGE in `main.rs` and
  `engine/AGENTS.md` name it (that file stays under 8,192 bytes).

## The run

One `sweep --judge --json` on the retro maps takes about 7 minutes on four cores. Run it once, in the
background, when `check.sh` is green, writing to `/tmp`.
Write `relay/specs/550/judge.md`: the grass civs' line, the per-civ table, herders' and farmers' reach and
tiles a person, animals' share of food and festival-turns by map, starving, farming civs' gain against no fields, panics
and digest mismatches, each beside `probe.md`'s number. Say plainly which of these bounds holds: grass civs' mean gain above
its standard error; more than half of them gain; herders' reach above farmers'; no panic, no digest mismatch.

**Yours from `checks.md`:** the support for AC4: "Civs on grass gain Standing against the no-herds control, the
sweep with herds off. On main, 11 of 21 civs don't farm, and they gain +0.012 of Standing against no fields
where farmers gain +0.049."

- Goal: A civ on grass has a second way to feed itself: its clans keep herds. A herd is a store that walks and breeds. Animals graze the clan's land, breed by what it carries, and are eaten or traded, and herding clans hold wide, thin land. It is rebuilt on main, on C's jobs table, from #342's spec and probe (on branch `relay/342`, `relay/specs/342/`).
- AC2: On the page and in a stage test, a herding clan holds land to a wider radius than a farming clan.

**Done:** `engine/check.sh` passes and `judge.md` is written, whatever it says. Commit as `#550 build-3: herds in the judge`.

Use the sweep itself for reproduction. Pair by map, seed and civ ID. Report both terminal and window-mean Standing, and the no-herds terminal readings against probe.md. Pool tiles and people before division, and pool reach by clan. The food share measures harvested food, including surplus later traded.
