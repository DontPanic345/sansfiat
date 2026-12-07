# #559 notes

For the builds:

- `cargo-nextest` and `cargo-mutants` aren't on the runner. Install the prebuilt binaries:
  `curl -LsSf https://get.nexte.st/latest/linux | tar zxf - -C ~/.cargo/bin` and
  `gh release download -R sourcefrog/cargo-mutants -p 'cargo-mutants-x86_64-unknown-linux-gnu.tar.gz'`,
  then untar and copy `cargo-mutants` into `~/.cargo/bin`. Both take seconds; `cargo install`
  takes minutes.
- Nextest's `--message-format libtest-json-plus` needs `NEXTEST_EXPERIMENTAL_LIBTEST_JSON=1`.
  Its per-test `exec_time` is what `timing-main.md` sums.
- `CARGO_PROFILE_DEV_DEBUG=0` cuts a test rebuild from ~105 s to ~75 s. But changing it
  invalidates the build, so keep it the same across a step's runs (`mutants.sh` sets it).
- cargo-mutants runs only the mutated package's tests unless `--test-workspace true`. Without
  it, the CLI tests (`inspect.rs`, the save pins) never run on a core mutant. `mutants.sh`
  passes it.
- `outcomes.json` is rewritten after each mutant, so a run stopped with SIGINT (`timeout -s
  INT`) still records what finished. `mutants.sh` checks the worktree out clean afterwards, in
  case a mutant was left in place.
- A full matrix over runners was tried and refused. A push holding
  `.github/workflows/mutants.yml` on a `mutants/**` branch is blocked, because the crew's App has
  no `workflows` permission. With that file on main, sixteen runners would do main's whole
  sample in about two hours, and a full pass in a day.
- Test linking dominates a rebuild. A core change rebuilds the lib (~20 s), the lib's own unit
  tests (~12 s) and relinks about 60 test binaries. Merging each crate's tests into one binary
  would cut that, for CI and for mutants. That's a next designer's call (spec decision 9).
