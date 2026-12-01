# #556 notes

For the builds and whoever plans next:

- No session holds `CODEX_AUTH_JSON`, so Codex never runs in a build. The fixtures stand in for
  it; the owner's §6.9 step 5 is the first live run.
- Codex reads skills from its own places, not `.claude/skills/`; the repo's skills (the
  proposal deck) reach Claude sessions only. Nothing in a Relay step uses them.
- The root `README.md` links `relay/relay.mjs` as what writes each prompt; that is
  `relay/prompt.mjs` since #555. Out of this piece's scope.
- Spec-review moved the prompt's window line for a vendor with no hook from build-4 to build-1,
  so build-4 changes no code; and gave the reader a live `usage`, which the runner's own 85%
  stop needs mid-session (the record alone arrives only at the end).

## After build-1 (the clay)

The shape is the head comment of `relay/vendors/index.mjs`. For build-2:

- **`codex.mjs`** exports one object of that shape; register it with one line in `VENDORS`.
  `hook: false`, so the runner stops the session itself once `reader.usage.session` reaches
  `MARKS[1]` and sets `stopped: "window"` (`freeStop` already counts it free).
- **The rollout** is read in `reader.poll()` (the runner calls it every 5 s and once after the
  process closes); the thread id comes from `line()`. To keep it beside the transcript, the
  reader gives `files: [{ suffix: "rollout.jsonl", path }]`: the runner copies each, redacted,
  as `<name>.<suffix>` in `runs/`. That `files` field is where the shape bent for Codex.
- **Sign-in**: `before()`/`after()` run around every session in `runSession` (after() also
  when the session crashed, or before() threw: the runner then records `refused`). The usage
  probe must call them itself. Set `signedIn` there. `secrets.extra()` gives the token strings
  inside `auth.json`; `secrets.env` names `CODEX_AUTH_JSON`, which `sessionEnv` drops from a
  Claude session's env and `base.mjs`'s `secrets()` redacts everywhere.
- `version()` gives the CLI's name with its version ("Claude Code 2.x"): the log and
  `meta.cli` print it as is. `pace.usage(vendor)` defaults to `HOME` (Claude) in the registry.
- `crewFiles` keeps `relay/vendors/<file>` (so `prices.json`) but not `relay/vendors/fixtures/`.
- No real `claude -p` stream compacted, so the fixture's `compact_boundary` frame is written in
  the CLI's shape by hand; every other frame is from spec-review's transcript.
- `relay/README.md`'s Files table still describes `session.mjs` as the `claude -p` runner and
  lacks `vendors/` and `balance.mjs`: build-4's words.
