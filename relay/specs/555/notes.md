# #555 notes

For the vendors piece (m6-relay.md 6.2) and whoever plans next:

- `crewCode` (commands.mjs) lists `relay/` with `git ls-tree` and no `-r`, and keeps only `.mjs` lines, so a module in
  `relay/vendors/` would change on main without the crew handing over to a fresh run. The vendors piece needs `-r`
  (and to skip `relay/specs/`, `relay/retro/` and tests) or a flat `relay/vendor-*.mjs`.
- Outside `session.mjs`, three lines still name Claude: `relay.mjs`'s head comment, `SECRETS` in `base.mjs`
  (`CLAUDE_CODE_OAUTH_TOKEN`) and `runStep`'s start log in `transitions.mjs` ("with Claude Code ${cliVersion()}"). The
  usage reading is `usage()` in `pace.mjs`, over `usage.mjs`.
- The root `README.md` links `relay/relay.mjs` as what writes each prompt; that is `prompt.mjs` now. Out of #555's
  scope.
- `relay/specs/555/split.mjs` and `moved.mjs` read code as text, not a parse tree. `moved.mjs` is reusable for any move
  out of one file: pass the old file and the new ones.
