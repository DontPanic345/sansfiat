// Piece transitions: what the crew does to a piece between sessions (its steps made, its PR
// opened, readied and merged, its findings filed, its retro opened), and running one step.

import fs from "node:fs";
import { MARKS } from "./usage-hook.mjs";
import { RESULT, OWNER, GH_REPO, log, readRepo, sleep } from "./base.mjs";
import { baseOf, baseBranch, baseRef, pinSteps, benchDone } from "./bench.mjs";
import { dollars, cents, usagePoints } from "./pace.mjs";
import { writeMeta, specChoice, specReviewChoice, drops, qaChoice, ownerLines, mergeRefusal, wholeChoice, askChoice, specFrom, checksGreen, RETRO_STEPS, stepKind, VERDICTS, branchOf, specDir, pairSteps, pickOutcome, pickVerdict, specSteps, planSteps, milestoneTag, isRetro, checkSteps, checkDone, retroBody, statusLine, withStatus, stepBody, withTable, readResult, freeStop, applyResult, stepsTable } from "./steps.mjs";
import { stepPrompt } from "./prompt.mjs";
import { sortFindings, findingText, ideasTitle, IDEAS_BODY, withIdeas, tickIdeas, openIdeas, allIdeas, settledIdeas, fixesBody, parseProposal, withNumbers } from "./ideas.mjs";
import { logTitle, github, graphql, comment, addLabel, askOwner, allPages, loadPiece, saveMeta, closeStep } from "./github.mjs";
import { setBoard, setStatus } from "./board.mjs";
import { git, checkoutPiece, checkoutStep, tidyUp } from "./git.mjs";
import { writeTokenFile, runSession } from "./session.mjs";
import { vendorOf, ranOn } from "./vendors/index.mjs";
import { routeLine } from "./balance.mjs";

export const findPr = async (piece) => {
    const prs = await github("GET", `/pulls?state=open&head=${OWNER}:${encodeURIComponent(branchOf(piece))}`);
    return prs[0] ?? null;
};

// A step's issue.
const createStep = async (piece, s) => {
    const meta = { id: s.id, model: s.model, effort: s.effort, why: s.why ?? "", attempts: 0, status: "pending" };
    for (const k of ["hold", "points", "part", "of", "branch"]) if (s[k] != null) meta[k] = s[k];
    const pr = (await findPr(piece))?.number;
    const issue = await github("POST", "/issues", {
        title: `#${piece.number} ${s.id}: ${s.title}`,
        body: writeMeta(stepBody(piece, s, { pr, route: routeLine(piece, meta) }), meta),
        labels: ["kind:step"],
    });
    await github("POST", `/issues/${piece.number}/sub_issues`, { sub_issue_id: issue.id });
    await setBoard(issue.node_id, { Status: "Ready", Step: stepKind(s.id), Model: s.model, Effort: s.effort, Attempts: 0, Points: s.points });
    log(`#${piece.number}: made step ${s.id} (#${issue.number})`);
};

// A new piece gets its spec step, on the model and effort the piece's body chose, or its whole
// step when the body has a `Whole:` line. A retro tags main `m<n>` and gets all its steps at once.
export const startPiece = async (piece) => {
    if (isRetro(piece)) {
        const tag = milestoneTag(piece.milestone);
        try {
            const main = await github("GET", "/git/ref/heads/main");
            await github("POST", "/git/refs", { ref: `refs/tags/${tag}`, sha: main.object.sha });
            log(`${piece.milestone.title} is built: tagged main ${tag}`);
        } catch (e) {
            log(`couldn't tag ${tag}: ${e.message}`);
        }
        await comment(
            piece.number,
            `🔁 The retro starts with the play check and three angles. Play main and comment your notes here within 72 hours, or \`/relay retro go\` to go on without them.`,
        );
        for (const s of RETRO_STEPS) await createStep(piece, s);
        await setStatus(piece, "Building");
        return;
    }
    const whole = wholeChoice(piece.body);
    if (whole) {
        await createStep(piece, { id: "whole", title: "The whole piece", ...whole });
        await setStatus(piece, "Building");
        return;
    }
    const ask = askChoice(piece.body);
    if (ask) {
        await createStep(piece, { id: "ask", title: "What the piece asks", ...ask });
        await setStatus(piece, "Building");
        return;
    }
    // A benchmark arm that builds another arm's spec plans its builds from that spec at once.
    if (specFrom(piece.body)) return plan(piece);
    const { model, effort, hold, why } = specChoice(piece.body);
    for (const s of specSteps(piece, { id: "spec", title: "Spec and briefs", model, effort, hold, why })) await createStep(piece, s);
    await setStatus(piece, "Spec");
};

