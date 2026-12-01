// The Relay crew: builds Sans Fiat one piece at a time, one session per step on
// Claude Code or Codex, on GitHub Actions (.github/workflows/relay.yml). Ported from Tortoise Spelling's Jogging.
//
//   node relay/relay.mjs run       # run steps until the budget, the deadline or the work runs out
//   node relay/relay.mjs status    # print the next step and the pacing verdict, run nothing
//   node relay/relay.mjs event     # act on the owner's comment (relay-events.yml)
//   node relay/relay.mjs report <message>   # comment on the Relay log issue
//   node relay/relay.mjs install   # install every vendor's CLI
//
// GitHub holds the state. A piece is an open `kind:piece` issue labelled `relay:ready`, and a
// retro an open `kind:retro` one; its steps are `kind:step` sub-issues whose bodies carry a `<!-- relay {...} -->` block with the
// step's model, effort and attempts. The spec and briefs live on the piece's branch,
// `relay/<number>`. A session reports how its step ended in relay/runs/result.json, and the
// crew is the only one that closes a step. relay/README.md explains the whole loop.
//
// Environment: RELAY_APP_ID and RELAY_APP_KEY (the App, see token.mjs), CLAUDE_CODE_OAUTH_TOKEN, CODEX_AUTH_JSON (Codex's sign-in file),
// RELAY_BOARD_TOKEN (optional: a classic token with the `project` scope, since an App can't
// reach a personal account's project), and for `event` GITHUB_EVENT_PATH and DISPATCH_TOKEN
// (the workflow's own token, for starting a run).
// The crew's code is the modules beside it, listed in `relay/README.md`'s Files.

import { fileURLToPath } from "node:url";
import { redact, log, secrets } from "./base.mjs";
import { comment } from "./github.mjs";
import { logIssue, run, status, report } from "./commands.mjs";
import { event } from "./events.mjs";
import { VENDORS } from "./vendors/index.mjs";

const install = () => Object.values(VENDORS).forEach((v) => v.install());

if (process.argv[1] === fileURLToPath(import.meta.url)) {
    const cmd = process.argv[2];
    const main = { run, status, event, report, install }[cmd];
    if (!main) {
        console.error("Usage: node relay/relay.mjs <run|status|event|report <message>|install>");
        process.exit(2);
    }
    Promise.resolve(main()).catch(async (e) => {
        log(`crash: ${e.stack ?? e}`);
        if (cmd === "run") {
            try {
                await comment(await logIssue(), `💥 Relay crashed:\n\n\`\`\`\n${redact(e.message ?? String(e), secrets())}\n\`\`\``);
            } catch {
                // nothing left to report through
            }
        }
        process.exit(1);
    });
}
