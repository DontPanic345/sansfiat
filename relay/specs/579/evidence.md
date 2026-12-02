# #579 review evidence

## Tests (`node --test relay/*.test.mjs`)

114 tests, 114 pass, 0 fail.

## `node relay/usage.mjs` (on the review's runner, 2026-12-02)

It returned within a second or two: no hang and no silent exit 13.

stdout:

```
[2026-12-02T11:23:57.235Z] Codex isn't set up: no CODEX_AUTH_JSON, so every step runs on Claude
claude: can't be read: couldn't read usage (direct: no OAuth access token; probe: Command failed: claude -p ok --model haiku --output-format stream-json --verbose
Warning: no stdin data received in 3s, proceeding without it. If piping from a slow command, redirect stdin explicitly: < /dev/null to skip, or wait longer.
)
codex: can't be read: Codex isn't signed in: make a new one for `CODEX_AUTH_JSON`
```

stderr: empty. Exit: 1, because neither vendor could be read.

Both vendors print a line in the registry's order, each with its reason, and the crew's log line
comes first. Claude's reason runs over several lines because the probe's error message carries the
CLI's stderr. That is `readUsage`'s message, not this piece's.

## Steps table (when the review started)

| Step | Vendor | Model | Effort | Points | Sessions | List $ |
|---|---|---|---|---|---|---|
| #580 spec | claude | sonnet | medium | | 1 | $0.18 |
| #582 spec-review | claude | haiku | high | | 1 | $0.03 |
| #583 build-1 | claude | haiku | low | 1 | 1 | $0.01 |
| #584 review | claude | opus | medium | | 1 | |

## The Codex reading

No step ran a Codex session. The crew's log says why: `CODEX_AUTH_JSON` isn't set, so Codex isn't
set up and every step runs on Claude. The spec-review was meant to run on sol and ran on Claude
Haiku. The build was meant to go to whichever vendor had more room and ran on Claude. This review
was meant to cross to the vendor that didn't build, and it is on Claude too. So under the spec's
reading, the Codex paths (sign-in and write-back, the reader, the rollout's windows, List $ from
`prices.json`, the board's Vendor) are unproved.