const readSteps = (piece, builds) => checkSteps(readRepo(`${specDir(piece)}/steps.json`) ?? "", builds);

// After the spec, spec-review on the model the piece's body chose. After spec-review, or a
// whole step that handed on, every later step from steps.json as that step left it. It was
// checked before the step closed, so an error here means the branch changed since; the step
// runs again to fix it.
export const plan = async (piece) => {
    checkoutPiece(piece);
    const whole = piece.steps.find((s) => s.meta.id === "whole");
    // A benchmark that drops its spec-review plans from the spec, and runs the spec again if
    // steps.json can't be read.
    const review = whole ?? piece.steps.find((s) => s.meta.id === (drops(piece.body, "Spec-review") ? "spec" : "spec-review"));
    const from = specFrom(piece.body);
    if (!review && !from) {
        const choice = specReviewChoice(piece.body) ?? { model: "astra", effort: "medium", why: "The piece names no spec-review, so the default." };
        await createStep(piece, { id: "spec-review", title: "Review the spec", ...choice });
        await setStatus(piece, "Spec");
        return;
    }
    const { steps, error } = readSteps(piece, whole ? 0 : 1);
    if (error && !review) {
        await comment(piece.number, `⛔ This arm builds #${from}'s spec, but \`${specDir(piece)}/steps.json\` can't be read on its branch: ${error}. Finish #${from}'s spec, then \`/relay retry\`.`);
        await addLabel(piece.number, "waiting");
        await askOwner(piece.number);
        return;
    }
    if (error) {
        await github("PATCH", `/issues/${review.number}`, { state: "open" });
        await saveMeta(review, { ...review.meta, status: "pending", note: `steps.json can't be read: ${error}` });
        log(`#${piece.number}: ${error}; ${review.meta.id} runs again`);
        return;
    }
    const next = planSteps(pinSteps(steps, piece.body), qaChoice(piece.body));
    for (const s of next) await createStep(piece, s);
    // A benchmark arm that stops after its spec (`Build: none`) has nothing left to make.
    if (!next.length && baseOf(piece)) return benchEnd(await loadPiece(piece.number), await findPr(piece));
    await setStatus(piece, "Building");
};

// The other run of a twinned spec, when `step` is one of its two.
export const partnerOf = (piece, step) => {
    const pair = step.meta.branch && pairSteps(piece.steps);
    if (!pair) return null;
    return [pair.ladder, pair.twin].find((s) => s && s.number !== step.number) ?? null;
};

// A blocker on either run of a twinned spec blocks both, so the owner's reply reaches both.
const blockStep = async (piece, step, why) => {
    const partner = partnerOf(piece, step);
    if (partner && partner.meta.status !== "blocked") {
        if (partner.state === "closed") await github("PATCH", `/issues/${partner.number}`, { state: "open" });
        partner.state = "open";
        partner.body = withStatus(partner.body, `blocked with ${step.meta.id}: ${why}`);
        await saveMeta(partner, { ...partner.meta, status: "blocked" });
        await setBoard(partner.nodeId, { Status: "Waiting" });
    }
    await addLabel(piece.number, "waiting");
    await askOwner(piece.number);
    await comment(
        piece.number,
        `⛔ **${step.meta.id}** is blocked: ${why}\n\nReply here to unblock it (your reply goes to the next session), or \`/relay retry\`, or \`/relay skip ${step.meta.id}\`.`,
    );
    await setStatus(piece, "Waiting", "your answer");
};

// Whether `sha` is on the piece's branch and came after the QA step's last commit.
const landedAfterQa = (piece, sha) => {
    const qa = piece.steps.find((s) => ["qa", "play"].includes(s.meta.id) && s.meta.head);
    const tip = `origin/${branchOf(piece)}`;
    try {
        git("fetch", "-q", "origin", branchOf(piece));
        const at = git("rev-parse", "--verify", `${sha}^{commit}`);
        git("merge-base", "--is-ancestor", at, tip);
        if (!qa) return true;
        git("merge-base", "--is-ancestor", qa.meta.head, at);
        return at !== git("rev-parse", qa.meta.head);
    } catch {
        return false;
    }
};

