# Runner notes

The review runner has cargo-mutants 27.1.0 and cargo-nextest 0.9.152. Check both versions in a cold session. The script needs a clean detached worktree and an unmutated green baseline. Pass a distinct label per shard, worktree and revision. Record into the evidence checkout from the script there. Keep the worktree's own target directory so a mutation run cannot replace another tree's executable.

The shard selection and the two control failures are in spec-review.md. The plain matrix includes bins with observed kills. Use the control's nextest inventory to include zero-catch files. With --gone ENGINE the matrix includes present binaries and filters killers by name. Compare code and transitive test inputs before relying on a retained name as a witness.

Use the same Cargo profile on both sides of a timing comparison. mutants.sh sets CARGO_PROFILE_DEV_DEBUG=0 for mutation builds only. Nextest per-test JSON uses NEXTEST_EXPERIMENTAL_LIBTEST_JSON=1 with --message-format libtest-json-plus. Keep the engine and Relay job timings separate.
