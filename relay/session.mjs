// The session runner: one session per step on the step's vendor (vendors/index.mjs), its
// identity and token, its transcript, its cap, and the crew's own stop at the window's last mark
// for a vendor whose session hears no hook.

import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { MARKS } from "./usage-hook.mjs";
import { VENDORS, ranOn } from "./vendors/index.mjs";
import { REPO, RUNS, RESULT, SECRETS, redact, log, sh, secrets } from "./base.mjs";
import { capOf } from "./steps.mjs";
import { sessionToken, github } from "./github.mjs";
import { git } from "./git.mjs";

// The token sessions use for git and `gh`, rewritten as the crew's token is renewed, so a
// session never holds the App's key and never outlives its token.
const TOKEN_FILE = path.join(process.env.RUNNER_TEMP ?? os.tmpdir(), "relay-token");

const BIN = path.join(process.env.RUNNER_TEMP ?? os.tmpdir(), "relay-bin");

export const writeTokenFile = async () => fs.writeFileSync(TOKEN_FILE, await sessionToken(), { mode: 0o600 });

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

// How often the runner polls the reader, for facts a vendor writes to a file.
const POLL_MS = 5_000;

// The env a vendor's session gets: the crew's, with the gh wrapper first on PATH, the vendor's
// own additions, and none of the crew's secrets or another vendor's; a vendor's own go too unless
// its `secrets.keep` is absent or names them.
export const sessionEnv = (vendor, base, extra) => {
    const env = { ...base, PATH: `${BIN}:${base.PATH}`, ...extra };
    const others = Object.values(VENDORS).filter((v) => v.name !== vendor.name).flatMap((v) => v.secrets.env);
    const own = vendor.secrets.env.filter((k) => vendor.secrets.keep && !vendor.secrets.keep.includes(k));
    for (const k of [...SECRETS, ...others, ...own]) delete env[k];
    return env;
};

// Runs `step` on `vendor` with the model it maps the rung to (`ran`). The prompt goes on stdin
// and is saved beside the transcript. Resolves with { code, record, timedOut, stopped, stats }:
// `stopped` is "refused" when the session can't do the step, "window" when the crew stopped a
// session with no hook at the 5-hour window's last mark, or null. `cap` overrides the step's.
export const runSession = (piece, step, prompt, vendor, ran = ranOn(vendor, step.meta), { cap = capOf(step.meta.id) } = {}) =>
    new Promise((resolve) => {
        fs.mkdirSync(RUNS, { recursive: true });
        fs.rmSync(RESULT, { force: true });
        const stamp = new Date().toISOString().replace(/[:.]/g, "-");
        const name = `${stamp}-${piece.number}-${step.meta.id}`;
        fs.writeFileSync(path.join(RUNS, `${name}.prompt.md`), prompt);
        const out = fs.createWriteStream(path.join(RUNS, `${name}.jsonl`));
        const began = Date.now();
        let timedOut = false;
        let stopped = null;
        let child;
        let renew;
        let timer;
        let poll;
        const finish = (code, reader) => {
            clearTimeout(timer);
            clearInterval(renew);
            clearInterval(poll);
            const record = reader.end({ timedOut });
            const hidden = [...secrets(), ...vendor.secrets.extra()];
            for (const f of reader.files ?? []) {
                if (fs.existsSync(f.path)) fs.writeFileSync(path.join(RUNS, `${name}.${f.suffix}`), redact(fs.readFileSync(f.path, "utf8"), hidden));
            }
            if (record.refused && !stopped) stopped = "refused";
            const stats = { cost: record.cost ?? 0, context: record.context ?? 0, compactions: record.compactions ?? 0, minutes: (Date.now() - began) / 60_000 };
            Promise.resolve(vendor.after())
                .catch((e) => log(`${vendor.name}: after the session: ${e.message}`))
                .then(() => resolve({ code, record, timedOut, stopped, stats }));
        };
        Promise.resolve(vendor.before()).then(
            () => start(),
            (e) => {
                log(`${vendor.name}: before the session: ${e.message}`);
                out.end();
                finish(null, { end: () => ({ model: null, refused: `${vendor.name} couldn't start: ${e.message}`, said: null, usage: null, limited: false }) });
            },
        );
        const start = () => {
            const hidden = [...secrets(), ...vendor.secrets.extra()];
            const reader = vendor.reader(step, ran);
            const { cmd, args, env } = vendor.command(step, ran);
            child = spawn(cmd, args, { cwd: REPO, env: sessionEnv(vendor, process.env, env), shell: false, stdio: ["pipe", "pipe", "pipe"] });
            child.stdin.on("error", () => {});
            child.stdin.end(prompt);
            renew = setInterval(() => writeTokenFile().catch((e) => log(`couldn't renew the token: ${e.message}`)), 5 * 60_000);
            timer = setTimeout(() => {
                timedOut = true;
                log(`#${piece.number} ${step.meta.id} ran past ${cap / 60_000} minutes; stopping it`);
                child.kill();
            }, cap);
            // After each line and each poll: a refusal ends the session, and so does the window's
            // last mark when no hook tells the session to stop itself.
            const check = () => {
                if (stopped) return;
                if (reader.refused) {
                    stopped = "refused";
                    log(`${reader.refused}; stopping the session`);
                    child.kill();
                } else if (!vendor.hook && (reader.usage?.session ?? 0) >= MARKS[1]) {
                    stopped = "window";
                    log(`#${piece.number} ${step.meta.id}: the 5-hour window passed ${MARKS[1]}%; stopping it`);
                    child.kill();
                }
            };
            poll = setInterval(() => {
                reader.poll();
                check();
            }, POLL_MS);
            let buf = "";
            child.stdout.on("data", (chunk) => {
                buf += chunk;
                let nl;
                while ((nl = buf.indexOf("\n")) >= 0) {
                    const line = buf.slice(0, nl);
                    buf = buf.slice(nl + 1);
                    out.write(redact(line, hidden) + "\n");
                    reader.line(line);
                    check();
                }
            });
            child.stderr.on("data", (chunk) => out.write(redact(String(chunk), hidden)));
            child.on("close", (code) => {
                if (buf) reader.line(buf);
                out.end(redact(buf, hidden));
                reader.poll();
                finish(code, reader);
            });
        };
    });
