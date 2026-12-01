// The session: one `claude -p` per step, its identity and token, its settings, and what its
// stream says about how it ran. Everything that knows which CLI runs a step is here.

import { execFileSync, spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseUsage } from "./usage.mjs";
import { HERE, REPO, RUNS, RESULT, redact, log, sh, secrets } from "./base.mjs";
import { capOf } from "./steps.mjs";
import { token, github } from "./github.mjs";
import { git } from "./git.mjs";

// The CLI isn't pinned, so each run records the version it got.
let cli;

export const cliVersion = () => {
    if (cli === undefined) {
        try {
            cli = execFileSync("claude", ["--version"], { encoding: "utf8" }).trim();
        } catch {
            cli = "(unknown version)";
        }
    }
    return cli;
};

// The session's init frame says what it really got. A model the user's default overrode,
// or a session without auto mode, can't do the step.
export const initProblem = (frame, model) => {
    if (!frame) return `Claude Code ${cliVersion()} sent no init frame: its stream-json may have changed`;
    if (!frame.model?.includes(model)) return `model mismatch: wanted ${model}, got ${frame.model}`;
    if (frame.permissionMode !== "auto") return `permission mode is ${frame.permissionMode}, not auto`;
    return null;
};

// What a session used: its cost at list price (the CLI's own figure), the context its last
// turn held as a share of the step model's window, and how many times it compacted. A count
// above 0 says the step was too big.
export const sessionStats = (lastAssistant, result, model, compactions = 0) => {
    const usage = result?.modelUsage ?? {};
    const u = lastAssistant?.message?.usage;
    const held = u ? (u.input_tokens ?? 0) + (u.cache_creation_input_tokens ?? 0) + (u.cache_read_input_tokens ?? 0) + (u.output_tokens ?? 0) : 0;
    const window = Object.entries(usage).find(([k]) => k.includes(model))?.[1]?.contextWindow ?? 200_000;
    return { cost: result?.total_cost_usd ?? 0, context: Math.round((held / window) * 100), compactions };
};

// Whether the usage limit ended the session: a result frame is an error that says so.
export const hitLimit = (result) => Boolean(result?.is_error) && /usage[_ ]limit|rate_limit|\b429\b/i.test(JSON.stringify(result));

// The token sessions use for git and `gh`, rewritten as the crew's token is renewed, so a
// session never holds the App's key and never outlives its token.
const TOKEN_FILE = path.join(process.env.RUNNER_TEMP ?? os.tmpdir(), "relay-token");

// The usage windows as the session's own stream last gave them, for the hook (usage-hook.mjs).
const USAGE_FILE = path.join(process.env.RUNNER_TEMP ?? os.tmpdir(), "relay-usage.json");

const BIN = path.join(process.env.RUNNER_TEMP ?? os.tmpdir(), "relay-bin");

export const writeTokenFile = async () => fs.writeFileSync(TOKEN_FILE, await token(), { mode: 0o600 });

// Points git and `gh` at the token file, and commits as the App's bot.
export const setUpIdentity = async () => {
    await writeTokenFile();
    const ghPath = sh("bash", ["-c", "command -v gh"]);
    fs.mkdirSync(BIN, { recursive: true });
    fs.writeFileSync(path.join(BIN, "gh"), `#!/bin/sh\nGH_TOKEN="$(cat '${TOKEN_FILE}')" exec '${ghPath}' "$@"\n`, { mode: 0o755 });
    git("config", "credential.helper", `!f() { echo username=x-access-token; echo "password=$(cat '${TOKEN_FILE}')"; }; f`);
    const bot = await github("GET", "users/sansfiat-relay%5Bbot%5D");
    git("config", "user.name", "sansfiat-relay[bot]");
    git("config", "user.email", `${bot.id}+sansfiat-relay[bot]@users.noreply.github.com`);
};

// The hook tells the session its usage windows as it works (usage-hook.mjs). A twinned spec's
// runs commit without the co-author trailer, since the pick reads both branches blind.
const sessionSettings = (step) => ({
    hooks: { PostToolUse: [{ hooks: [{ type: "command", command: `node "${path.join(HERE, "usage-hook.mjs")}"`, timeout: 20 }] }] },
    ...(step.meta.branch ? { attribution: { commit: "", pr: "" }, includeCoAuthoredBy: false } : {}),
});

