# #579 review evidence

## Tests (`node --test relay/*.test.mjs`)

114 tests, 114 pass, 0 fail.

## First review (#584), before the formatting fix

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

## Cross-vendor review (#585)

The first run exposed a multiline failure reason. The report now joins its lines at the display boundary. The mixed-success regression test uses a multiline error. All 114 Relay tests pass after the fix.

A separate check held the first vendor open until the second started. The second returned an invalid reset date. The report kept the first vendor first, counted one success, and printed the formatting error against the second vendor.

Running `node relay/usage.mjs` in the Codex review session took under four seconds. Its stdout was:

```
[2026-12-02T19:04:56.482Z] Codex isn't set up: no CODEX_AUTH_JSON, so every step runs on Claude
claude: can't be read: couldn't read usage (direct: no OAuth access token; probe: Command failed: claude -p ok --model haiku --output-format stream-json --verbose Warning: no stdin data received in 3s, proceeding without it. If piping from a slow command, redirect stdin explicitly: < /dev/null to skip, or wait longer. )
codex: can't be read: Codex isn't signed in: make a new one for `CODEX_AUTH_JSON`
```

Stderr was empty. Exit code was 1. The child command sees neither vendor's subscription secret. The crew signs the outer Codex session in before launching it.

## Steps at the start of #585

| Step | State | Part | Vendor | Model | Effort | Points | Sessions | List $ | Minutes | 5-hour | Weekly |
|---|---|---|---|---|---|---|---|---|---|---|---|
| #580 spec | done |  | claude | sonnet | medium |  | 1 | $0.18 | 1 | 1 | 0 |
| #582 spec-review | done |  | claude | haiku | high |  | 1 | $0.03 | 2 | 1 | 0 |
| #583 build-1 | done | ford | claude | haiku | low | 1 | 1 | $0.01 | 1 | 0 | 1 |
| #584 review | done |  | claude | opus | medium |  | 1 | $0.35 | 10 | 2 | 0 |
| #585 review | pending |  | codex | gpt-6.2-astra | medium |  | 0 |  |  |  |  |

$0.57 at list price so far.

Claude wrote the spec and built the change. The requested Sol spec-review and the first cross-vendor review fell back to Claude because the crew then had no Codex sign-in. Unlike the Claude-only control, #585 runs on Codex and reviews a Claude build. Its starting windows were 0% over five hours and 1% over the week.

The 5-hour and Weekly columns give measured usage points. Points is the build estimate, assigned only to #583. The crew records #585's session count, List $ and usage points after it exits and replaces the table on PR #581. A token refresh/write-back and the board update have no independent confirmation in this session.
