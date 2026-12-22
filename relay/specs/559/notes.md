# Notes for the builds

- `checks.md` holds the owner's lines. In a verdict's evidence write **survivor**, never "missed": the crew reads "missed" as put off.
- Mutation runs use `CARGO_PROFILE_DEV_DEBUG=0`. Timing uses the workspace's own profiles.
- Turn colour off when you list mutants (`CARGO_TERM_COLOR=never NO_COLOR=1`): a coloured list hashes differently and matches nothing.
- `mutants/pilot-9632c05.jsonl` is the pilot on the first control. It shows the method; it is not evidence for this control.
- Only `cli/tests/save.rs` holds fixed digests. `digest_game.rs` works out its expected value from the same engine.
- `main` moves while the campaign runs. The control and the branch target stay frozen; the review merges `main`.
- An army standing on one festival with its stall at another can buy at both in a turn, and leaves the food it just bought at the first stall behind (`exchange::apply_units`). `docs/design/supply.md` doesn't mention it; the properties allow it.
- A singleton request (of = the manifest's length) pays a full unmutated run per identity: about four minutes of baseline in each of
  sixteen jobs, against one baseline per 16-identity shard. Outstanding identities are cheap to submit but dear to run, so keep
  retries to the identities a deadline or a fault actually left (`campaign.py`, `worker.md`).
- `mutants/main.jsonl` and `matrix-main.md`, which spec.md names for the first fourteen main mutants, are not in the tree: the first
  fourteen were never committed. The smoke wave's twenty rows are in `mutants/main/` through `campaign.py import`.
