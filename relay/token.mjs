// Installation tokens for the sansfiat-relay GitHub App, from RELAY_APP_ID and RELAY_APP_KEY.
//
//   node relay/token.mjs    # print a token (for a workflow step that needs one)
//
// A token lasts an hour and a step job runs for up to 345 minutes, so the crew asks for a
// token before each GitHub call and gets the cached one until it has under 15 minutes left.

import crypto from "node:crypto";
import { fileURLToPath } from "node:url";

const API = "https://api.github.com";
const REFRESH_MS = 15 * 60_000;

const b64url = (data) => Buffer.from(data).toString("base64url");

// A JWT the App signs for itself, good for nine minutes (GitHub allows ten). Backdated a
// minute for clock drift.
export const appJwt = (appId, key, now = Date.now()) => {
    const iat = Math.floor(now / 1000) - 60;
    const head = b64url(JSON.stringify({ alg: "RS256", typ: "JWT" }));
    const body = b64url(JSON.stringify({ iat, exp: iat + 540, iss: String(appId) }));
    const sig = crypto.createSign("RSA-SHA256").update(`${head}.${body}`).sign(key);
    return `${head}.${body}.${b64url(sig)}`;
};

export const call = async (method, route, jwt, body) => {
    const res = await fetch(`${API}${route}`, {
        method,
        headers: { Accept: "application/vnd.github+json", Authorization: `Bearer ${jwt}`, ...(body ? { "Content-Type": "application/json" } : {}) },
        ...(body ? { body: JSON.stringify(body) } : {}),
    });
    if (!res.ok) throw new Error(`GitHub ${method} ${route}: HTTP ${res.status} ${await res.text()}`);
    return res.json();
};

// What a session's token may do: the work a step does, and no secrets, workflows or settings.
export const SESSION_PERMISSIONS = {
    contents: "write",
    issues: "write",
    pull_requests: "write",
    actions: "read",
    checks: "read",
    statuses: "read",
};

const cached = {};

// `wanted` as far as the installation grants it (`granted`, the installation's permissions): a
// permission it lacks is left out and a write it holds as read is asked as read, since asking
// for more than it has fails the mint. No `granted` asks for `wanted` as it is.
export const narrowTo = (wanted, granted) => {
    if (!granted) return wanted;
    const rank = { read: 1, write: 2, admin: 3 };
    const out = {};
    for (const [k, level] of Object.entries(wanted)) {
        const has = granted[k];
        if (!has) continue;
        out[k] = rank[has] >= rank[level] ? level : has;
    }
    return out;
};

// A token of `kind`, minted again when under 15 minutes remain; `permissions` narrows it.
const mint = async (kind, repo, permissions, appId, key, send) => {
    const hit = cached[`${kind}:${repo}`];
    if (hit && hit.expires - Date.now() > REFRESH_MS) return hit.token;
    if (!appId || !key) throw new Error("RELAY_APP_ID and RELAY_APP_KEY must be set");
    const jwt = appJwt(appId, key);
    const { id, permissions: granted } = await send("GET", `/repos/${repo}/installation`, jwt);
    const asked = permissions ? { permissions: narrowTo(permissions, granted) } : undefined;
    const { token, expires_at } = await send("POST", `/app/installations/${id}/access_tokens`, jwt, asked);
    cached[`${kind}:${repo}`] = { token, expires: new Date(expires_at).getTime() };
    return token;
};

// What the App's installation on `repo` may do, as GitHub grants it.
export const installationPermissions = async (repo, appId = process.env.RELAY_APP_ID, key = process.env.RELAY_APP_KEY, send = call) => {
    if (!appId || !key) throw new Error("RELAY_APP_ID and RELAY_APP_KEY must be set");
    return (await send("GET", `/repos/${repo}/installation`, appJwt(appId, key))).permissions ?? {};
};

// The App's full installation token for `repo` ("owner/name"): the crew's own, which can also
// write the environment's secrets.
export const appToken = (repo, appId = process.env.RELAY_APP_ID, key = process.env.RELAY_APP_KEY, send = call) =>
    mint("full", repo, null, appId, key, send);

// The narrowed token that sessions read, cached on its own.
export const sessionToken = (repo, appId = process.env.RELAY_APP_ID, key = process.env.RELAY_APP_KEY, send = call) =>
    mint("session", repo, SESSION_PERMISSIONS, appId, key, send);

if (process.argv[1] === fileURLToPath(import.meta.url)) {
    appToken(process.env.GITHUB_REPOSITORY ?? "DontPanic345/sansfiat")
        .then((t) => console.log(t))
        .catch((e) => {
            console.error(e.message);
            process.exit(1);
        });
}
