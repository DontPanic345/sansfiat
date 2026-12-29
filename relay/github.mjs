// GitHub, which holds the crew's state: the REST and GraphQL calls, and the pieces and steps
// read from and written to their issues.

import { appToken, sessionToken as appSessionToken } from "./token.mjs";
import { OWNER, GH_REPO, log } from "./base.mjs";
import { readMeta, writeMeta, afterOf, isRetro, isFixes, waitsFor, withStatus } from "./steps.mjs";

export const LOG_TITLE = "Relay log";

// The run log's issue for a milestone: one each, so the latest status is a short scroll.
export const logTitle = (milestone) => (milestone ? `${LOG_TITLE}: ${milestone.title}` : LOG_TITLE);

export const token = () => appToken(GH_REPO);

// The narrowed token a session reads from its token file.
export const sessionToken = () => appSessionToken(GH_REPO);

const request = async (method, url, body, auth) => {
    const res = await fetch(url, {
        method,
        headers: {
            Accept: "application/vnd.github+json",
            Authorization: `Bearer ${auth ?? (await token())}`,
            ...(body ? { "Content-Type": "application/json" } : {}),
        },
        body: body ? JSON.stringify(body) : undefined,
    });
    if (!res.ok) throw new Error(`GitHub ${method} ${url}: HTTP ${res.status} ${await res.text()}`);
    return res.status === 204 ? null : res.json();
};

// A line that starts a block of its own: a list item, heading, quote, table row, fence, HTML,
// rule or a piece's field.
const BLOCK = /^\s*([-*+] |\d+[.)] |#|>|\||```|~~~|<|---|\*\*\*|___|\*\*[^*\n]+:|[A-Z][\w-]*:\s)/;
// A line nothing joins onto.
const ALONE = /^\s*(#|\||```|~~~|<|---|\*\*\*|___)|( {2}|\\)$/;

// Markdown with each paragraph and list item on one line, so GitHub wraps it to the screen.
export const unwrap = (md) => {
    const out = [];
    let fenced = false;
    for (const line of md.replaceAll("\r\n", "\n").split("\n")) {
        const prev = out.at(-1);
        const fence = /^\s*(```|~~~)/.test(line);
        if (!fenced && !fence && prev?.trim() && line.trim() && !BLOCK.test(line) && !ALONE.test(prev)) out[out.length - 1] = `${prev.trimEnd()} ${line.trim()}`;
        else out.push(line);
        if (fence) fenced = !fenced;
    }
    return out.join("\n");
};

// The text of an issue, comment or PR, unwrapped.
const unwrapped = (route, body) => (/^\/(issues|pulls)\b/.test(route) && typeof body?.body === "string" ? { ...body, body: unwrap(body.body) } : body);

// A route starting `/` is the repo's; anything else is the API root's.
export const github = (method, route, body, auth) =>
    request(method, `https://api.github.com/${route.startsWith("/") ? `repos/${GH_REPO}${route}` : route}`, unwrapped(route, body), auth);

export const graphql = async (query, variables, auth) => {
    const res = await request("POST", "https://api.github.com/graphql", { query, variables }, auth);
    if (res.errors) throw new Error(`GraphQL: ${res.errors.map((e) => e.message).join("; ")}`);
    return res.data;
};

export const comment = (issue, body) => github("POST", `/issues/${issue}/comments`, { body });

export const addLabel = (issue, label) => github("POST", `/issues/${issue}/labels`, { labels: [label] });

export const removeLabel = (issue, label) =>
    github("DELETE", `/issues/${issue}/labels/${encodeURIComponent(label)}`).catch(() => null);

// A piece that needs the owner is assigned to them, so the notice reaches their phone.
export const askOwner = (issue) => github("POST", `/issues/${issue}/assignees`, { assignees: [OWNER] }).catch((e) => log(`couldn't assign #${issue}: ${e.message}`));

export const stopWaiting = async (issue) => {
    await removeLabel(issue, "waiting");
    await github("DELETE", `/issues/${issue}/assignees`, { assignees: [OWNER] }).catch(() => null);
};

export const allPages = async (route) => {
    const items = [];
    for (let page = 1; ; page++) {
        const batch = await github("GET", `${route}${route.includes("?") ? "&" : "?"}per_page=100&page=${page}`);
        items.push(...batch);
        if (batch.length < 100) return items;
    }
};

const toStep = (issue) => ({
    number: issue.number,
    id: issue.id,
    nodeId: issue.node_id,
    title: issue.title,
    state: issue.state,
    stateReason: issue.state_reason,
    closedAt: issue.closed_at,
    body: issue.body ?? "",
    meta: readMeta(issue.body) ?? { id: "?" },
});

// The piece's merged PR, or null.
export const mergedPr = async (number) => {
    const prs = await github("GET", `/pulls?state=closed&head=${OWNER}:${encodeURIComponent(`relay/${number}`)}`);
    return prs.find((p) => p.merged_at) ?? null;
};

// A piece done by hand has no branch, so closing it counts as merged.
export const isMerged = async (number) => {
    const prs = await github("GET", `/pulls?state=all&head=${OWNER}:${encodeURIComponent(`relay/${number}`)}`);
    if (prs.length) return prs.some((p) => p.merged_at);
    return (await github("GET", `/issues/${number}`)).state === "closed";
};

const toPiece = async (issue) => ({
    number: issue.number,
    nodeId: issue.node_id,
    title: issue.title,
    body: issue.body ?? "",
    author: issue.user.login,
    labels: issue.labels.map((l) => l.name),
    milestone: issue.milestone,
    after: await Promise.all(afterOf(issue.body).map(async (number) => ({ number, merged: await isMerged(number) }))),
    steps: (await allPages(`/issues/${issue.number}/sub_issues`)).filter((s) => readMeta(s.body)).map(toStep),
});

export const loadPieces = async () => {
    const issues = [...(await allPages("/issues?state=open&labels=kind:piece")), ...(await allPages("/issues?state=open&labels=kind:retro"))];
    const pieces = await Promise.all(issues.filter((i) => !i.pull_request).map(toPiece));
    for (const p of pieces.filter((p) => p.milestone && (isFixes(p) || isRetro(p)))) p.before = waitsFor(pieces, p);
    return pieces;
};

export const loadPiece = async (number) => toPiece(await github("GET", `/issues/${number}`));

export const saveMeta = async (step, meta) => {
    step.body = writeMeta(step.body, meta);
    step.meta = meta;
    await github("PATCH", `/issues/${step.number}`, { body: step.body });
};

export const closeStep = (step, reason = "completed") => github("PATCH", `/issues/${step.number}`, { state: "closed", state_reason: reason });

// Step issues carry no comments: how a step stands is the line at the top of its body.
export const setStepStatus = async (step, line) => {
    step.body = withStatus(step.body, line);
    await github("PATCH", `/issues/${step.number}`, { body: step.body });
};
