// The crew's commands, `run`, `status` and `report`: the run loop, its deadline and budget
// stops, and the runs it dispatches.

import { GH_REPO, log } from "./base.mjs";
import { pace, SESSION_STOP } from "./pace.mjs";
import { SESSION_TIMEOUT_MS, capOf, stopOf, holdReason, pieceAction, readyWork } from "./steps.mjs";
import { VENDORS } from "./vendors/index.mjs";
import { readings, walk, windowsLine, verdictsLine, stopUntil, HOUR_MS } from "./balance.mjs";
import { LOG_TITLE, logTitle, github, comment, allPages, loadPieces, saveMeta } from "./github.mjs";
import { setBoard } from "./board.mjs";
import { git } from "./git.mjs";
import { setUpIdentity } from "./session.mjs";
import { startPiece, plan, endWait, runStep } from "./transitions.mjs";

// A wait job sleeps at most this long; a lift further off is waited for again by the run it starts.
const WAIT_MAX_MS = 300 * 60_000;

const WORKFLOW = "relay.yml";

const STARTED = Date.now();

// The job is killed at 355 minutes. No step starts after the deadline, and none runs past
// its timeout, so the crew always gets to record the last one.
const DEADLINE_MS = Number(process.env.RELAY_DEADLINE_MIN ?? 250) * 60_000;

// Starts a crew run, as if from Actions → relay → Run workflow.
export const dispatchRun = () =>
    github("POST", `/actions/workflows/${WORKFLOW}/dispatches`, { ref: "main", inputs: { command: "run" } }, process.env.DISPATCH_TOKEN);

// The log issue of `milestone`, opened if it isn't yet; without one, the newest log there is.
export const logIssue = async (milestone) => {
    const logs = (await allPages("/issues?state=open&labels=kind:chore")).filter((i) => i.title.startsWith(LOG_TITLE));
    const found = milestone ? logs.find((i) => i.title === logTitle(milestone)) : logs[0];
    if (found) return found.number;
    const issue = await github("POST", "/issues", {
        title: logTitle(milestone),
        body: `Each Relay run${milestone ? ` on ${milestone.title}` : ""} reports here, each line linking its step. Pieces report on their own issues.`,
        labels: ["kind:chore"],
        ...(milestone ? { milestone: milestone.number } : {}),
    });
    return issue.number;
};

// Starts a run that waits for a window to lift, then starts a crew run.
const dispatchWait = (until) =>
    github(
        "POST",
        `/actions/workflows/${WORKFLOW}/dispatches`,
        { ref: "main", inputs: { command: "wait", until: new Date(Math.min(until.getTime(), Date.now() + WAIT_MAX_MS)).toISOString() } },
        process.env.DISPATCH_TOKEN,
    );

// The crew's own code in `git ls-tree -r` lines: the blob of each module it loads and of each
// vendor's file (prices included), not tests, fixtures, specs or runs.
export const crewFiles = (lines) =>
    lines
        .split("\n")
        .map((l) => l.split("\t"))
        .filter(([, p]) => p && (/^relay\/[^/]+\.mjs$/.test(p) || /^relay\/vendors\/[^/]+$/.test(p)) && !/\.test\.mjs$/.test(p))
        .map(([meta]) => meta.split(/\s+/)[2])
        .join(" ");

const crewCode = (ref) => crewFiles(git("ls-tree", "-r", ref, "relay/"));

// Runs one piece's non-session action: a start, a plan, or a retro's wait over.
const bookkeep = async (next, ran) => {
    const n = next.piece.number;
    if (next.action === "start") {
        await startPiece(next.piece);
        ran.push(`#${n}: started`);
    } else if (next.action === "plan") {
        await plan(next.piece);
        ran.push(`#${n}: steps made`);
    } else {
        await endWait(next.piece, next.step);
        ran.push(`#${n}: the wait is over`);
    }
};

// Re-reads each vendor whose reading is an hour old, or whose last read failed an hour ago.
const refresh = async (known, tried) => {
    const stale = Object.keys(VENDORS).filter((n) => Date.now() - tried[n] > HOUR_MS);
    if (!stale.length) return known;
    const fresh = await readings(Object.fromEntries(stale.map((n) => [n, VENDORS[n]])));
    const next = { ...known };
    for (const n of stale) {
        tried[n] = Date.now();
        if (fresh[n]) next[n] = fresh[n];
        else delete next[n];
    }
    return next;
};

// The run stops with no step to run: says each vendor's verdict, and dispatches the wait run for the
// earliest lift among the steps that wait.
const budgetStop = async (waiting, known, now) => {
    for (const w of waiting) await setBoard(w.piece.nodeId, { "Waiting on": w.pick.board });
    const stop = waiting[0] ? stopOf(waiting[0].step.meta.id) : SESSION_STOP;
    const until = stopUntil(waiting);
    if (until) {
        try {
            await dispatchWait(until);
        } catch (e) {
            log(`couldn't start a run for the reset: ${e.message}`);
        }
    }
    return `budget stop: ${verdictsLine(known, now, stop)}`;
};

