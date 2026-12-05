
## build-4 → next
- The final planner trades clan flow (joins 155 → 68) for army survival. A next pass could rank `take`
  above the capital march when the capital is more than a couple of turns away (Red on small 2 starves
  marching on Gold's capital), and let `take` accept a guarded home at `PLAN.edge` × guard for a
  rival's clan.
- A full floor sweep with the planner takes about 13 minutes (the rule-only one about 4): `take` walks a
  path to every home for each army each turn. Caching through `Paths` would cut it.
- check.sh's "test files over a minute" trips when a sweep runs at the same time.

## Review
- The planner's `fill` (ai.rs) went home and waited for `PLAN.packed` of a pack even when the store
  could never fill it: a big army eats its levy, so on watched small 6 Red's 13 warriors sat on the
  capital from +36 to +110 with no note, and medium 9 Red and small 3 Blue likewise. The review
  fixed it at the cause: at its store an army waits only for food the store holds, and sets out
  with over `PLAN.low` turns when the store can't fill it. `take` also gained the `dest` guard the
  capital and raid steps have, so a march under way isn't turned home a step out.
- `fill` and `go` are silent when the army is already where they send it, so a waiting army writes
  no reason. A note on waiting ("waits at its capital for its pack: n of m") would have shown the
  lock at once.
- The full floor sweep with the planner takes about 15 minutes on the runner.
