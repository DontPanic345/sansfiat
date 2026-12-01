# #556 build-2 (kiln): Codex's adapter

Read `relay/specs/556/spec.md` (its Decisions are yours to keep), `docs/proposals/m6-relay.md`
§6.1 and §6.2, `relay/specs/556/codex-probe.md`, build-1's summary and `notes.md`, and
`relay/vendors/` as build-1 left it. Keep the clay's shape. Where it doesn't hold what Codex
needs, make the smallest fix that works and record it as a decision.

No session holds a Codex sign-in, so nothing you build runs against Codex here: you build on
fixtures, and every failure routes to Claude with a log line. The owner's §6.9 step 5 is the
live check.

## What you build

**`relay/vendors/codex.mjs`**, the shape filled in for Codex:

- **Command:** `codex exec --json -m <model> -c model_reasoning_effort=<effort>
  --dangerously-bypass-approvals-and-sandbox -`, the prompt on stdin, with `CODEX_HOME` set to a
  directory under `RUNNER_TEMP` the crew owns.
- **Models:** §6.5's Codex column. Rungs: haiku low and haiku medium → `gpt-6.2-sol` low; haiku
  high → sol medium; sonnet medium → sol high; sonnet high → `gpt-6.2-astra` low; opus low →
  astra low; opus medium → astra medium. `board` is `sol` or `astra`.
- **Reader:** from the `--json` stream, `thread.started`'s thread id, each `turn.completed`'s
  `usage` (the cost: per turn, uncached input = `input_tokens` − `cached_input_tokens`, priced
  from `prices.json`, with the higher input and output rates for a turn past the model's
  threshold), and the last `agent_message` as `said`. From the rollout file
  (`$CODEX_HOME/sessions/YYYY/MM/DD/rollout-*-<thread id>.jsonl`, found once the thread id is
  known, tailed while the session runs): `turn_context`'s model and effort (`refused` when the
  model isn't the one asked for), each `token_count`'s last turn against `model_context_window`
  (context), `rate_limits` (`primary` the 5-hour window, `secondary` the week, `used_percent`
  and `resets_at`, into `parseUsage`'s shape), `compacted` events (compactions), and a limit
  end: `rate_limit_reached_type` set, a 429, or "Usage limit reached". A session that never
  sends `thread.started` is `refused` ("Codex <version> sent no thread id"), like Claude's
  missing init frame: no attempt counted.
- **`hook: false`**, so the runner stops it at 85% of the 5-hour window from the rollout's
  windows (build-1).
- **The rollout** is copied, redacted, beside the transcript as `<name>.rollout.jsonl`.
- **Usage:** a probe, `codex exec --json -m gpt-6.2-sol -c model_reasoning_effort=low` with
  "reply ok", read from its rollout's last `rate_limits`. `node relay/vendors/codex.mjs` prints
  the windows, as `node relay/usage.mjs` does for Claude.
- **Install:** `npm install -g @openai/codex@latest`; `version()` from `codex --version`.
- **Secrets:** `CODEX_AUTH_JSON`, and each token string inside `auth.json` (`access_token`,
  `refresh_token`, `id_token`, wherever they sit in it) for the redaction.
- **Sign-in (`before`):** writes `CODEX_AUTH_JSON` to `$CODEX_HOME/auth.json` (mode 600) and
  keeps what it wrote. With no `CODEX_AUTH_JSON`, `signedIn` is false and the crew logs once
  that Codex isn't set up.
- **Refresh (`after`):** after every session and probe, crashed ones included, compares
  `auth.json` with what `before` wrote; when it changed, writes it back with `gh secret set
  CODEX_AUTH_JSON --env relay --repo <owner/repo>`, the new file on stdin, `GH_TOKEN` the App's
  full token (`token()` from `github.mjs`), never the session's. A write-back that fails logs and
  carries on; the next `before` uses the newer file if the run still has it.
- **A failed sign-in** (the stream or the rollout says the session isn't signed in or the token
  was refused; read the fixture you write for the words) sets `signedIn` false for the rest of
  the run and logs "Codex sign-in: make a new one for `CODEX_AUTH_JSON`". It costs no attempt.

**`relay/vendors/prices.json`**: a line a model, list $ per million tokens, input / cached /
output, and the threshold and its higher rates: Sol $2 / $0.10 / $10 (past 272K input $4 /
$15), Astra $8 / $0.40 / $40 (past 272K $16 / $60), from §6.1. If OpenAI's pricing page is
reachable, check them against it and correct any that differ, saying so in `notes.md`; if not,
say that.

**Register it** in `relay/vendors/index.mjs`.

**Two tokens.** `token.mjs` mints, beside the full token, a session token with `permissions`
`{ contents: write, issues: write, pull_requests: write, actions: read, checks: read, statuses:
read }`, cached on its own. `token.mjs`'s `call` sends no body today; the session token's POST to
`access_tokens` carries `{ permissions }`. The token file that sessions read holds that one, for every vendor;
every crew call keeps the full token.

**The workflow:** `.github/workflows/relay.yml`'s crew job env gains `CODEX_AUTH_JSON: ${{
secrets.CODEX_AUTH_JSON }}`, and its head comment and `relay.mjs`'s say a step runs one session
on Claude Code or Codex.

## Tests

In `relay/vendors.test.mjs`, each in under a second, on fixtures in `relay/vendors/fixtures/`
written from §6.1 and `codex-probe.md` (a `--json` stream and a rollout for §6.1's one-turn
probe, one that ends on a limit, one that compacts, one that fails to sign in):

- §6.1's probe gives model `gpt-6.2-sol`, effort low, cost $0.0095, the 5-hour window 3% and the
  week 43% with their resets, and context from its last turn.
- A turn past 272K input is priced at the higher rate.
- The limit fixture gives `limited`; the sign-in fixture sets `signedIn` false and isn't an
  attempt; a stream with no `thread.started` is `refused`.
- `models` maps all six rungs; `command` puts the model and effort where §6.2 does and the prompt
  on stdin; the session's env holds neither `CLAUDE_CODE_OAUTH_TOKEN` nor `CODEX_AUTH_JSON`.
- `after` writes back only when `auth.json` changed (pass the writer in, so the test runs no
  `gh`), and the redaction hides a token from inside `auth.json`.
- The session token is asked for with exactly the permissions above (pass `call` in).
- A fake `codex` on `PATH` (a `node` script printing the fixture stream and writing the fixture
  rollout under `CODEX_HOME`) runs through `runSession` and gives the record, and at 86% of the
  5-hour window in its rollout the runner stops it with `stopped: "window"`.

## Done

The tests pass, `node relay/relay.mjs` prints its usage and exits 2, no module is over 600 lines,
and `notes.md` says what the owner's first Codex run should be watched for (the run log's start
and end lines, the board row, a write-back line after it). Commit and push. No engine file
changes, so don't run `engine/check.sh`.

## What the later steps rely on

Build-3 relies on `vendorOf("codex")`, its `signedIn`, its `usage()` failing with a clear error
when it isn't signed in, and `models(rung).board`. Build-4 relies on the sign-in, the refresh,
the two tokens and the rollout copy working as written here, to describe them.
