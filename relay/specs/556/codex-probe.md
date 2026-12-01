# #556 what the spec checked of Codex

No Codex sign-in reaches a session (`CODEX_AUTH_JSON` is the crew's), so nothing here ran a
model. On 2026-12-01 the spec installed `@openai/codex@latest` in `/tmp` and read its help and
its binary.

- **Version:** `codex-cli 0.172.0` (m6-relay.md §6.1's probe ran 0.171.0).
- **`codex exec --help`** has every flag §6.2's command line uses: `--json`… (exec's JSONL
  mode), `-m <MODEL>`, `-c key=value` (TOML-parsed, so `-c model_reasoning_effort=low`),
  `--dangerously-bypass-approvals-and-sandbox`, and a prompt of `-` read from stdin.
- **Model ids** in the binary: `gpt-6.2-sol` and `gpt-6.2-astra` (also `gpt-6.1-sol`,
  `gpt-6.1-terra`, `gpt-6-luna`, `gpt-6-pro`). The ladder's Codex column uses `gpt-6.2-sol` and
  `gpt-6.2-astra`; the board's Model shows them as `sol` and `astra`.
- **Field names** the adapter reads, each present in 0.172.0's binary: `thread.started`,
  `cached_input_tokens`, `reasoning_output_tokens`, `model_context_window`, `rate_limits`,
  `primary`, `secondary`, `used_percent`, `window_minutes`, `plan_type`,
  `rate_limit_reached_type`, `compacted`, `agent_message`, and the text "Usage limit reached".
- **Install:** `npm install -g @openai/codex@latest` (the package is `@openai/codex`; it pulls
  `@openai/codex-linux-x64`).
- **Secret write-back:** `gh secret set NAME --env relay --repo OWNER/REPO` (gh 2.x on the
  runner) seals the value with the environment's public key itself, so the crew needs no
  libsodium: it runs `gh` with the App's full token and the new `auth.json` on stdin.

The shapes of the events (which keys sit where) are §6.1's, from one real session. Build-2
writes its fixtures from §6.1 and these names; the first live check is the owner's §6.9 step 5.
