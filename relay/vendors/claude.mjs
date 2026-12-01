// Claude Code as a vendor: `claude -p` in auto mode, its stream-json, its usage windows (usage.mjs)
// and the hook that repeats them to the session (usage-hook.mjs). The shape is index.mjs's.

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseUsage, readUsage } from "../usage.mjs";

const RELAY = path.dirname(path.dirname(fileURLToPath(import.meta.url)));

// The usage windows as the session's own stream last gave them, for the hook.
const USAGE_FILE = path.join(process.env.RUNNER_TEMP ?? os.tmpdir(), "relay-usage.json");

// The CLI isn't pinned, so each run records the version it got.
let cli;

export const cliVersion = () => {
    if (cli === undefined) {
        try {
            cli = `Claude Code ${execFileSync("claude", ["--version"], { encoding: "utf8" }).trim()}`;
        } catch {
            cli = "Claude Code (unknown version)";
        }
    }
    return cli;
};

// The session's init frame says what it really got. A model the user's default overrode,
// or a session without auto mode, can't do the step.
export const initProblem = (frame, model) => {
    if (!frame) return `${cliVersion()} sent no init frame: its stream-json may have changed`;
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

// The tools a model's session goes without: Haiku re-arms Monitor instead of waiting (M5: 89 and
// 124 calls in two builds, 28% of Haiku's spend), so it waits in the foreground.
export const barredTools = (model) => (/haiku/i.test(model ?? "") ? ["--disallowedTools", "Monitor"] : []);

// The hook tells the session its usage windows as it works. A twinned spec's runs commit
// without the co-author trailer, since the pick reads both branches blind.
const sessionSettings = (step) => ({
    hooks: { PostToolUse: [{ hooks: [{ type: "command", command: `node "${path.join(RELAY, "usage-hook.mjs")}"`, timeout: 20 }] }] },
    ...(step.meta.branch ? { attribution: { commit: "", pr: "" }, includeCoAuthoredBy: false } : {}),
});

// Reads the stream-json a line at a time: the init frame, the assistant's last text, the
// result, the windows (written for the hook too) and the compactions.
const reader = (step, ran) => {
    fs.rmSync(USAGE_FILE, { force: true });
    let model = null;
    let refused = null;
    let lastAssistant = null;
    let said = null;
    let limited = false;
    let result = null;
    let compactions = 0;
    let usage = null;
    return {
        get usage() {
            return usage;
        },
        get refused() {
            return refused;
        },
        line(text) {
            let frame;
            try {
                frame = JSON.parse(text);
            } catch {
                return;
            }
            if (frame.type === "system" && frame.subtype === "init" && !model) {
                model = frame.model;
                refused = initProblem(frame, ran.model);
            }
            if (frame.type === "assistant") {
                lastAssistant = frame;
                const t = frame.parent_tool_use_id ? null : frame.message?.content?.findLast?.((c) => c.type === "text")?.text;
                if (t) said = t;
            }
            if (frame.type === "result") {
                result = frame;
                limited ||= hitLimit(frame);
            }
            if (frame.type === "rate_limit_event") {
                try {
                    usage = parseUsage(frame.rate_limit_info);
                    fs.writeFileSync(USAGE_FILE, JSON.stringify(usage));
                } catch {
                    // a frame without both windows
                }
            }
            if (frame.type === "system" && frame.subtype === "compact_boundary") compactions++;
        },
        poll() {},
        // A session that never said how it started costs no attempt: the CLI changed, not the step.
        end({ timedOut = false } = {}) {
            if (!model && !refused && !timedOut) refused = initProblem(null, ran.model);
            return { model, refused, said, usage, limited, ...sessionStats(lastAssistant, result, ran.model, compactions) };
        },
    };
};

export const claude = {
    name: "claude",
    hook: true,
    secrets: { env: ["CLAUDE_CODE_OAUTH_TOKEN"], extra: () => [] },
    // §6.5's Claude column: the rung is its own model.
    models: (rung) => ({ model: rung.model, effort: rung.effort, board: rung.model }),
    install: () => execFileSync("npm", ["install", "-g", "@anthropic-ai/claude-code@latest"], { stdio: "inherit" }),
    version: cliVersion,
    command: (step, ran) => ({
        cmd: "claude",
        args: [
            "-p",
            "--model", ran.model,
            "--effort", ran.effort,
            "--permission-mode", "auto",
            "--output-format", "stream-json",
            "--verbose",
            ...barredTools(ran.model),
            "--settings", JSON.stringify(sessionSettings(step)),
        ],
        // Headless Claude Code stops a session's helpers ten minutes after its last turn; 0 lets
        // them finish and wake it, inside the step's cap.
        env: { RELAY_USAGE_FILE: USAGE_FILE, CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS: "0" },
    }),
    reader,
    usage: async () => {
        // base.mjs reads the registry for its secrets, so the log is loaded when it's used.
        const { log } = await import("../base.mjs");
        const { route, usage } = await readUsage();
        log(`usage from the ${route} route`);
        return usage;
    },
    before: async () => {},
    after: async () => {},
    signedIn: true,
};
