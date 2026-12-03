# #546 notes

For the builds:

- `relay/specs/546/probes.md` holds what the spec ran on `main`, with the probe's source: a turn
  with no AI is the `TURN` steps without `ai`, which is what `Config.ai` off should give.
- `sansfiat sweep --judge --json` takes about 4 minutes on the runner; `judge-main.json` is `main`'s.
- The stage's capital clans starve on the bare flat map (half their people a turn); a picture that
  needs a clan (a surrender, a siege's harvest, a levy) feeds it with `food` on its tiles.
- `Skirmish` is emitted once per contested tile, not every turn; read `w.contested` for a fight.
- On open plains a march walks round a zone; close the flanks with sea or mountains.
- Spec-review measured every picture on the engine: `review-maps.md` (maps, orders, turns) and
  `review-health.md` (each fix's first parting turn against main's saved digest series,
  `trace-main.json.gz`, and how to record a checkpoint with `health-trace.py`). Start there.
- A refused order (a move with no path) stops a stage run: order a march only once it has a path.
- The scout's `keep_route` keeps a trail worn by itself: clear the route when the picture is the
  army's traffic.
- A store spoils a tenth at upkeep, after the levy: read `levyPaid`, not `storeRose`, for a levy.
