# #546 notes

For the builds:

- `relay/specs/546/probes.md` holds what the spec ran on `main`, with the probe's source: a turn
  with no AI is the `TURN` steps without `ai`, which is what `Config.ai` off should give.
- `sansfiat sweep --judge --json` takes about 4 minutes on the runner; `judge-main.json` is `main`'s.
- The stage's capital clans starve on the bare flat map (half their people a turn); a picture that
  needs a clan (a surrender, a siege's harvest, a levy) feeds it with `food` on its tiles.
- `Skirmish` is emitted once per contested tile, not every turn; read `w.contested` for a fight.
- On open plains a march walks round a zone; close the flanks with sea or mountains.
