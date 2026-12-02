// Codex as a vendor: `codex exec --json` with the sandbox off, its event stream, the rollout file
// it writes (the model, the windows, the context), and a sign-in the crew keeps alive: the
// `auth.json` that CODEX_AUTH_JSON holds, written before a session and written back after one
// when Codex refreshed it. The shape is index.mjs's.
//
//   node relay/vendors/codex.mjs    # print the 5-hour and weekly percentages

import { execFile, execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseUsage } from "../usage.mjs";

const PRICES = JSON.parse(fs.readFileSync(path.join(path.dirname(fileURLToPath(import.meta.url)), "prices.json"), "utf8"));

// The directory Codex keeps its sign-in and rollouts in: the crew's, not a desktop's.
export const codexHome = () => path.join(process.env.RUNNER_TEMP ?? os.tmpdir(), "relay-codex-home");

// Codex's models by their short names, which a piece's line and the board use.
const OWN = { sol: "gpt-6.2-sol", astra: "gpt-6.2-astra", terra: "gpt-6.1-terra", luna: "gpt-6-luna" };

// §6.5's Codex column. A rung off the map falls to its model's nearest.
const RUNGS = {
    "haiku low": ["sol", "low"],
    "haiku medium": ["sol", "low"],
    "haiku high": ["sol", "medium"],
    "sonnet medium": ["sol", "high"],
    "sonnet high": ["astra", "low"],
    "opus low": ["astra", "low"],
    "opus medium": ["astra", "medium"],
};
const NEAREST = { haiku: ["sol", "low"], sonnet: ["sol", "high"], opus: ["astra", "medium"] };

// A rung in Claude's names goes through the ladder; one of Codex's own names runs as it is.
export const models = (rung) => {
    if (OWN[rung.model]) return { model: OWN[rung.model], effort: rung.effort, board: rung.model };
    const [board, effort] = RUNGS[`${rung.model} ${rung.effort}`] ?? NEAREST[rung.model] ?? ["sol", "high"];
    return { model: OWN[board], effort, board };
};

// The ladder read back: one of Codex's own models as the rung in Claude's names, for a step on it that
// runs elsewhere.
const BACK = {
    "sol low": ["haiku", "medium"],
    "sol medium": ["haiku", "high"],
    "sol high": ["sonnet", "medium"],
    "astra low": ["sonnet", "high"],
    "astra medium": ["opus", "medium"],
    "astra high": ["opus", "high"],
};
const BACK_NEAREST = { sol: ["sonnet", "medium"], astra: ["opus", "medium"], terra: ["haiku", "medium"], luna: ["haiku", "low"] };

export const rung = ({ model, effort }) => {
    const [m, e] = BACK[`${model} ${effort}`] ?? BACK_NEAREST[model] ?? [model, effort];
    return { model: m, effort: e };
};

// A turn's cost at list price: uncached input, cached input and output, at the higher rates when
// the turn's input is past the model's threshold.
export const turnCost = (usage, model) => {
    const p = PRICES[model];
    if (!p || !usage) return 0;
    const input = usage.input_tokens ?? 0;
    const cached = usage.cached_input_tokens ?? 0;
    const over = input > p.threshold;
    const inRate = over ? p.inputOver : p.input;
    const outRate = over ? p.outputOver : p.output;
    return ((input - cached) * inRate + cached * p.cached + (usage.output_tokens ?? 0) * outRate) / 1e6;
};

const SIGN_IN = /\b401\b|unauthori[sz]ed|not (?:logged|signed) in|log (?:out|in) and (?:sign|log) in|refresh token|token_expired|invalid_grant|sign in again|please (?:log|sign) in/i;
const LIMIT = /usage limit reached|\b429\b|rate[_ ]limit(?:ed| reached)/i;

// The token strings inside an auth.json, wherever they sit in it.
export const authTokens = (text) => {
    const found = [];
    const walk = (v, key) => {
        if (typeof v === "string" && /^(?:access|refresh|id)_token$/.test(key ?? "")) found.push(v);
        else if (v && typeof v === "object") for (const [k, x] of Object.entries(v)) walk(x, k);
    };
    try {
        walk(JSON.parse(text ?? ""));
    } catch {
        // not JSON
    }
    return found;
};

const findRollout = (home, id) => {
    try {
        const f = fs.readdirSync(path.join(home, "sessions"), { recursive: true }).find((n) => path.basename(n).startsWith("rollout-") && n.endsWith(`-${id}.jsonl`));
        return f ? path.join(home, "sessions", f) : null;
    } catch {
        return null;
    }
};

const iso = (secs) => (secs == null ? null : new Date(secs * 1000).toISOString());