// Merges the PR when the review says merge, every owner line is met, and CI on its head commit is
// green, waiting up to ten minutes for CI to finish and the merge to go through. Returns why it
// didn't, or null.
const autoMerge = async (piece, pr, result) => {
    if (!pr) return "there's no PR";
    if (result.merge !== true) return "its verdict isn't merge";
    if (baseOf(piece)) return `it's a benchmark run on ${baseOf(piece).slice(0, 10)}, which the crew never merges`;
    const qa = piece.steps.find((s) => ["qa", "play"].includes(s.meta.id) && Array.isArray(s.meta.checks));
    const refused = mergeRefusal(ownerLines(piece.body), result, qa?.meta.checks ?? null, (sha) => landedAfterQa(piece, sha));
    if (refused) {
        log(`#${piece.number}: no merge, ${refused}`);
        return `the crew won't merge it: ${refused}`;
    }
    let why = "CI didn't finish in ten minutes";
    for (let i = 0; i < 20; i++, await sleep(30_000)) {
        const head = (await github("GET", `/pulls/${pr.number}`)).head.sha;
        const { check_runs } = await github("GET", `/commits/${head}/check-runs?per_page=100`);
        if (check_runs.some((c) => c.status === "completed" && !["success", "neutral", "skipped"].includes(c.conclusion))) return "CI failed";
        if (!checksGreen(check_runs)) continue;
        try {
            await mergePr(pr, head, `${piece.title} (#${pr.number})`);
            why = null;
            break;
        } catch (e) {
            why = `merging failed: ${e.message}`;
        }
    }
    if (why) return why;
    log(`#${piece.number}: merged PR #${pr.number}`);
    await comment(piece.number, `🔀 The review's verdict is merge and CI is green, so ${pr.html_url} is merged.`);
    return null;
};

// Merges a PR by squash, or by a merge commit when the repository refuses squash (405).
export const mergePr = async (pr, sha, title, put = (body) => github("PUT", `/pulls/${pr.number}/merge`, body)) => {
    try {
        return await put({ sha, merge_method: "squash", commit_title: title });
    } catch (e) {
        if (!/\b405\b/.test(e.message) || !/squash/i.test(e.message)) throw e;
        log(`squash refused on PR #${pr.number}, merging with a merge commit`);
        return put({ sha, merge_method: "merge", commit_title: title });
    }
};

// A piece's PR is a draft until its verdict, so nothing asks for the owner's eyes before then.
const openPr = async (piece) => {
    const pr = { title: piece.title, head: branchOf(piece), base: baseOf(piece) ? baseBranch(piece) : "main", body: `Closes #${piece.number}.` };
    try {
        return await github("POST", "/pulls", { ...pr, draft: true });
    } catch (e) {
        log(`couldn't open the PR as a draft: ${e.message}`);
        return github("POST", "/pulls", pr);
    }
};

const markReady = async (pr) => {
    if (!pr?.draft) return;
    try {
        await graphql(`mutation($id: ID!) { markPullRequestReadyForReview(input: { pullRequestId: $id }) { pullRequest { id } } }`, { id: pr.node_id });
    } catch (e) {
        log(`couldn't mark PR #${pr.number} ready: ${e.message}`);
    }
};

