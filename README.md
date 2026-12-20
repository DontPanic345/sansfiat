# measure/559

The mutation worker for piece #559 (Tests that prove behaviour). Relay's #559 builds push a
`request.json` here; `.github/workflows/mutants-559.yml` runs each requested shard on its own
runner and uploads the results as artifacts. The workflow is `relay/specs/559/worker.yml` on
`relay/559`, installed unchanged. Nothing else runs on this branch, and it never merges.
