# #550 build-3 (kiln): the judge's herds group

The herd is built (`core/src/herds.rs`, `spec.md` items 1 to 12). You measure it: a `herds` group in the
judge, the no-herds control in the sweep, and the piece's readings. Keep the clay's shape. Where it
doesn't hold, make the smallest fix that works and record it as a decision. Tune no number.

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
where farmers gain +0.049." And the readings named under the Goal and AC2.

**Done:** `engine/check.sh` passes and `judge.md` is written, whatever it says. Commit as `#550 build-3: herds in the judge`.