// The prompt goes on stdin and is saved beside the transcript.
export const runSession = (piece, step, prompt) =>
    new Promise((resolve) => {
        fs.mkdirSync(RUNS, { recursive: true });
        fs.rmSync(RESULT, { force: true });
        fs.rmSync(USAGE_FILE, { force: true });
        const stamp = new Date().toISOString().replace(/[:.]/g, "-");
        const name = `${stamp}-${piece.number}-${step.meta.id}`;
        fs.writeFileSync(path.join(RUNS, `${name}.prompt.md`), prompt);
        const out = fs.createWriteStream(path.join(RUNS, `${name}.jsonl`));
        const hidden = secrets();
        // Headless Claude Code stops a session's helpers ten minutes after its last turn; 0 lets
        // them finish and wake it, inside the step's cap.
        const env = { ...process.env, PATH: `${BIN}:${process.env.PATH}`, RELAY_USAGE_FILE: USAGE_FILE, CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS: "0" };
        delete env.RELAY_APP_KEY;
        delete env.DISPATCH_TOKEN;
        delete env.RELAY_BOARD_TOKEN;
        const child = spawn(
            "claude",
            [
                "-p",
                "--model", step.meta.model,
                "--effort", step.meta.effort,
                "--permission-mode", "auto",
                "--output-format", "stream-json",
                "--verbose",
                ...barredTools(step.meta.model),
                "--settings", JSON.stringify(sessionSettings(step)),
            ],
            { cwd: REPO, env, shell: false, stdio: ["pipe", "pipe", "pipe"] },
        );
        child.stdin.end(prompt);
        const began = Date.now();
        let model = null;
        let refused = null;
        let timedOut = false;
        let lastAssistant = null;
        let said = null;
        let limited = false;
        let result = null;
        let compactions = 0;
        const renew = setInterval(() => writeTokenFile().catch((e) => log(`couldn't renew the token: ${e.message}`)), 5 * 60_000);
        const cap = capOf(step.meta.id);
        const timer = setTimeout(() => {
            timedOut = true;
            log(`#${piece.number} ${step.meta.id} ran past ${cap / 60_000} minutes; stopping it`);
            child.kill();
        }, cap);
        let buf = "";
        child.stdout.on("data", (chunk) => {
            buf += chunk;
            let nl;
            while ((nl = buf.indexOf("\n")) >= 0) {
                const line = buf.slice(0, nl);
                buf = buf.slice(nl + 1);
                out.write(redact(line, hidden) + "\n");
                try {
                    const frame = JSON.parse(line);
                    if (frame.type === "system" && frame.subtype === "init" && !model) {
                        model = frame.model;
                        refused = initProblem(frame, step.meta.model);
                        if (refused) {
                            log(`${refused}; stopping the session`);
                            child.kill();
                        }
                    }
                    if (frame.type === "assistant") {
                        lastAssistant = frame;
                        const text = frame.parent_tool_use_id ? null : frame.message?.content?.findLast?.((c) => c.type === "text")?.text;
                        if (text) said = text;
                    }
                    if (frame.type === "result") {
                        result = frame;
                        limited ||= hitLimit(frame);
                    }
                    if (frame.type === "rate_limit_event") fs.writeFileSync(USAGE_FILE, JSON.stringify(parseUsage(frame.rate_limit_info)));
                    if (frame.type === "system" && frame.subtype === "compact_boundary") compactions++;
                } catch {
                    // non-JSON line
                }
            }
        });
        child.stderr.on("data", (chunk) => out.write(redact(String(chunk), hidden)));
        child.on("close", (code) => {
            clearTimeout(timer);
            clearInterval(renew);
            out.end(redact(buf, hidden));
            // A session that never said how it started costs no attempt: the CLI changed, not the step.
            if (!model && !refused && !timedOut) refused = initProblem(null, step.meta.model);
            const stats = { ...sessionStats(lastAssistant, result, step.meta.model, compactions), minutes: (Date.now() - began) / 60_000 };
            resolve({ code, model, refused, timedOut, stats, limited, said });
        });
    });

// The tools a model's session goes without: Haiku re-arms Monitor instead of waiting (M5: 89 and
// 124 calls in two builds, 28% of Haiku's spend), so it waits in the foreground.
export const barredTools = (model) => (/haiku/i.test(model ?? "") ? ["--disallowedTools", "Monitor"] : []);
