# #555 trial split

The spec step ran the whole split on a copy of `relay/` at `9a10612` (main), in `/tmp/trial`:

```
cp -r relay /tmp/trial && rm -rf /tmp/trial/{runs,specs,retro}
node relay/specs/555/split.mjs /tmp/trial
git show 9a10612:relay/relay.mjs > /tmp/old-relay.mjs
cd /tmp/trial && node …/moved.mjs /tmp/old-relay.mjs relay.mjs base.mjs pace.mjs steps.mjs prompt.mjs ideas.mjs github.mjs board.mjs git.mjs session.mjs transitions.mjs commands.mjs events.mjs
node --test *.test.mjs
node relay.mjs; echo $?
```

## Output

```
steps.mjs applyResult: its own status shadows commands.mjs's, so status isn't imported
board.mjs setStatus: its own status shadows commands.mjs's, so status isn't imported
session.mjs sessionStats: its own usage shadows pace.mjs's, so usage isn't imported
197 statements, 13 files: moved byte for byte
ℹ tests 60
ℹ pass 60
ℹ fail 0
Usage: node relay/relay.mjs <run|status|event|report <message>>
2
```

The test file from `const resets` to its end is identical to main's. The three shadowed names are a local
(`applyResult`'s `const status`), a parameter (`setStatus`'s `status`) and a local (`sessionStats`'s `const usage`).

## Files and their imports

| File | Lines | Imports |
|---|---|---|
| relay.mjs | 44 | base github commands events |
| base.mjs | 51 | (node only) |
| pace.mjs | 71 | usage base |
| steps.mjs | 459 | usage-hook base pace |
| prompt.mjs | 193 | usage-hook base pace steps ideas git |
| ideas.mjs | 110 | steps |
| github.mjs | 115 | token base steps |
| board.mjs | 90 | base github |
| git.mjs | 92 | base steps |
| session.mjs | 177 | usage base steps github git |
| transitions.mjs | 455 | usage-hook base pace steps prompt ideas github board git session |
| commands.mjs | 148 | base pace steps github board git session transitions |
| events.mjs | 161 | base steps github board transitions commands |

## What the trials found

1. `atLevel` in `prompt.mjs` made a cycle (`stepBody` uses it): moved to `steps.mjs`.
2. The first name check missed `WHOLE_STOP` in `stopOf`'s `… ? WHOLE_STOP : SESSION_STOP`, reading it as a key; the
   whole-step test failed with `ReferenceError: WHOLE_STOP is not defined`. Both scripts now take `name:` as a key only
   after `{` or `,`, and `moved.mjs` reports the missing import.
3. Before locals were told apart, names like `status` and `usage` made false imports and false cycles
   (`steps → commands → steps`); the cycle also left `WHOLE_STOP` unset when the test read it.