// The rollout's `rate_limits` as parseUsage's shape; null when it lacks a window.
const windows = (r) => {
    if (!r?.primary || !r?.secondary) return null;
    try {
        return parseUsage({
            limits: [
                { kind: "session", percent: r.primary.used_percent, resets_at: iso(r.primary.resets_at) },
                { kind: "weekly_all", percent: r.secondary.used_percent, resets_at: iso(r.secondary.resets_at) },
            ],
        });
    } catch {
        return null;
    }
};

let cliText;
const version = () => {
    if (cliText === undefined) {
        try {
            cliText = `Codex ${execFileSync("codex", ["--version"], { encoding: "utf8" }).trim().replace(/^codex(?:-cli)?\s*/i, "")}`;
        } catch {
            cliText = "Codex (unknown version)";
        }
    }
    return cliText;
};

// Reads the --json stream a line at a time (the thread id, each turn's usage, the last message)
// and the rollout file on each poll (the model, the windows, the context, compactions and a limit).
const makeReader = (ran, home, onSignInFailed) => {
    let thread = null;
    let rollout = null;
    let offset = 0;
    let partial = "";
    let model = null;
    let refused = null;
    let said = null;
    let cost = 0;
    let context = 0;
    let compactions = 0;
    let usage = null;
    let limited = false;
    let failedSignIn = false;
    const rolloutLine = (text) => {
        let e;
        try {
            e = JSON.parse(text);
        } catch {
            return;
        }
        const p = e.payload ?? {};
        if (e.type === "turn_context" && p.model && !model) {
            model = p.model;
            if (model !== ran.model) refused ??= `model mismatch: wanted ${ran.model}, got ${model}`;
        }
        if (e.type === "compacted") compactions++;
        if (e.type === "event_msg" && p.type === "token_count") {
            const last = p.info?.last_token_usage;
            if (last && p.info.model_context_window) context = Math.round((((last.input_tokens ?? 0) + (last.output_tokens ?? 0)) / p.info.model_context_window) * 100);
            usage = windows(p.rate_limits) ?? usage;
            if (p.rate_limits?.rate_limit_reached_type) limited = true;
        }
    };
    const poll = () => {
        if (!thread) return;
        rollout ??= findRollout(home, thread);
        if (!rollout) return;
        let size;
        try {
            size = fs.statSync(rollout).size;
        } catch {
            return;
        }
        if (size <= offset) return;
        const fd = fs.openSync(rollout, "r");
        const buf = Buffer.alloc(size - offset);
        fs.readSync(fd, buf, 0, buf.length, offset);
        fs.closeSync(fd);
        offset = size;
        const lines = (partial + buf.toString("utf8")).split("\n");
        partial = lines.pop();
        lines.forEach(rolloutLine);
    };
    return {
        get usage() {
            return usage;
        },
        get refused() {
            return refused;
        },
        get files() {
            return rollout ? [{ suffix: "rollout.jsonl", path: rollout }] : [];
        },
        line(text) {
            let e;
            try {
                e = JSON.parse(text);
            } catch {
                return;
            }
            if (e.type === "thread.started") thread ??= e.thread_id;
            if (e.type === "item.completed" && e.item?.type === "agent_message" && e.item.text) said = e.item.text;
            if (e.type === "turn.completed") cost += turnCost(e.usage, ran.model);
            if (e.type === "error" || e.type === "turn.failed") {
                const msg = JSON.stringify(e);
                if (SIGN_IN.test(msg) && !LIMIT.test(msg)) failedSignIn = true;
                else if (LIMIT.test(msg)) limited = true;
            }
            if (failedSignIn && !refused) {
                refused = "Codex couldn't sign in";
                onSignInFailed();
            }
            poll();
        },
        poll,
        // A session that never sent a thread id costs no attempt: the CLI changed, not the step.
        end({ timedOut = false } = {}) {
            poll();
            if (!thread && !refused && !timedOut) refused = `${version()} sent no thread id: its --json stream may have changed`;
            return { model, refused, said, cost, context, compactions, usage, limited };
        },
    };
};

