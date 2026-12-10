# Build 69 — Measure the minutes

Keep the clay's shape. If a correction becomes necessary, record it and renew any affected proof before timing. Read salt.md, properties.md, culled.md, floor.md and worker.md. Use the verified final suite and frozen source SHAs. Keep all evidence under relay/specs/559/.

On one idle runner time the pinned main, the salt-only commit from build-1 and the verified final suite, in separate detached worktrees with separate target directories. Warm dependencies identically. Before each timed cargo test --workspace --no-run, clean engine, sansfiat and web packages. Time cargo test --workspace with the binaries built and cargo nextest run --workspace. On main and final retain a per-test time and status table with NEXTEST_EXPERIMENTAL_LIBTEST_JSON=1 and --message-format libtest-json-plus. Include skips, wall time, SHAs, profile, tooling, caches, runner details and commands in timing-branch.md. The salt-only timing isolates the change in simulated games from the suite edits.

Write answer.md with build/run/CI wall minutes, test counts and lines added and removed, floor counts, coverage from properties and links to the manifests, survivor list and salt results. Include the exact CI run and engine and Relay job URLs. Review fills in final tested-head CI if needed. Evidence-only changes need no second engine/check.sh.
