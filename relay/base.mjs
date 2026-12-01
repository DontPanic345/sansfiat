// What every part of the crew stands on: where the repo and the run's files are, who the
// owner and the bot are, the log, the shell, and the secrets kept out of transcripts.

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { VENDORS } from "./vendors/index.mjs";

export const HERE = path.dirname(fileURLToPath(import.meta.url));

export const REPO = path.dirname(HERE);

export const RUNS = path.join(HERE, "runs");

export const RESULT = path.join(RUNS, "result.json");

export const OWNER = "DontPanic345";

// The crew's own login: it opens the fixes piece, proposed pieces and the retro.
export const BOT = "sansfiat-relay[bot]";

export const GH_REPO = `${OWNER}/sansfiat`;

// The crew's own secrets, kept from every session. Each vendor names its own (vendors/index.mjs).
export const SECRETS = ["RELAY_APP_KEY", "DISPATCH_TOKEN", "RELAY_BOARD_TOKEN"];

// GitHub tokens (an installation token's `ghs_`, a classic PAT's `ghp_`, a fine-grained
// `github_pat_`), whether or not they're in `secrets`: a session can read the token file.
const GITHUB_TOKEN = /\b(gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,})\b/g;

export const redact = (text, secrets) =>
    secrets
        .filter((s) => s && s.length >= 8)
        .reduce((t, s) => t.split(s).join("***"), text)
        .replace(GITHUB_TOKEN, "***");

export const log = (msg) => {
    const line = `[${new Date().toISOString()}] ${msg}`;
    console.log(line);
    fs.mkdirSync(RUNS, { recursive: true });
    fs.appendFileSync(path.join(RUNS, "crew.log"), line + "\n");
};

export const sh = (cmd, args, opts = {}) =>
    execFileSync(cmd, args, { cwd: REPO, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"], ...opts }).trim();

// Every secret's value, for redacting what is written into transcripts, which become a workflow
// artifact anyone signed in can read.
export const secrets = () => [...SECRETS, ...Object.values(VENDORS).flatMap((v) => v.secrets.env)].map((k) => process.env[k]);

export const readRepo = (f) => (fs.existsSync(path.join(REPO, f)) ? fs.readFileSync(path.join(REPO, f), "utf8") : null);

export const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
