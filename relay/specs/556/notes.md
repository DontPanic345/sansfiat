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

## After build-2 (Codex's adapter)

Built on fixtures only (`relay/vendors/fixtures/codex-*.jsonl`, written from §6.1 and
`codex-probe.md`); nothing has run against Codex. Where the clay bent:

- `secrets.keep` (index.mjs): a vendor's own `secrets.env` stays in its session unless `keep`
  names which stay. Codex keeps none, since it signs in from `auth.json`, so `CODEX_AUTH_JSON`
  never reaches a session of either vendor. Claude has no `keep`: all of its env stays.
- The session token: `token.mjs` `sessionToken`, `github.mjs` `sessionToken()`; `session.mjs`'s
  token file holds it for every vendor. The crew's own calls keep `token()`.
- `makeCodex({ write, home, log })` builds the vendor so tests inject the write-back; `codex` is
  the registered one. `signedIn` is a getter: false after a failed sign-in or with no
  `CODEX_AUTH_JSON` (logged once, "Codex isn't set up").
- Both sign-in failure and a missing thread id set the reader's `refused`, so they cost no attempt.
- A rung off §6.5's map falls to its model's nearest (haiku sol low, sonnet sol high, opus astra medium).

**Prices.** `prices.json` holds §6.1's figures. OpenAI's pricing page (openai.com/api/pricing)
was reachable but lists neither `gpt-6.2-sol` nor `gpt-6.2-astra`, so nothing was checked or
corrected. Check them against the account's own price list.

**Watch on the owner's first Codex run (§6.9 step 5):**

- The run log's start line (vendor `codex`, version "Codex 0.17x") and end line (cost, context,
  points): a cost of $0 or a context of 0 means the stream or rollout shapes differ from §6.1.
- The board row: Vendor codex, Model sol or astra, List $ near the tokens' list price.
- A "Codex sign-in: wrote the refreshed auth.json back" line after the session. If it never
  appears, Codex didn't refresh; if it says "couldn't write ... back", the App lacks
  Environments: write or `gh` sealed nothing.
- The fixtures guess the error words for a failed sign-in (`401`, "refresh token", "log in")
  and the rollout's `compacted` and `rate_limit_reached_type` names; the first real failure
  shows whether they match.
- The rollout beside the transcript (`<name>.rollout.jsonl`) holds no token.

## After build-3 (the balance)

- `balance.mjs` holds the M6 role rule (`ROLE`, by `stepKind`), `vendorFor(piece, step, known, now)`
  (the seven rules in order: pin, piece pin, cross, twin, role, balance), and `walk(work, known,
  now)`, which `runSteps` drives. `known` is `{ claude?, codex? }` from `readings()`; a vendor
  missing from it is never chosen. `balance.md` is the routing table the tests cover.
- A run's block gets `vendor`, `ran` (`{model, effort}` in the vendor's names), `judged` and
  `sameVendor` for a crossing step, and `crossSince` while a crossing step waits (cleared when it
  runs). `pinned` marks a `/relay vendor` pin.
- The board row gets Vendor and Model (`ran.board`) at each attempt's start.
- `stepsTable` has a Vendor column; its Model and Effort show `ran` where the block has it, so
  Codex rows read `gpt-6.2-sol`, not `sol`.
- The step prompt's intro gets one sentence when `sameVendor` is set (for spec-review and review),
  and the review's PR is told to say so (`prompt.mjs`, `files.sameVendor`).
- `/relay vendor <step> <claude|codex|auto>` is `applyVendor` in `events.mjs`. A piece whose
  `**Vendor:**` line names neither vendor is held.
- `pace.mjs` lost its `usage()` helper: each vendor's own `usage()` reads it now.
- Not live: no session holds a Codex sign-in, so the walk's Codex branch is proved by the tests
  alone. The first run with `CODEX_AUTH_JSON` is the owner's §6.9 step 5.

## After the review

- The narrowed session token asks for no more than the installation grants (`narrowTo` in
  `token.mjs`, from the `permissions` of `GET /repos/{repo}/installation`): asking for a
  permission the App lacks (`checks`, `statuses`) fails the mint, which would stop every session.
- A session that loses Codex's sign-in mid-run no longer ends the run: `runSteps` drops Codex
  for the rest of the run and carries on (§6.2's "routes everything to Claude, and carries on").
- For the next designer:
  - The session token has no `workflows: write`, as §6.2 says. A relay piece whose session edits
    `.github/workflows/` can't push that change; the crew (full token) or the owner has to.
  - Until `CODEX_AUTH_JSON` is set, every spec-review and review runs with `sameVendor: true`,
    and its prompt says it fell back "because the other was over its line for six hours or
    couldn't sign in". True, but noise on every PR until §6.9 step 1; the line could name the
    actual cause (`pick.why`).
  - `whole.md` still says the session is told to commit at 70%; a Codex whole session hears
    only the 85% stop (build-4's decision).
