# #555 build-1 (ford): split relay.mjs into its modules

Read `relay/specs/555/spec.md` first: the modules table, the four proofs and "Settled here". The spec step ran this whole
build on a copy of the tree and every check passed (`trial.md`). Your job is to run it on the branch, tidy three places
by hand, and prove it. Change no line of code: every statement moves unchanged, and only imports, `export` and comments
are new. Don't touch anything under `engine/`, `docs/` or `.github/`.

## 1. Run the split

On a clean tree, with `relay/relay.mjs` still main's:

```
node relay/specs/555/split.mjs
```

It rewrites `relay/relay.mjs` as the entry point, writes `relay/{base,pace,steps,prompt,ideas,github,board,git,session,transitions,commands,events}.mjs`,
and rewrites `relay/relay.test.mjs`'s one import from `./relay.mjs` as one import per module. It prints each file's
length and three lines saying a local shadows a name (`applyResult`'s `status`, `setStatus`'s `status`,
`sessionStats`'s `usage`): the spec read all three, and none needs an import. Any other such line, or any error, is
something main changed since the spec: read it before going on.

If a check below fails, fix `layout.json` (which module holds a statement) and run the split again on main's files
(`git checkout origin/main -- relay/relay.mjs relay/relay.test.mjs`), rather than editing the output by hand. Record any
layout change as a decision.

## 2. By hand

- `relay/relay.mjs`'s head comment stays as it is, with one sentence added at its end: the crew's code is the modules
  beside it, listed in `relay/README.md`'s Files.
- `relay/usage-hook.mjs` line 4 says the usage file is written from `(relay.mjs, runSession)`: make it
  `(session.mjs, runSession)`.
- `relay/README.md`, section **Files**: keep the table, with its first row's files as `` `*.mjs`, tests ``. Under the
  table, before the `node relay/usage.mjs` line, add "The crew's modules:" and a two-column table, Module and Holds, a
  row each for the thirteen files in the spec's modules table (its Holds column, shortened to a line). Change nothing
  else in the README.

## 3. Prove it

Run each, and put the output of 1 to 4 in `relay/specs/555/build-1.txt`:

1. `git show origin/main:relay/relay.mjs > /tmp/old-relay.mjs && node relay/specs/555/moved.mjs /tmp/old-relay.mjs relay/relay.mjs relay/{base,pace,steps,prompt,ideas,github,board,git,session,transitions,commands,events}.mjs`
   exits 0 with `197 statements, 13 files: moved byte for byte`.
2. `node --test relay/*.test.mjs` passes 60 of 60.
3. `diff <(git show origin/main:relay/relay.test.mjs | sed -n '/^const resets/,$p') <(sed -n '/^const resets/,$p' relay/relay.test.mjs)`
   prints nothing.
4. `node relay/relay.mjs; echo $?` prints the usage line and `2`; `wc -l relay/*.mjs` shows no module over 600 (`relay.test.mjs`, at about 735, is the tests' one file and the exception).

Then `git diff origin/main --stat` names only `relay/*.mjs`, `relay/relay.test.mjs`, `relay/README.md` and
`relay/specs/555/`. No engine file changes, so don't run `engine/check.sh`.

## Done

The four proofs pass, `build-1.txt` holds their output, and the README and the two comments read as above. Commit and
push. The review relies on `relay.mjs` holding only the entry point and on `session.mjs` holding everything that runs the
CLI.
