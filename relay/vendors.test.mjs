import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { claude } from "./vendors/claude.mjs";
import { vendorOf } from "./vendors/index.mjs";
import { runSession, sessionEnv } from "./session.mjs";
import { freeStop } from "./steps.mjs";
import { crewFiles } from "./commands.mjs";
import { sessionPrompt } from "./prompt.mjs";
import { RUNS } from "./base.mjs";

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
const transcripts = () => fs.readdirSync(RUNS).filter((f) => f.includes("-9999-") && f.endsWith(".jsonl"));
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
