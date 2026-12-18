import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { claude } from "./vendors/claude.mjs";
import { codex, makeCodex, turnCost } from "./vendors/codex.mjs";
import { vendorOf, modelVendor, ranOn } from "./vendors/index.mjs";
import { appToken, sessionToken, narrowTo, installationPermissions } from "./token.mjs";
import { runSession, sessionEnv } from "./session.mjs";
import { freeStop } from "./steps.mjs";
import { crewFiles } from "./commands.mjs";
import { sessionPrompt } from "./prompt.mjs";
import { RUNS, redact } from "./base.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));

test("Claude's reader gives what main's session.mjs read from the same real stream", () => {
    const step = { meta: { id: "spec-review", model: "opus", effort: "medium" } };
    const r = claude.reader(step, claude.models(step.meta));
    for (const line of fs.readFileSync(path.join(HERE, "vendors/fixtures/claude.jsonl"), "utf8").split("\n")) r.line(line);
    const rec = r.end();
    // Computed with main's sessionStats, hitLimit and runSession loop on the same lines.
    assert.equal(rec.model, "claude-opus-5-5");
    assert.equal(rec.refused, null);
    assert.equal(rec.cost, 0.7143329999999999);
    assert.equal(rec.context, 7);
    assert.equal(rec.compactions, 1);
    assert.equal(rec.limited, false);
    assert.match(rec.said, /^The plan for #556 holds, with three fixes\./);
    assert.match(rec.said, /`notes.md` records these changes for the builds\.$/);
    assert.equal(rec.usage.session, 73);
    assert.equal(rec.usage.weekly, 15);
    assert.equal(rec.usage.weeklyResetsAt.toISOString(), "2026-12-05T09:00:00.000Z");
});

test("Claude's rung is its own model, and the registry knows it", () => {
    assert.deepEqual(claude.models({ model: "haiku", effort: "high" }), { model: "haiku", effort: "high", board: "haiku" });
    assert.equal(vendorOf("claude"), claude);
    assert.throws(() => vendorOf("nobody"), /no vendor nobody/);
    const { cmd, args } = claude.command({ meta: {} }, { model: "haiku", effort: "low" });
    assert.equal(cmd, "claude");
    assert.ok(args.includes("--disallowedTools"));
});

// A vendor whose CLI is `node -e` printing frames of its own: { say, usage, done }.
const fake = (script, { hook = true, secret = "fake-secret-value-123" } = {}) => ({
    name: "fake",
    hook,
    secrets: { env: ["FAKE_VENDOR_TOKEN"], extra: () => [secret] },
    models: (rung) => ({ ...rung, board: rung.model }),
    install: () => {},
    version: () => "fake 1.0",
    command: () => ({ cmd: process.execPath, args: ["-e", script], env: { FAKE_ENV: "1" } }),
    reader: () => {
        let said = null;
        let usage = null;
        return {
            get usage() {
                return usage;
            },
            refused: null,
            line(text) {
                try {
                    const f = JSON.parse(text);
                    if (f.say) said = f.say;
                    if (f.session != null) usage = { session: f.session, weekly: 10, weeklyResetsAt: new Date(), sessionResetsAt: null };
                } catch {
                    // not a frame
                }
            },
            poll() {},
            end: () => ({ model: "fake-model", refused: null, said, cost: 0.5, context: 12, compactions: 0, usage, limited: false }),
        };
    },
    usage: async () => null,
    before: async () => {},
    after: async () => {},
    signedIn: true,
});

const piece = { number: 9999 };
const stepOf = () => ({ meta: { id: "build-1", model: "haiku", effort: "low" } });
const transcripts = () => (fs.existsSync(RUNS) ? fs.readdirSync(RUNS) : []).filter((f) => f.includes("-9999-") && f.endsWith(".jsonl"));
const cleanUp = () => transcripts().forEach((f) => fs.rmSync(path.join(RUNS, f.replace(/\.jsonl$/, ".prompt.md")), { force: true }) || fs.rmSync(path.join(RUNS, f)));

test("the runner runs a fake vendor: the record arrives and the transcript is redacted", async () => {
    cleanUp();
    const v = fake(`console.log(JSON.stringify({say:"hello fake-secret-value-123"}));console.log(JSON.stringify({say:"done"}))`);
    const res = await runSession(piece, stepOf(), "prompt", v, undefined, { cap: 10_000 });
    assert.equal(res.code, 0);
    assert.equal(res.timedOut, false);
    assert.equal(res.stopped, null);
    assert.equal(res.record.said, "done");
    assert.equal(res.stats.cost, 0.5);
    const text = fs.readFileSync(path.join(RUNS, transcripts()[0]), "utf8");
    assert.ok(!text.includes("fake-secret-value-123"));
    assert.match(text, /hello \*\*\*/);
    cleanUp();
});

test("the runner stops a session at its cap", async () => {
    const res = await runSession(piece, stepOf(), "p", fake("setTimeout(()=>{}, 5000)"), undefined, { cap: 200 });
    assert.equal(res.timedOut, true);
    cleanUp();
});

test("with no hook, the runner stops a session past 85% of the 5-hour window; with one, it doesn't", async () => {
    const script = `console.log(JSON.stringify({session:86}));setTimeout(()=>console.log(JSON.stringify({say:"late"})), 3000)`;
    const res = await runSession(piece, stepOf(), "p", fake(script, { hook: false }), undefined, { cap: 10_000 });
    assert.equal(res.stopped, "window");
    assert.equal(res.record.said, null);
    const quick = `console.log(JSON.stringify({session:86}));console.log(JSON.stringify({say:"on"}))`;
    const hooked = await runSession(piece, stepOf(), "p", fake(quick), undefined, { cap: 10_000 });
    assert.equal(hooked.stopped, null);
    assert.equal(hooked.record.said, "on");
    cleanUp();
});

test("a session's env drops the crew's secrets and every other vendor's, and keeps its own", () => {
    const base = { PATH: "/bin", RELAY_APP_KEY: "k", CLAUDE_CODE_OAUTH_TOKEN: "c", FAKE_VENDOR_TOKEN: "f" };
    const env = sessionEnv(fake(""), base, { FAKE_ENV: "1" });
    assert.equal(env.RELAY_APP_KEY, undefined);
    assert.equal(env.CLAUDE_CODE_OAUTH_TOKEN, undefined);
    assert.equal(env.FAKE_ENV, "1");
    assert.equal(sessionEnv(claude, base, {}).CLAUDE_CODE_OAUTH_TOKEN, "c");
    assert.equal(sessionEnv(claude, base, {}).RELAY_APP_KEY, undefined);
});

test("a session the crew stopped at the window's last mark costs no attempt", () => {
    assert.equal(freeStop({ limited: false, exitOk: false, result: null, after: { session: 80 }, stopped: "window" }), "window");
    assert.equal(freeStop({ limited: true, exitOk: false, result: null, after: null, stopped: "window" }), "limit");
});

test("the crew's code is its modules and its vendors' files, not tests, fixtures or specs", () => {
    const lines = [
        "100644 blob aaa\trelay/base.mjs",
        "100644 blob bbb\trelay/relay.test.mjs",
        "100644 blob ccc\trelay/vendors/claude.mjs",
        "100644 blob ddd\trelay/vendors/prices.json",
        "100644 blob eee\trelay/vendors/fixtures/claude.jsonl",
        "100644 blob fff\trelay/specs/556/spec.md",
        "100644 blob ggg\trelay/README.md",
    ].join("\n");
    assert.equal(crewFiles(lines), "aaa ccc ddd");
});

test("the prompt's window line says a hook repeats the windows, or that the crew stops the session", () => {
    const p = { number: 1, title: "T", steps: [], labels: [], body: "" };
    const step = { meta: { id: "build-1" } };
    const usage = { session: 40, weekly: 20 };
    assert.match(sessionPrompt(p, step, { brief: "# b", prompts: { build: "# Build", session: "# Every" }, usage, vendor: claude }), /a hook tells you both again every 10 minutes and as the 5-hour window passes 70% and 85%\./);
    const quiet = sessionPrompt(p, step, { brief: "# b", prompts: { build: "# Build", session: "# Every" }, usage, vendor: { hook: false } });
    assert.match(quiet, /at 40% and the week at 20% as you start\. No hook repeats them: the crew stops the session itself as the 5-hour window passes 85%, so commit and push as you go\./);
});

// ---- Codex, on fixtures written from m6-relay.md §6.1 and specs/556/codex-probe.md ----

const FIX = path.join(HERE, "vendors/fixtures");
const fixture = (name) => fs.readFileSync(path.join(FIX, name), "utf8");
const sol = { model: "gpt-6.2-sol", effort: "low", board: "sol" };
const quiet = { write: async () => {}, log: () => {}, warn: () => {}, canSave: async () => true, home: () => path.join(os.tmpdir(), "codex-test-home") };

// The record a reader gives for a stream and its rollout, laid under a fresh CODEX_HOME.
const codexRecord = (stream, rollout, ran = sol) => {
    const home = fs.mkdtempSync(path.join(os.tmpdir(), "codex-reader-"));
    const id = JSON.parse(stream.split("\n").find((l) => l.includes("thread.started")) ?? "{}").thread_id;
    if (id && rollout) {
        const dir = path.join(home, "sessions/2026/12/01");
        fs.mkdirSync(dir, { recursive: true });
        fs.writeFileSync(path.join(dir, `rollout-2026-12-01T10-00-00-${id}.jsonl`), rollout);
    }
    let failed = 0;
    const r = makeCodex({ ...quiet, home: () => home, log: () => failed++ }).reader({}, ran);
    for (const line of stream.split("\n")) r.line(line);
    const rec = r.end();
    fs.rmSync(home, { recursive: true });
    return { rec, failed, r };
};

test("§6.1's one-turn probe: model, effort, cost, the windows and the context", () => {
    const { rec } = codexRecord(fixture("codex-probe.jsonl"), fixture("codex-probe.rollout.jsonl"));
    assert.equal(rec.model, "gpt-6.2-sol");
    assert.equal(rec.refused, null);
    assert.equal(rec.said, "ok");
    assert.equal(rec.cost.toFixed(4), "0.0095");
    assert.equal(rec.usage.session, 3);
    assert.equal(rec.usage.weekly, 43);
    assert.equal(rec.usage.sessionResetsAt.getTime(), 1795000000 * 1000);
    assert.equal(rec.usage.weeklyResetsAt.getTime(), 1795400000 * 1000);
    assert.equal(rec.context, 4);
    assert.equal(rec.compactions, 0);
    assert.equal(rec.limited, false);
});

test("a turn past 272K input is priced at the higher rate, and a compaction is counted", () => {
    const { rec } = codexRecord(fixture("codex-compact.jsonl"), fixture("codex-compact.rollout.jsonl"));
    // Turn 1 at $2 / $0.10 / $10: 50K, 150K cached, 3K out. Turn 2 at $4 / $0.10 / $15: 50K, 250K cached, 2K out.
    assert.equal(rec.cost.toFixed(6), (0.1 + 0.015 + 0.03 + 0.2 + 0.025 + 0.03).toFixed(6));
    assert.equal(rec.compactions, 1);
    assert.equal(rec.context, 64);
    assert.equal(turnCost({ input_tokens: 272000, cached_input_tokens: 0, output_tokens: 0 }, "gpt-6.2-astra"), 272000 * 8 / 1e6);
    assert.equal(turnCost({ input_tokens: 272001, cached_input_tokens: 0, output_tokens: 0 }, "gpt-6.2-astra"), 272001 * 16 / 1e6);
});

test("a limit ends the session free; a failed sign-in isn't an attempt; no thread id is refused", () => {
    const limit = codexRecord(fixture("codex-limit.jsonl"), fixture("codex-limit.rollout.jsonl"));
    assert.equal(limit.rec.limited, true);
    assert.equal(limit.rec.refused, null);
    const rollout = codexRecord(fixture("codex-limit.jsonl").split("\n").slice(0, 2).join("\n"), fixture("codex-limit.rollout.jsonl"));
    assert.equal(rollout.rec.limited, true);
    const out = codexRecord(fixture("codex-signin.jsonl"), null);
    assert.ok(out.rec.refused);
    assert.equal(out.failed, 1);
    const none = codexRecord('{"type":"turn.started"}', null);
    assert.match(none.rec.refused, /^Codex .* sent no thread id/);
    const wrong = codexRecord(fixture("codex-probe.jsonl"), fixture("codex-probe.rollout.jsonl"), { ...sol, model: "gpt-6.2-astra" });
    assert.match(wrong.rec.refused, /model mismatch/);
});

test("a failed sign-in sets signedIn false for the run; no CODEX_AUTH_JSON is the same", () => {
    const saved = process.env.CODEX_AUTH_JSON;
    process.env.CODEX_AUTH_JSON = "{}";
    const lines = [];
    const v = makeCodex({ ...quiet, log: (m) => lines.push(m) });
    assert.equal(v.signedIn, true);
    const r = v.reader({}, sol);
    r.line(fixture("codex-signin.jsonl").split("\n")[0]);
    assert.equal(v.signedIn, false);
    assert.deepEqual(lines, ["Codex sign-in: make a new one for `CODEX_AUTH_JSON`"]);
    delete process.env.CODEX_AUTH_JSON;
    const bare = makeCodex({ ...quiet, log: (m) => lines.push(m) });
    assert.equal(bare.signedIn, false);
    assert.equal(bare.signedIn, false);
    assert.equal(lines.length, 2);
    process.env.CODEX_AUTH_JSON = saved ?? "";
    if (saved === undefined) delete process.env.CODEX_AUTH_JSON;
});

test("Codex's six rungs map to §6.5, and its command puts the model and effort where §6.2 does", () => {
    const ladder = [
        [["haiku", "low"], "sol", "low"],
        [["haiku", "medium"], "sol", "low"],
        [["haiku", "high"], "sol", "medium"],
        [["sonnet", "medium"], "sol", "high"],
        [["sonnet", "high"], "astra", "low"],
        [["opus", "low"], "astra", "low"],
        [["opus", "medium"], "astra", "medium"],
    ];
    for (const [[model, effort], board, e] of ladder) assert.deepEqual(codex.models({ model, effort }), { model: `gpt-6.2-${board}`, effort: e, board });
    assert.deepEqual(codex.models({ model: "terra", effort: "high" }), { model: "gpt-6.1-terra", effort: "high", board: "terra" });
    assert.deepEqual(codex.models({ model: "luna", effort: "low" }), { model: "gpt-6-luna", effort: "low", board: "luna" });
    assert.equal(modelVendor("sol"), "codex");
    assert.equal(modelVendor("opus"), null);
    assert.deepEqual(ranOn(claude, { model: "sol", effort: "high" }), { model: "sonnet", effort: "medium", board: "sonnet" });
    assert.deepEqual(ranOn(claude, { model: "luna", effort: "medium" }), { model: "haiku", effort: "low", board: "haiku" });
    assert.deepEqual(ranOn(codex, { model: "sol", effort: "low" }), { model: "gpt-6.2-sol", effort: "low", board: "sol" });
    const { cmd, args, env } = codex.command({}, codex.models({ model: "sonnet", effort: "high" }));
    assert.equal(cmd, "codex");
    assert.deepEqual(args, ["exec", "--json", "-m", "gpt-6.2-astra", "-c", "model_reasoning_effort=low", "--dangerously-bypass-approvals-and-sandbox", "-"]);
    assert.ok(env.CODEX_HOME);
    assert.equal(codex.hook, false);
    const base = { PATH: "/bin", CLAUDE_CODE_OAUTH_TOKEN: "c", CODEX_AUTH_JSON: "j" };
    const session = sessionEnv(codex, base, env);
    assert.equal(session.CLAUDE_CODE_OAUTH_TOKEN, undefined);
    assert.equal(session.CODEX_AUTH_JSON, undefined);
    assert.equal(session.CODEX_HOME, env.CODEX_HOME);
    assert.equal(sessionEnv(claude, base, {}).CODEX_AUTH_JSON, undefined);
});

const AUTH = JSON.stringify({ auth_mode: "chatgpt", tokens: { id_token: "id-token-value-aaaa", access_token: "access-token-value-bbbb", refresh_token: "refresh-token-value-cccc" } });

test("after writes back only when auth.json changed; redaction reaches the tokens inside it", async () => {
    const saved = process.env.CODEX_AUTH_JSON;
    process.env.CODEX_AUTH_JSON = AUTH;
    const home = fs.mkdtempSync(path.join(os.tmpdir(), "codex-auth-"));
    const wrote = [];
    const v = makeCodex({ ...quiet, home: () => home, write: async (t) => wrote.push(t) });
    await v.before();
    assert.equal(fs.readFileSync(path.join(home, "auth.json"), "utf8"), AUTH);
    assert.equal(fs.statSync(path.join(home, "auth.json")).mode & 0o777, 0o600);
    await v.after();
    assert.deepEqual(wrote, []);
    const newer = AUTH.replace("refresh-token-value-cccc", "refresh-token-value-dddd");
    fs.writeFileSync(path.join(home, "auth.json"), newer);
    await v.after();
    assert.deepEqual(wrote, [newer]);
    await v.after();
    assert.equal(wrote.length, 1);
    await v.before();
    assert.equal(fs.readFileSync(path.join(home, "auth.json"), "utf8"), newer);
    const hidden = v.secrets.extra();
    assert.ok(hidden.includes("access-token-value-bbbb") && hidden.includes("refresh-token-value-dddd"));
    assert.equal(redact('{"access_token":"access-token-value-bbbb"}', hidden), '{"access_token":"***"}');
    // A write-back that fails logs and carries on, and the next before() keeps the newer file.
    const failing = makeCodex({ ...quiet, home: () => home, write: async () => { throw new Error("no"); } });
    await failing.before();
    fs.writeFileSync(path.join(home, "auth.json"), newer.replace("dddd", "eeee"));
    await failing.after();
    await failing.before();
    assert.match(fs.readFileSync(path.join(home, "auth.json"), "utf8"), /eeee/);
    fs.rmSync(home, { recursive: true });
    if (saved === undefined) delete process.env.CODEX_AUTH_JSON;
    else process.env.CODEX_AUTH_JSON = saved;
});

test("Codex warns the Relay log once a run when its sign-in can't be saved or is refused", async () => {
    const saved = process.env.CODEX_AUTH_JSON;
    process.env.CODEX_AUTH_JSON = AUTH;
    const home = fs.mkdtempSync(path.join(os.tmpdir(), "codex-warn-"));
    const warnings = [];
    const failure = new Error("Command failed: gh secret set CODEX_AUTH_JSON --env relay\nfailed to fetch public key: HTTP 403: Resource not accessible by integration\n");
    const v = makeCodex({ ...quiet, home: () => home, canSave: async () => false, warn: (m, hidden) => warnings.push({ m, hidden }), write: async () => { throw failure; } });
    await v.before();
    await v.before();
    assert.equal(warnings.length, 1);
    assert.match(warnings[0].m, /^Relay can't save Codex's sign-in: .*Environments: write/);
    fs.writeFileSync(path.join(home, "auth.json"), AUTH.replace("cccc", "ffff"));
    await v.after();
    fs.writeFileSync(path.join(home, "auth.json"), AUTH.replace("cccc", "gggg"));
    await v.after();
    assert.equal(warnings.length, 2);
    assert.match(warnings[1].m, /couldn't save it to `CODEX_AUTH_JSON` \(failed to fetch public key: HTTP 403: Resource not accessible by integration\)\. .*make a new sign-in/);
    assert.ok(warnings[1].hidden.includes("refresh-token-value-ffff"));
    v.reader({}, sol).line(fixture("codex-signin.jsonl").split("\n")[0]);
    v.reader({}, sol).line(fixture("codex-signin.jsonl").split("\n")[0]);
    await new Promise((r) => setImmediate(r));
    assert.equal(warnings.length, 3);
    assert.match(warnings[2].m, /^Codex couldn't sign in, so steps held to Codex \(Sol, Astra\) wait/);
    // A permission that can't be read, or a warning that fails, logs and carries on.
    const lines = [];
    const shaky = makeCodex({ ...quiet, home: () => home, log: (m) => lines.push(m), canSave: async () => { throw new Error("offline"); }, warn: () => { throw new Error("down"); } });
    await shaky.before();
    assert.deepEqual(lines, ["Codex sign-in: couldn't read the App's permissions (offline)"]);
    const blocked = makeCodex({ ...quiet, home: () => home, log: (m) => lines.push(m), canSave: async () => false, warn: () => { throw new Error("down"); } });
    await blocked.before();
    assert.equal(lines.at(-1), "couldn't warn the Relay log: down");
    fs.rmSync(home, { recursive: true });
    if (saved === undefined) delete process.env.CODEX_AUTH_JSON;
    else process.env.CODEX_AUTH_JSON = saved;
});

test("the session token is asked for with exactly the sessions' permissions", async () => {
    const { privateKey } = crypto.generateKeyPairSync("rsa", { modulusLength: 2048 });
    const key = privateKey.export({ type: "pkcs8", format: "pem" });
    const calls = [];
    const send = async (method, route, jwt, body) => {
        calls.push({ method, route, body });
        return route.endsWith("/installation") ? { id: 7 } : { token: "ghs_session", expires_at: new Date(Date.now() + 3_600_000).toISOString() };
    };
    assert.equal(await sessionToken("o/r", 1, key, send), "ghs_session");
    assert.deepEqual(calls[1].body, { permissions: { contents: "write", issues: "write", pull_requests: "write", actions: "read", checks: "read", statuses: "read" } });
    assert.equal(calls[1].route, "/app/installations/7/access_tokens");
    // The full token is cached on its own and asks for no narrowing.
    await appToken("o/r", 1, key, send);
    assert.equal(calls[3].body, undefined);
    assert.equal(await sessionToken("o/r", 1, key, send), "ghs_session");
    assert.equal(calls.length, 4);
});

test("the session token asks for no more than the installation grants", () => {
    const wanted = { contents: "write", issues: "write", checks: "read", statuses: "read" };
    assert.deepEqual(narrowTo(wanted, undefined), wanted);
    assert.deepEqual(narrowTo(wanted, { contents: "write", issues: "read", statuses: "read", environments: "write" }), { contents: "write", issues: "read", statuses: "read" });
});

test("the installation's permissions are read with the App's own JWT", async () => {
    const { privateKey } = crypto.generateKeyPairSync("rsa", { modulusLength: 2048 });
    const key = privateKey.export({ type: "pkcs1", format: "pem" });
    const calls = [];
    const send = async (method, route, auth) => {
        calls.push([method, route, auth.split(".").length]);
        return { id: 7, permissions: { contents: "write", environments: "read" } };
    };
    assert.deepEqual(await installationPermissions("o/r", "1", key, send), { contents: "write", environments: "read" });
    assert.deepEqual(calls, [["GET", "/repos/o/r/installation", 3]]);
    await assert.rejects(installationPermissions("o/r", "", key, send), /RELAY_APP_ID and RELAY_APP_KEY/);
});

// A fake `codex` on PATH: prints the fixture stream after writing the fixture rollout under CODEX_HOME.
const withFakeCodex = async (rolloutText, body) => {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), "fake-codex-"));
    const home = path.join(dir, "home");
    fs.writeFileSync(
        path.join(dir, "codex"),
        `#!/usr/bin/env node
const fs = require("node:fs"), path = require("node:path");
let seen = ""; process.stdin.on("data", (c) => (seen += c));
const id = "019a0000-0000-7000-8000-000000000001";
const d = path.join(process.env.CODEX_HOME, "sessions/2026/12/01");
fs.mkdirSync(d, { recursive: true });
fs.writeFileSync(path.join(d, "rollout-2026-12-01T10-00-00-" + id + ".jsonl"), fs.readFileSync(process.env.FAKE_ROLLOUT, "utf8"));
process.stdout.write(fs.readFileSync(process.env.FAKE_STREAM, "utf8"));
if (process.env.FAKE_HANG) setTimeout(() => {}, 20000);
`,
        { mode: 0o755 },
    );
    const roll = path.join(dir, "rollout.jsonl");
    fs.writeFileSync(roll, rolloutText);
    const env = { PATH: process.env.PATH, RUNNER_TEMP: process.env.RUNNER_TEMP, AUTH: process.env.CODEX_AUTH_JSON };
    process.env.PATH = `${dir}:${process.env.PATH}`;
    process.env.FAKE_ROLLOUT = roll;
    process.env.FAKE_STREAM = path.join(FIX, "codex-probe.jsonl");
    process.env.CODEX_AUTH_JSON = AUTH;
    try {
        return await body(makeCodex({ ...quiet, home: () => home }), home);
    } finally {
        process.env.PATH = env.PATH;
        delete process.env.FAKE_ROLLOUT;
        delete process.env.FAKE_STREAM;
        delete process.env.FAKE_HANG;
        if (env.AUTH === undefined) delete process.env.CODEX_AUTH_JSON;
        else process.env.CODEX_AUTH_JSON = env.AUTH;
        fs.rmSync(dir, { recursive: true });
    }
};

