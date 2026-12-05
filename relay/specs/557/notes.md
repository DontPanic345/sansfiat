# #557 notes for the next builder

- `engine/www/shots-views.mjs`: `medium9-stack-close` (tile 547, `k=35`, raise 3) draws no unit at turn 297, so it
  probes nothing and passes empty. Point it at the live stack (the `medium9-gold-566` scene's tile 566 holds one), or make
  `shots.mjs --units` fail on a unit view with no rows.
- `engine/check.sh` came close to ten minutes on build-2's runner, and the browser suite ran last. Codex steps that wrap it in
  `timeout 10m` will cut it off.
