# Notes for the next session

- `leaning::lean` keeps the leave rule: any clan not its civ's own that is drawn to a rival for `leave_run` turns leaves.
  Before, only clans off their civ's land did. D2 says an aligned clan changes "only when a rival's army stands on it, when it
  leans and joins as below, or when its civ falls": if the owner reads that as unaligned-only, delete the leave pass.
- `outlook::clan_to` falls back to clans past the ring (a small party lives off the land), as the planner's `party` does.
- `sweep_judge::at_200` still returns a third value (always 0.0, the old land gain); `SoloGain.land` is 0 now. Tidy with a
  later piece that touches the solo run.
- The stage can hold only one army a civ (`Stage::army`), so `www/play/align.mjs` shows only the rival's clan; the
  unaligned clan is the stage test.