// Runs steps until something stops it, and says why. The walk goes through every piece's next action,
// oldest first: a step runs on the first vendor the balance gives it, and a step that waits on a window
// doesn't hold a younger piece. A crew whose code main has moved past hands over to a fresh run on main.
const runSteps = async (ran) => {
    const code = crewCode("HEAD");
    let known = await readings();
    const tried = Object.fromEntries(Object.keys(VENDORS).map((n) => [n, Date.now()]));
    for (;;) {
        if (Date.now() - STARTED > DEADLINE_MS) return "deadline: no time for another step in this job";
        git("fetch", "-q", "origin", "main");
        if (crewCode("origin/main") !== code) {
            await dispatchRun();
            return "the crew changed on main: a fresh run carries on";
        }
        const pieces = await loadPieces();
        known = await refresh(known, tried);
        const now = new Date();
        const work = readyWork(pieces, now);
        if (!work.length) return "nothing to do: every ready piece is waiting, paused, held or finished";
        const { go, waiting } = walk(work, known, now);
        for (const w of waiting) {
            if (w.pick.preferSince && w.pick.preferSince !== w.step.meta.preferSince) await saveMeta(w.step, { ...w.step.meta, preferSince: w.pick.preferSince });
        }
        if (!go) return budgetStop(waiting, known, now);
        if (go.action !== "step") {
            ran.milestone = go.piece.milestone ?? ran.milestone;
            await bookkeep(go, ran);
            continue;
        }
        const { piece, step, pick } = go;
        ran.milestone = piece.milestone ?? ran.milestone;
        const cap = capOf(step.meta.id);
        if (Date.now() - STARTED + cap > DEADLINE_MS + SESSION_TIMEOUT_MS) {
            await dispatchRun().catch((e) => log(`couldn't start a run: ${e.message}`));
            return `deadline: #${piece.number} ${step.meta.id} needs ${cap / 60_000} minutes, so it runs in a job of its own`;
        }
        log(`#${piece.number} ${step.meta.id} runs on ${pick.vendor}: ${pick.why}`);
        let done;
        try {
            done = await runStep(piece, step, known[pick.vendor], pick);
        } catch (e) {
            // A vendor that lost its sign-in in the session leaves the run to the others.
            if (!e.refused || VENDORS[pick.vendor].signedIn) throw e;
            log(`${e.message}; ${pick.vendor} sits out the rest of this run`);
            known = { ...known };
            delete known[pick.vendor];
            continue;
        }
        const { line, after } = done;
        ran.push(line);
        if (after) {
            known = { ...known, [pick.vendor]: after };
            tried[pick.vendor] = Date.now();
        } else {
            known = { ...known };
            delete known[pick.vendor];
            tried[pick.vendor] = 0;
        }
        ran.usage = known;
    }
};

export const run = async () => {
    await setUpIdentity();
    const ran = [];
    let reason;
    try {
        reason = await runSteps(ran);
    } catch (e) {
        if (!e.refused) throw e;
        reason = e.message;
    }
    log(reason);
    // A quiet stop with nothing run isn't worth a notification.
    if (ran.length > 0 || !/^(budget stop|nothing to do)/.test(reason)) {
        const steps = ran.length ? ran.map((r) => `- ${r}`).join("\n") : "- (no steps)";
        const url = process.env.GITHUB_RUN_ID ? `\n\n[The run](https://github.com/${GH_REPO}/actions/runs/${process.env.GITHUB_RUN_ID})` : "";
        const windows = ran.usage ? `\n\n${windowsLine(ran.usage, new Date())}.` : "";
        await comment(await logIssue(ran.milestone), `🏃 Run finished: ${reason}\n\n${steps}${windows}${url}`);
    }
};

export const status = async () => {
    const pieces = await loadPieces();
    for (const p of pieces) console.log(`#${p.number} ${p.title}: ${holdReason(p) ?? JSON.stringify(pieceAction(p)?.action ?? "finished")}`);
    const known = await readings();
    const now = new Date();
    const { go, waiting } = walk(readyWork(pieces, now), known, now);
    const stop = go?.step ? stopOf(go.step.meta.id) : SESSION_STOP;
    if (go) console.log(`next: #${go.piece.number} ${go.action}${go.step ? ` ${go.step.meta.id} on ${go.pick.vendor}` : ""}`);
    else console.log(`next: nothing${waiting.length ? `, waiting: ${waiting.map((w) => `#${w.piece.number} ${w.step.meta.id} (${w.pick.why})`).join("; ")}` : ""}`);
    for (const n of Object.keys(VENDORS)) console.log(`pacing ${n}: ${known[n] ? JSON.stringify(pace(known[n], now, stop)) : "not read"}`);
    console.log(`windows: ${windowsLine(known, now)}`);
};

// For the workflow to report a failure the crew couldn't, e.g. the job timing out.
export const report = async () => comment(await logIssue(), `⚠️ ${process.argv.slice(3).join(" ")}`);