// What follows a finished step: the draft PR once the branch has commits, the next steps after
// the spec, spec-review or a whole step that hands on, and the owner's turn after the verdict.
// A step's summary and decisions stay in its issue's block for the sessions after it: the PR's
// description is what the owner reads.
const afterStep = async (piece, step, result) => {
    const kind = stepKind(step.meta.id);
    let pr = await findPr(piece);
    if (!pr && git("rev-list", `${baseRef(piece)}..origin/${branchOf(piece)}`)) {
        pr = await openPr(piece);
        log(`#${piece.number}: PR #${pr.number}`);
        await comment(piece.number, `📎 The PR is #${pr.number}, a draft until its verdict.`);
    }
    // A twinned spec's runs file their findings after the pick, for the versions that landed.
    if (step.meta.branch) return;
    await fileFindings(piece, step, result);
    if (kind === "pick") await afterPick(piece, step, result.chose);
    if (["spec", "pick", "spec-review"].includes(kind) || step.meta.handed) await plan(await loadPiece(piece.number));
    else if (step.meta.id === "proposal") {
        await markReady(pr);
        await comment(piece.number, `📝 The proposal is on ${pr?.html_url ?? "the branch"}. Correct it there and merge it: the crew then opens its pieces, each waiting for your \`/relay run\`.`);
        await askOwner(piece.number);
        await setStatus(piece, "Review", "your merge");
    } else if (!VERDICTS.includes(kind)) {
        const fresh = await loadPiece(piece.number);
        if (benchDone(fresh, fresh.steps, step)) await benchEnd(fresh, pr);
        else await setStatus(piece, "Building");
    } else {
        if (pr) {
            const fresh = await loadPiece(piece.number);
            const { body } = await github("GET", `/pulls/${pr.number}`);
            await github("PATCH", `/pulls/${pr.number}`, { body: withTable(body, stepsTable(fresh.steps), piece.number) });
            if (!baseOf(piece)) await markReady(pr);
        }
        const why = await autoMerge(piece, pr, result);
        if (why && baseOf(piece)) await benchEnd(piece, null);
        else if (why) {
            await comment(
                piece.number,
                `🔍 The ${kind === "whole" ? "piece" : "review"} is done on ${pr?.html_url ?? "the PR"}, but ${why}. Its description ends with the verdict. Merge it, which closes this piece, or close this piece to drop it.`,
            );
            await askOwner(piece.number);
            await setStatus(piece, "Review", "your merge");
        }
    }
};

// A benchmark's end, after its review or, when it drops the review, its last step: the steps
// table on the PR, which stays a draft, and the grader's turn to grade it and close it. A
// benchmark never merges, so its PR is never marked ready and the owner isn't assigned.
const benchEnd = async (piece, pr) => {
    if (pr) {
        const { body } = await github("GET", `/pulls/${pr.number}`);
        await github("PATCH", `/pulls/${pr.number}`, { body: withTable(body, stepsTable(piece.steps), piece.number) });
    }
    const where = pr?.html_url ?? (await findPr(piece))?.html_url ?? "its branch";
    await comment(piece.number, `🔍 The benchmark's steps are done on ${where}. The crew never merges a benchmark: grade its head, record the SHA the grader read, then close this piece.`);
    await addLabel(piece.number, "waiting");
    await setStatus(piece, "Review", "its grade");
};

// After the pick: each run of the twinned spec records how much of it landed, and files its
// findings if any of it landed.
const afterPick = async (piece, pick, chose) => {
    const pair = pairSteps((await loadPiece(piece.number)).steps);
    const outcome = pickOutcome(pair, chose);
    for (const which of ["ladder", "twin"]) {
        const s = pair[which];
        if (outcome) await saveMeta(s, { ...s.meta, picked: outcome[which] });
        if (outcome?.[which] !== "none") await fileFindings(piece, s, { ideas: s.meta.ideas, took: s.meta.took });
    }
};

// The milestone's fixes piece, opened if it isn't yet.
const fixesPiece = async (milestone) => {
    const open = await allPages(`/issues?state=open&labels=relay:fixes&milestone=${milestone.number}`);
    if (open.length) return open[0];
    const issue = await github("POST", "/issues", {
        title: `Fixes for ${milestone.title}`,
        body: fixesBody(milestone.title),
        labels: ["kind:piece", "relay:ready", "relay:fixes"],
        milestone: milestone.number,
    });
    log(`opened the fixes piece for ${milestone.title}: #${issue.number}`);
    return issue;
};

// The issue that holds a milestone's ideas, opened if it isn't yet.
const ideasIssue = async (milestone, { open = true } = {}) => {
    const title = ideasTitle(milestone);
    const found = (await allPages("/issues?state=open&labels=kind:idea")).find((i) => i.title === title);
    if (found || !open) return found ?? null;
    return github("POST", "/issues", { title, body: IDEAS_BODY, labels: ["kind:idea"], ...(milestone ? { milestone: milestone.number } : {}) });
};

