// The crew's commands, `run`, `status` and `report`: the run loop, its deadline and budget
// stops, and the runs it dispatches.

import { GH_REPO, log } from "./base.mjs";
import { usageReport, pace, waitingOn, usage } from "./pace.mjs";
import { SESSION_TIMEOUT_MS, capOf, stopOf, holdReason, pieceAction, nextWork } from "./steps.mjs";
import { LOG_TITLE, logTitle, github, comment, allPages, loadPieces } from "./github.mjs";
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

// Runs steps until something stops it, and says why. The usage read after one step paces the
// next, so each step boundary costs one probe. A crew whose code main has moved past hands
// over to a fresh run on main.
const runSteps = async (ran) => {
    const code = crewCode("HEAD");
    let reading = null;
    for (;;) {
        if (Date.now() - STARTED > DEADLINE_MS) return "deadline: no time for another step in this job";
        git("fetch", "-q", "origin", "main");
        if (crewCode("origin/main") !== code) {
            await dispatchRun();
            return "the crew changed on main: a fresh run carries on";
        }
        const pieces = await loadPieces();
        const next = nextWork(pieces);
        if (!next) return "nothing to do: every ready piece is waiting, paused, held or finished";
        ran.milestone = next.piece.milestone ?? ran.milestone;
        if (next.action === "start") {
            await startPiece(next.piece);
            ran.push(`#${next.piece.number}: started`);
            continue;
        }
        if (next.action === "plan") {
            await plan(next.piece);
            ran.push(`#${next.piece.number}: steps made`);
            continue;
        }
        if (next.action === "waited") {
            await endWait(next.piece, next.step);
            ran.push(`#${next.piece.number}: the wait is over`);
            continue;
        }
        const cap = capOf(next.step.meta.id);
        if (Date.now() - STARTED + cap > DEADLINE_MS + SESSION_TIMEOUT_MS) {
            await dispatchRun().catch((e) => log(`couldn't start a run: ${e.message}`));
            return `deadline: #${next.piece.number} ${next.step.meta.id} needs ${cap / 60_000} minutes, so it runs in a job of its own`;
        }
        const before = reading ?? (await usage());
        reading = null;
        ran.usage = before;
        const verdict = pace(before, new Date(), stopOf(next.step.meta.id));
        if (!verdict.ok) {
            await setBoard(next.piece.nodeId, { "Waiting on": waitingOn(verdict) });
            if (verdict.until) {
                try {
                    await dispatchWait(verdict.until);
                } catch (e) {
                    log(`couldn't start a run for the reset: ${e.message}`);
                }
            }
            return `budget stop: ${verdict.reason}`;
        }
        log(verdict.reason);
        const { line, after } = await runStep(next.piece, next.step, before);
        ran.push(line);
        reading = after;
        ran.usage = after ?? ran.usage;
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
        const windows = ran.usage ? `\n\n${usageReport(ran.usage, new Date())}.` : "";
        await comment(await logIssue(ran.milestone), `🏃 Run finished: ${reason}\n\n${steps}${windows}${url}`);
    }
};

export const status = async () => {
    const pieces = await loadPieces();
    for (const p of pieces) console.log(`#${p.number} ${p.title}: ${holdReason(p) ?? JSON.stringify(pieceAction(p)?.action ?? "finished")}`);
    const next = nextWork(pieces);
    console.log(next ? `next: #${next.piece.number} ${next.action}${next.step ? ` ${next.step.meta.id}` : ""}` : "next: nothing");
    console.log(`pacing: ${JSON.stringify(pace(await usage(), new Date(), next?.step ? stopOf(next.step.meta.id) : undefined))}`);
};

// For the workflow to report a failure the crew couldn't, e.g. the job timing out.
export const report = async () => comment(await logIssue(), `⚠️ ${process.argv.slice(3).join(" ")}`);