test("a fake codex runs through runSession to the record, and at 86% of the 5-hour window the runner stops it", async () => {
    cleanUp();
    await withFakeCodex(fixture("codex-probe.rollout.jsonl"), async (v) => {
        const step = { meta: { id: "build-1", model: "haiku", effort: "low" } };
        const res = await runSession(piece, step, "prompt", v, undefined, { cap: 10_000 });
        assert.equal(res.code, 0);
        assert.equal(res.stopped, null);
        assert.equal(res.record.model, "gpt-6.2-sol");
        assert.equal(res.record.said, "ok");
        assert.equal(res.record.usage.weekly, 43);
        assert.equal(res.stats.cost.toFixed(4), "0.0095");
        const kept = fs.readdirSync(RUNS).filter((f) => f.includes("-9999-") && f.endsWith(".rollout.jsonl"));
        assert.equal(kept.length, 1);
        fs.rmSync(path.join(RUNS, kept[0]));
        cleanUp();
    });
    await withFakeCodex(fixture("codex-probe.rollout.jsonl").replace('"used_percent":3,', '"used_percent":86,'), async (v) => {
        process.env.FAKE_HANG = "1";
        const step = { meta: { id: "build-1", model: "haiku", effort: "low" } };
        const res = await runSession(piece, step, "prompt", v, undefined, { cap: 10_000 });
        assert.equal(res.stopped, "window");
        assert.equal(res.record.usage.session, 86);
        fs.readdirSync(RUNS).filter((f) => f.includes("-9999-") && f.endsWith(".rollout.jsonl")).forEach((f) => fs.rmSync(path.join(RUNS, f)));
        cleanUp();
    });
});