// A step's `fix` findings go on its milestone's fixes piece while that hasn't started; the rest
// are lines on the milestone's ideas issue, and the ideas the step took are ticked there. A
// retro's ideas stay in its angle files, which its proposal reads, and a benchmark's in its step blocks.
const fileFindings = async (piece, step, result) => {
    if (baseOf(piece)) return;
    const { fix, ask } = sortFindings(result, { retro: isRetro(piece), milestone: piece.milestone });
    const took = (Array.isArray(result?.took) ? result.took : []).map(String);
    if (isRetro(piece) || (!fix.length && !ask.length && !took.length)) return;
    const from = `#${piece.number} ${step.meta.id}`;
    if (fix.length) {
        const fixes = await fixesPiece(piece.milestone);
        const started = (await allPages(`/issues/${fixes.number}/sub_issues`)).length > 0;
        if (started) ask.push(...fix);
        else {
            const body = fixes.body ?? "";
            const lines = fix.filter((i) => !body.includes(`**${i.title}**`)).map((i) => `- ${findingText(i, from)}`);
            if (lines.length) await github("PATCH", `/issues/${fixes.number}`, { body: `${body.trimEnd()}\n${lines.join("\n")}\n` });
        }
    }
    const ideas = await ideasIssue(piece.milestone, { open: ask.length > 0 });
    if (ideas) {
        const body = withIdeas(tickIdeas(ideas.body, took, from), ask, from);
        if (body !== ideas.body) await github("PATCH", `/issues/${ideas.number}`, { body });
    }
    log(`#${piece.number} ${step.meta.id}: ${fix.length} fix findings, ${ask.length} ideas, ${took.length} taken`);
};

// A milestone's retro opens with its pieces and waits for them all (`waitsFor`).
const openRetro = async (milestone) => {
    if ((await allPages(`/issues?state=open&labels=kind:retro&milestone=${milestone.number}`)).length) return null;
    const issue = await github("POST", "/issues", { title: `${milestone.title} retro`, body: retroBody(milestone), labels: ["kind:retro", "relay:ready"], milestone: milestone.number });
    log(`opened the ${milestone.title} retro: #${issue.number}`);
    return issue;
};

// A file on main, read through the API, or null.
const mainFile = async (f) => {
    try {
        const { content } = await github("GET", `/contents/${f}?ref=main`);
        return Buffer.from(content, "base64").toString("utf8");
    } catch {
        return null;
    }
};

