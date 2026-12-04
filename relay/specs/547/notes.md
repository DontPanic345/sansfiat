
## build-4 → next
- The final planner trades clan flow (joins 155 → 68) for army survival. A next pass could rank `take`
  above the capital march when the capital is more than a couple of turns away (Red on small 2 starves
  marching on Gold's capital), and let `take` accept a guarded home at `PLAN.edge` × guard for a
  rival's clan.
- A full floor sweep with the planner takes about 13 minutes (the rule-only one about 4): `take` walks a
  path to every home for each army each turn. Caching through `Paths` would cut it.
- check.sh's "test files over a minute" trips when a sweep runs at the same time.