// A Codex vendor. `write` puts a refreshed auth.json back into CODEX_AUTH_JSON, given its text.
export const makeCodex = ({ write = writeBack, home = codexHome, log = defaultLog } = {}) => {
    let failed = false;
    let noted = false;
    let written = null; // what before() last put in auth.json
    let current = null; // the newest auth.json this run has seen: the next before() writes it
    const auth = () => path.join(home(), "auth.json");
    const signIn = () => {
        const source = current ?? process.env.CODEX_AUTH_JSON;
        if (!source) throw new Error("Codex isn't set up: no CODEX_AUTH_JSON");
        fs.mkdirSync(home(), { recursive: true });
        fs.writeFileSync(auth(), source, { mode: 0o600 });
        fs.chmodSync(auth(), 0o600);
        written = source;
    };
    const onSignInFailed = () => {
        failed = true;
        log("Codex sign-in: make a new one for `CODEX_AUTH_JSON`");
    };
    const vendor = {
        name: "codex",
        hook: false,
        secrets: { env: ["CODEX_AUTH_JSON"], keep: [], extra: () => [...authTokens(process.env.CODEX_AUTH_JSON), ...authTokens(current), ...authTokens(written)] },
        models,
        own: Object.keys(OWN),
        rung,
        install: () => execFileSync("npm", ["install", "-g", "@openai/codex@latest"], { stdio: "inherit" }),
        version,
        command: (step, ran) => ({
            cmd: "codex",
            args: ["exec", "--json", "-m", ran.model, "-c", `model_reasoning_effort=${ran.effort}`, "--dangerously-bypass-approvals-and-sandbox", "-"],
            env: { CODEX_HOME: home() },
        }),
        reader: (step, ran) => makeReader(ran, home(), onSignInFailed),
        usage: async () => {
            if (!vendor.signedIn) throw new Error("Codex isn't signed in: make a new one for `CODEX_AUTH_JSON`");
            await vendor.before();
            try {
                return await probe(home(), onSignInFailed);
            } finally {
                await vendor.after();
            }
        },
        before: async () => {
            if (!vendor.signedIn) throw new Error("Codex isn't signed in");
            signIn();
        },
        // After every session and probe, crashed ones too: Codex replaces its token as it runs.
        after: async () => {
            let now;
            try {
                now = fs.readFileSync(auth(), "utf8");
            } catch {
                return;
            }
            if (now === written) return;
            current = now;
            written = now;
            try {
                await write(now);
                log("Codex sign-in: wrote the refreshed auth.json back to CODEX_AUTH_JSON");
            } catch (e) {
                log(`Codex sign-in: couldn't write the refreshed auth.json back (${e.message}); this run keeps the newer file`);
            }
        },
        get signedIn() {
            if (!failed && process.env.CODEX_AUTH_JSON) return true;
            if (!failed && current) return true;
            if (!failed && !noted) {
                noted = true;
                log("Codex isn't set up: no CODEX_AUTH_JSON, so every step runs on Claude");
            }
            return false;
        },
    };
    return vendor;
};

const defaultLog = (msg) => import("../base.mjs").then((b) => b.log(msg));

// `gh secret set` seals the value with the environment's public key itself. The App's full
// token does it; a session's token never could.
const writeBack = async (text) => {
    const { token } = await import("../github.mjs");
    const { GH_REPO } = await import("../base.mjs");
    execFileSync("gh", ["secret", "set", "CODEX_AUTH_JSON", "--env", "relay", "--repo", GH_REPO], {
        input: text,
        env: { ...process.env, GH_TOKEN: await token() },
        stdio: ["pipe", "pipe", "pipe"],
    });
};

// A one-word session on Sol, whose rollout carries the windows.
const probe = (home, onSignInFailed) =>
    new Promise((resolve, reject) => {
        const ran = models({ model: "haiku", effort: "low" });
        const reader = makeReader(ran, home, onSignInFailed);
        let buf = "";
        const child = execFile(
            "codex",
            ["exec", "--json", "-m", ran.model, "-c", `model_reasoning_effort=${ran.effort}`, "reply ok"],
            { timeout: 180_000, maxBuffer: 10_000_000, env: { ...Object.fromEntries(Object.entries(process.env).filter(([k]) => k !== "CODEX_AUTH_JSON")), CODEX_HOME: home } },
            (err) => {
                if (buf) reader.line(buf);
                const rec = reader.end();
                if (rec.usage) return resolve(rec.usage);
                reject(new Error(rec.refused ?? (err ? err.message : "no rate_limits in the probe's rollout")));
            },
        );
        child.stdout.on("data", (chunk) => {
            buf += chunk;
            let nl;
            while ((nl = buf.indexOf("\n")) >= 0) {
                reader.line(buf.slice(0, nl));
                buf = buf.slice(nl + 1);
            }
        });
        child.stdin?.end();
    });

export const codex = makeCodex();

if (process.argv[1] === fileURLToPath(import.meta.url)) {
    codex
        .usage()
        .then((u) => console.log(`${u.session}% of the 5-hour window, ${u.weekly}% of the week (resets ${u.weeklyResetsAt.toISOString()}), from a probe`))
        .catch((e) => {
            console.error(e.message);
            process.exit(1);
        });
}