// A merged retro opens the next milestone's pieces from its proposal, each waiting for the owner's
// `/relay run`, and the next retro behind them.
export const openProposal = async (retro) => {
    const m = milestoneTag(retro.milestone);
    if (!m) return;
    const next = `M${Number(m.slice(1)) + 1}`;
    const pieces = parseProposal(await mainFile(`docs/proposals/${next.toLowerCase()}.md`));
    if (!pieces.length) return comment(retro.number, `No pieces in \`docs/proposals/${next.toLowerCase()}.md\` on main, so none were opened.`);
    const milestones = await allPages("/milestones?state=all");
    const milestone = milestones.find((x) => milestoneTag(x) === next.toLowerCase()) ?? (await github("POST", "/milestones", { title: next }));
    const numbers = {};
    const opened = {};
    for (const p of pieces) {
        opened[p.key] = withNumbers(p.body, numbers);
        const issue = await github("POST", "/issues", { title: p.title, body: opened[p.key], labels: ["kind:piece"], milestone: milestone.number });
        numbers[p.key] = issue.number;
    }
    // An After line may name a piece opened later in the proposal.
    for (const p of pieces) {
        const body = withNumbers(p.body, numbers);
        if (body !== opened[p.key]) await github("PATCH", `/issues/${numbers[p.key]}`, { body });
    }
    const nextRetro = await openRetro(milestone);
    await comment(retro.number, `🚀 Opened ${next}'s pieces: ${pieces.map((p) => `${p.key} #${numbers[p.key]}`).join(", ")}${nextRetro ? `, and its retro #${nextRetro.number} after them` : ""}. None runs until you \`/relay run\` it.`);
    await settleIdeas(retro, `docs/proposals/${next.toLowerCase()}.md`);
};

// A merged proposal ends the ideas it took or dropped: each proposed issue its `## Ideas`
// section names is closed with its line, and so are the milestone's ideas issue and its log.
const settleIdeas = async (retro, file) => {
    const blob = `https://github.com/${GH_REPO}/blob/main/${file}`;
    for (const { number, line } of settledIdeas(await mainFile(file))) {
        try {
            const issue = await github("GET", `/issues/${number}`);
            if (issue.state !== "open" || !issue.labels.some((l) => l.name === "relay:proposed")) continue;
            await comment(number, `[The proposal](${blob}) settles this: ${line}`);
            await github("PATCH", `/issues/${number}`, { state: "closed", state_reason: /\bdropped\b/i.test(line) ? "not_planned" : "completed" });
        } catch (e) {
            log(`couldn't settle #${number}: ${e.message}`);
        }
    }
    const done = [await ideasIssue(retro.milestone, { open: false }), (await allPages("/issues?state=open&labels=kind:chore")).find((i) => i.title === logTitle(retro.milestone))];
    for (const issue of done.filter(Boolean)) {
        await comment(issue.number, `[The proposal](${blob}) is merged, so this closes with ${retro.milestone.title}.`);
        await github("PATCH", `/issues/${issue.number}`, { state: "closed" });
    }
};

// Ends a retro's wait, with or without the owner's notes.
export const endWait = async (piece, step) => {
    const line = step.meta.notes ? "done: the owner's notes came" : step.meta.go ? "done: the owner said go" : "done: no notes in 72 hours";
    step.body = withStatus(step.body, line);
    await saveMeta(step, { ...step.meta, status: "done" });
    await closeStep(step);
    await setBoard(step.nodeId, { Status: "Done" });
};

// Runs one step on the vendor `pick` names (balance.mjs's vendorFor) and records how it went.
// Returns a line for the run report and the vendor's usage after it, or throws `refused` when the
// session couldn't start as asked.
// `before` is the vendor's usage the crew paced on, so the step's points are the rise from it.
export const runStep = async (piece, step, before, pick) => {
    const branch = checkoutStep(piece, step);
    const tracked = git("ls-files", "relay/runs");
    if (tracked) {
        throw Object.assign(new Error(`#${piece.number}'s branch tracks ${tracked.split("\n").join(", ")}; \`git rm --cached\` it before a session runs`), { refused: true });
    }
    const kind = stepKind(step.meta.id);
    // The vendor was chosen as this attempt starts, when its windows were known; the block keeps it,
    // the model it mapped the rung to, and for a crossing step what it judges and whether it fell back.
    const vendor = vendorOf(pick.vendor);
    const ran = ranOn(vendor, step.meta);
    const { preferSince, ...rest } = step.meta;
    step.meta = { ...rest, vendor: vendor.name, ran: { model: ran.model, effort: ran.effort } };
    if (pick.judged) step.meta.judged = pick.judged;
    if (pick.sameVendor) step.meta.sameVendor = true;
    else delete step.meta.sameVendor;
    await setBoard(step.nodeId, { Vendor: vendor.name, Model: ran.board });
    await setStatus(piece, { review: "Review", build: "Building", qa: "Building", retro: "Building", whole: "Building", ask: "Building" }[kind] ?? "Spec");
    let prompt;
    try {
        const body = ["spec", "whole", "qa"].includes(kind) && !baseOf(piece) ? (await ideasIssue(piece.milestone, { open: false }))?.body : null;
        const ideas = kind === "qa" ? allIdeas(body) : openIdeas(body);
        prompt = stepPrompt(piece, step, { usage: before, ideas, vendor });
    } catch (e) {
        // The spec can't brief the session; only a spec edit fixes that.
        step.body = withStatus(step.body, `blocked: ${e.message} (see #${piece.number})`);
        await saveMeta(step, { ...step.meta, status: "blocked" });
        await blockStep(piece, step, e.message);
        return { line: `#${piece.number} ${step.meta.id} (#${step.number}): blocked (${e.message})`, after: before };
    }
    await writeTokenFile();
    log(`start #${piece.number} ${step.meta.id} on ${vendor.name} ${ran.model}/${ran.effort} with ${vendor.version()}`);
    const { code, record, timedOut, stopped, stats } = await runSession(piece, step, prompt, vendor, ran);
    const { model, refused, limited, said } = record;
    if (refused) {
        tidyUp(branch);
        throw Object.assign(new Error(`stopped #${piece.number} ${step.meta.id} before it began: ${refused}`), { refused: true });
    }
    const exitOk = code === 0 && !timedOut && model !== null;
    let result = readResult(fs.existsSync(RESULT) ? fs.readFileSync(RESULT, "utf8") : null);
    log(`end #${piece.number} ${step.meta.id} on ${vendor.name} (${vendor.version()}): exit ${code}, model ${model}, ${dollars(stats.cost)}, ${stats.minutes.toFixed(1)} minutes, ${stats.context}% context, ${stats.compactions} compactions, result ${JSON.stringify(result)}`);
    const kept = tidyUp(branch, result?.status === "done" ? null : `#${piece.number} ${step.meta.id}: what the session left uncommitted`);
    const head = git("log", "-1", "--format=%h %s");
    // Spec-review isn't done until the crew can make the steps.
    if (step.meta.id === "spec-review" && result?.status === "done") {
        const { error } = readSteps(piece);
        if (error) result = { status: "pending", note: `You reported done, but steps.json can't be read: ${error}` };
    }
    const checked = checkDone(kind, result, kind === "whole" ? readSteps(piece, 0).error : null, ownerLines(piece.body));
    result = checked.result;
    const { handed } = checked;
    let after = null;
    try {
        after = await vendor.usage();
    } catch (e) {
        log(`couldn't read ${vendor.name}'s usage after the step: ${e.message}`);
    }

    const applied = applyResult(step.meta, result, exitOk, said);
    let { outcome, why } = applied;
    const { meta } = applied;
    const free = freeStop({ limited, exitOk, result, after, stopped });
    if (free && outcome !== "done") {
        outcome = "pending";
        meta.status = "pending";
        meta.attempts = step.meta.attempts ?? 0;
        meta.note =
            free === "limit"
                ? `The usage limit ended the last session, not anything it did. The branch's last commit is \`${head}\`.`
                : `${result?.note ?? ""} The last session stopped as the 5-hour window passed ${MARKS[1]}%. The branch's last commit is \`${head}\`.`.trim();
    }
    if (kept && outcome !== "done") meta.note = `${meta.note ?? ""} The crew committed what the session left uncommitted, as the branch's last commit: it may not build.`.trim();
    if (handed) meta.handed = true;
    const points = usagePoints(before, after);
    const add = (was, n) => (n == null ? was ?? null : (was ?? 0) + n);
    meta.cost = cents((step.meta.cost ?? 0) + stats.cost);
    meta.minutes = Math.round(((step.meta.minutes ?? 0) + stats.minutes) * 10) / 10;
    meta.fiveHour = add(step.meta.fiveHour, points.fiveHour);
    meta.weekly = add(step.meta.weekly, points.weekly);
    const rounded = (u) => u && { session: Math.round(u.session), weekly: Math.round(u.weekly) };
    meta.sessions = (step.meta.sessions ?? 0) + 1;
    meta.usage = [...(step.meta.usage ?? []), { before: rounded(before), after: rounded(after) }];
    meta.context = stats.context;
    meta.compactions = (step.meta.compactions ?? 0) + stats.compactions;
    meta.cli = vendor.version();
    if (outcome === "done" && meta.branch) {
        // Filed after the pick, for the versions that landed.
        meta.ideas = [...(Array.isArray(result.ideas) ? result.ideas : []), ...(Array.isArray(result.findings) ? result.findings : [])].filter((i) => i?.title);
        meta.took = Array.isArray(result.took) ? result.took : [];
    }
    if (outcome === "done" && kind === "pick") Object.assign(meta, pickVerdict(pairSteps(piece.steps), result));
    // QA's verdicts go to the review and the merge check, with the commit they were given on.
    if (outcome === "done" && kind === "qa") Object.assign(meta, { checks: result.checks, head: git("rev-parse", "HEAD") });
    step.body = withStatus(step.body, statusLine(meta, outcome, outcome === "blocked" ? `${why} (see #${piece.number})` : meta.note));
    await saveMeta(step, meta);
    await setBoard(step.nodeId, {
        Status: outcome === "done" ? "Done" : outcome === "blocked" ? "Waiting" : "Building",
        Attempts: meta.sessions,
        "List $": meta.cost,
        Minutes: Math.round(meta.minutes),
        "5-hour points": meta.fiveHour,
        "Weekly points": meta.weekly,
        Context: meta.context,
        Compactions: meta.compactions,
    });
    if (outcome === "done") {
        await closeStep(step);
        await afterStep(piece, step, result);
    } else if (outcome === "blocked") {
        await blockStep(piece, step, why);
    }
    return { line: `#${piece.number} ${step.meta.id} (#${step.number}): ${outcome}${handed ? ", handed on" : ""}`, after };
};
