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
