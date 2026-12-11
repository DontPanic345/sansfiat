import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { crossed, due, fromFile, say } from "./usage-hook.mjs";
import {
    redact,
    BOT,
} from "./base.mjs";
import {
    dollars,
    pace,
    usagePoints,
    waitingOn,
    WHOLE_STOP,
    usageReport,
} from "./pace.mjs";
import {
    afterOf,
    applyResult,
    atLevel,
    checkSteps,
    checksGreen,
    designPaths,
    holdReason,
    nextWork,
    pieceAction,
    pieceField,
    readMeta,
    readResult,
    specChoice,
    specReviewChoice,
    statusLine,
    stepBody,
    repointLinks,
    stepsTable,
    qaChoice,
    QA_DEFAULT,
    ownerLines,
    checksError,
    mergeRefusal,
    stepRank,
    stepKind,
    waitOver,
    RETRO_STEPS,
    RETRO_WAIT_MS,
    withTable,
    waitsFor,
    retroBody,
    milestoneTag,
    withStatus,
    writeMeta,
    planSteps,
    wholeChoice,
    checkDone,
    freeStop,
    capOf,
    stopOf,
    specSteps,
    pickVerdict,
    pairBranches,
    pairSteps,
    pickOutcome,
    sideOf,
} from "./steps.mjs";
import {
    sessionPrompt,
    promptPath,
    qaPlan,
} from "./prompt.mjs";
import {
    sortFindings,
    findingText,
    parseProposal,
    withNumbers,
    withIdeas,
    tickIdeas,
    openIdeas,
    allIdeas,
    settledIdeas,
} from "./ideas.mjs";
import {
    logTitle,
    unwrap,
} from "./github.mjs";
import {
    initProblem,
    sessionStats,
    hitLimit,
    barredTools,
} from "./vendors/claude.mjs";
import {
    mergePr,
} from "./transitions.mjs";
import {
    applyModel,
    parseCommand,
} from "./events.mjs";

const resets = new Date("2026-10-17T09:00:00Z");
const day = (n) => new Date(resets.getTime() - 7 * 86400_000 + (n - 1) * 86400_000 + 3600_000);

test("pace starts a step only while the 5-hour window is under 75%", () => {
    assert.equal(pace({ session: 74.6, weekly: 0, weeklyResetsAt: resets }, day(1)).ok, true);
    assert.equal(pace({ session: 75, weekly: 0, weeklyResetsAt: resets }, day(1)).ok, false);
    assert.equal(pace({ session: 33.333, weekly: 4.0001, weeklyResetsAt: resets }, day(1)).reason, "5-hour 33%, weekly 4% < 13.6% (day 1)");
});

test("pace spreads the weekly budget across the cycle", () => {
    assert.equal(pace({ session: 0, weekly: 12, weeklyResetsAt: resets }, day(1)).ok, true);
    assert.equal(pace({ session: 0, weekly: 14, weeklyResetsAt: resets }, day(1)).ok, false);
    assert.equal(pace({ session: 0, weekly: 94, weeklyResetsAt: resets }, day(7)).ok, true);
    assert.equal(pace({ session: 0, weekly: 95, weeklyResetsAt: resets }, day(7)).ok, false);
});

test("a stop says when it lifts", () => {
    const at = new Date("2026-10-11T02:20:00Z");
    const five = pace({ session: 80, weekly: 0, weeklyResetsAt: resets, sessionResetsAt: at }, day(1));
    assert.equal(waitingOn(five), "5-hour usage, until 15:20");
    assert.match(five.reason, /resets 2026-10-11T02:20:00\.000Z/);
    // 14% on day 1 lifts on day 2, when the ramp reaches 27.1%.
    const weekly = pace({ session: 0, weekly: 14, weeklyResetsAt: resets }, day(1));
    assert.equal(weekly.until.getTime(), resets.getTime() - 6 * 86400_000);
    assert.equal(waitingOn(weekly), "weekly usage, until Sun 22:00");
    assert.equal(pace({ session: 0, weekly: 96, weeklyResetsAt: resets }, day(7)).until, resets);
    assert.equal(waitingOn(pace({ session: 0, weekly: 0, weeklyResetsAt: resets }, day(1))), "");
});

test("a step's meta block round-trips and replaces itself", () => {
    const body = writeMeta("Step `build-1` of #3.", { id: "build-1", model: "sonnet" });
    assert.deepEqual(readMeta(body), { id: "build-1", model: "sonnet" });
    const again = writeMeta(body, { id: "build-1", model: "opus" });
    assert.equal(readMeta(again).model, "opus");
    assert.equal(again.match(/<!-- relay/g).length, 1);
    assert.equal(readMeta("no block"), null);
    const tricky = writeMeta("", { summary: "a --> b } -->" });
    assert.equal(readMeta(tricky).summary, "a --> b } -->");
});

test("a piece's body says the spec's model and its design files", () => {
    const body = "**Goal:** rivers.\n\n- **Spec**: Opus high, because rivers touch every mechanic.\n\nBuilds docs/design/map.md and docs/design/map.md.";
    assert.equal(pieceField(body, "Goal"), "rivers.");
    assert.deepEqual(specChoice(body), { model: "opus", effort: "high", why: "Opus high, because rivers touch every mechanic." });
    assert.equal(specChoice("**Spec:** opus"), null);
    assert.deepEqual(designPaths(body), ["docs/design/map.md"]);
});

test("a hard-wrapped field reads to the next field, and spec-review has its own", () => {
    const body = "**Spec:** sonnet high, 9 points (Open 2,\nNew 1): the store meets the clans.\n\n**Spec-review:** haiku high: it reads cold.\n**Design:** docs/design/founding.md\n- **Decided:** x";
    assert.equal(pieceField(body, "Spec"), "sonnet high, 9 points (Open 2, New 1): the store meets the clans.");
    assert.deepEqual(specReviewChoice(body), { model: "haiku", effort: "high", why: "haiku high: it reads cold." });
    assert.equal(pieceField("**Spec-review:** sonnet low\n**Design:** a", "Spec-review"), "sonnet low");
    assert.equal(specReviewChoice("**Spec:** opus low"), null);
});

test("a Spec or Spec-review line may name one of Codex's models", () => {
    assert.deepEqual(specReviewChoice("**Spec-review:** Sol Medium"), { model: "sol", effort: "medium", why: "Sol Medium" });
    assert.equal(specChoice("**Spec:** luna high").model, "luna");
    assert.equal(specChoice("**Spec:** gpt high"), null);
});

test("a hold word follows the effort, and a why that says only or any is no hold", () => {
    assert.equal(specReviewChoice("**Spec-review:** sol medium only: to see Codex read it").hold, "only");
    assert.equal(specChoice("**Spec:** sonnet high, any").hold, "any");
    assert.equal(specChoice("**Spec:** sonnet high: the only module").hold, undefined);
    assert.deepEqual(specChoice("**Spec:** Opus medium."), { model: "opus", effort: "medium", why: "Opus medium." });
});

test("checkSteps wants builds in order, then the review, each with points and a why", () => {
    const s = (id, extra = {}) => ({ id, title: "t", model: "sonnet", effort: "medium", points: 7, why: "w", ...(id === "review" ? {} : { part: "ford" }), ...extra });
    const ok = (...ids) => JSON.stringify(ids.map((id) => (typeof id === "string" ? s(id) : id)));
    assert.ok(checkSteps(ok("build-1", "review")).steps);
    assert.ok(checkSteps(ok(s("build-1", { model: "opus", effort: "low", part: "clay" }), "review")).steps);
    assert.match(checkSteps(ok(s("build-1", { part: "freestyle" }), "review")).error, /part must be/);
    assert.ok(checkSteps(ok(s("build-1", { model: "sol", effort: "high", hold: "only" }), "review")).steps);
    assert.match(checkSteps(ok(s("build-1", { hold: "always" }), "review")).error, /hold must be/);
    assert.match(checkSteps("nope").error, /JSON/);
    assert.match(checkSteps(ok("review")).error, /build steps/);
    assert.match(checkSteps(ok("spec-review", "build-1", "review")).error, /build-1/);
    assert.match(checkSteps(ok("build-1", "build-3", "review")).error, /build-2/);
    assert.match(checkSteps(ok("build-1", "build-2")).error, /review/);
    assert.match(checkSteps(ok(s("build-1", { model: "gpt" }), "review")).error, /model/);
    assert.match(checkSteps(ok(s("build-1", { effort: "max" }), "review")).error, /effort/);
    assert.match(checkSteps(ok(s("build-1", { points: 13 }), "review")).error, /points/);
    assert.match(checkSteps(ok(s("build-1", { points: undefined }), "review")).error, /points/);
    assert.ok(checkSteps(ok("build-1", s("review", { points: undefined, model: "sonnet", effort: "high" }))).steps);
    assert.match(checkSteps(ok("build-1", s("review", { effort: "low" }))).error, /low effort/);
    assert.ok(checkSteps(ok(s("build-1", { part: "glaze", model: "opus", effort: "low" }), "review")).steps);
    assert.match(checkSteps(ok(s("build-1", { why: "" }), "review")).error, /no why/);
});

const step = (id, state = "open", meta = {}) => ({ number: 100, state, meta: { id, model: "sonnet", effort: "medium", ...meta } });
const piece = (number, labels, steps = [], extra = {}) => ({
    number,
    title: `Piece ${number}`,
    body: "**Goal:** rivers.\n**Spec:** opus low, because it's one module.\n**Spec-review:** opus medium, to read it cold.\n**Design:** docs/design/map.md\n\n**In scope**\n\n- rivers",
    labels: ["kind:piece", "relay:ready", ...labels],
    author: "DontPanic345",
    milestone: { number: 1, title: "M1" },
    steps,
    ...extra,
});

test("pieceAction starts, plans after the spec and after spec-review, then runs each open step in order", () => {
    assert.deepEqual(pieceAction(piece(1, [])), { action: "start" });
    assert.equal(pieceAction(piece(1, [], [step("spec")])).step.meta.id, "spec");
    assert.deepEqual(pieceAction(piece(1, [], [step("spec", "closed")])), { action: "plan" });
    assert.equal(pieceAction(piece(1, [], [step("spec", "closed"), step("spec-review")])).step.meta.id, "spec-review");
    assert.deepEqual(pieceAction(piece(1, [], [step("spec", "closed"), step("spec-review", "closed")])), { action: "plan" });
    const planned = piece(1, [], [step("spec", "closed"), step("review"), step("build-1"), step("spec-review", "closed")]);
    assert.equal(pieceAction(planned).step.meta.id, "build-1");
    const building = piece(1, [], [step("spec", "closed"), step("spec-review", "closed"), step("review"), step("build-2"), step("build-1", "closed")]);
    assert.equal(pieceAction(building).step.meta.id, "build-2");
    const blocked = piece(1, [], [step("spec", "closed"), step("spec-review", "closed"), step("build-1", "open", { status: "blocked" })]);
    assert.equal(pieceAction(blocked), null);
    const finished = piece(1, [], [step("spec", "closed"), step("spec-review", "closed"), step("build-1", "closed"), step("review", "closed")]);
    assert.equal(pieceAction(finished), null);
});

test("the QA line names the QA step's model, its effort and its seeds; an old Play line stands in, and no line means the default", () => {
    assert.deepEqual(qaChoice("**QA:** sonnet"), { model: "sonnet", effort: "medium", seeds: 1, why: "sonnet" });
    assert.equal(qaChoice("**QA:** sonnet, three seeds").seeds, 3);
    assert.equal(qaChoice("**QA:** opus high, 2 seeds").effort, "high");
    assert.equal(qaChoice("**QA:** none"), null);
    assert.deepEqual(qaChoice("**Play:** sonnet"), { model: "sonnet", effort: "medium", seeds: 1, why: "sonnet" });
    assert.equal(qaChoice("**Play:** none"), null);
    assert.equal(qaChoice("**Goal:** x"), QA_DEFAULT);
    assert.equal(QA_DEFAULT.model, "opus");
});

test("a piece's QA step runs after its builds and before its review; an old play step runs as QA; a retro's steps in order", () => {
    const ids = ["review", "qa", "build-2", "spec", "build-1", "spec-review"];
    assert.deepEqual([...ids].sort((a, b) => stepRank(a) - stepRank(b)), ["spec", "spec-review", "build-1", "build-2", "qa", "review"]);
    assert.equal(stepRank("play"), stepRank("qa"));
    const retro = RETRO_STEPS.map((s) => s.id);
    assert.deepEqual([...retro].reverse().sort((a, b) => stepRank(a) - stepRank(b)), retro);
    assert.deepEqual(retro, ["check", "ladder", "architecture", "relay", "wait", "game", "retro", "proposal"]);
    assert.deepEqual(["qa", "play", "wait", "ladder", "build-3"].map(stepKind), ["qa", "qa", "wait", "retro", "build"]);
    assert.equal(promptPath("players/player"), "relay/players/player.md");
    assert.equal(promptPath("qa"), "relay/prompts/qa.md");
});

// #547's body, as the owner wrote it: its Decided items wrap over lines, and one is the line the
// merge let through (#618).
const P547 = `**Goal:** A civ wins a clan by sending a warrior to it, and the stage shows it: the rules below are shown on 1-2 stage tests. An army that ends its turn on an unaligned clan's home makes the clan its civ's.
clan stays its civ's after the army leaves.

**Spec:** opus medium

**Play:** sonnet

**Decided:**

- At the end of a turn, a civ's army on a clan's home tile, with no army of another civ on that
  tile, acts on every clan living there.
- A clan stays aligned after the army leaves.
- The AI and its planner (\`units/ai.rs\`) play by the new rule, and makes clever strategic decisions about which clans to take and which to defend.

**In scope:** whose a clan is.

**After:** #546
`;

test("the owner's lines are the Goal and each Decided item, word for word, wrapped lines joined", () => {
    const lines = ownerLines(P547);
    assert.deepEqual(lines.map((l) => l.id), ["Goal", "D1", "D2", "D3"]);
    assert.match(lines[0].text, /^A civ wins a clan .* makes the clan its civ's\. clan stays its civ's after the army leaves\.$/);
    assert.equal(lines[1].text, "At the end of a turn, a civ's army on a clan's home tile, with no army of another civ on that tile, acts on every clan living there.");
    assert.equal(lines[3].text, "The AI and its planner (`units/ai.rs`) play by the new rule, and makes clever strategic decisions about which clans to take and which to defend.");
    assert.deepEqual(ownerLines("**Goal:** rivers.\n**Decided:** one line only.\n\n**In scope:** x"), [
        { id: "Goal", text: "rivers." },
        { id: "D1", text: "one line only." },
    ]);
    assert.deepEqual(ownerLines("no fields"), []);
    const ac = ownerLines("**Goal:** rivers.\n\n**Acceptance Criteria:**\n\n- [ ] A river runs downhill to the sea\n  on every retro map.\n- Fish live in rivers.\n\n**Decided:**\n\n1. Rivers are blue.");
    assert.deepEqual(ac.map((l) => [l.id, l.text]), [
        ["Goal", "rivers."],
        ["D1", "Rivers are blue."],
        ["AC1", "A river runs downhill to the sea on every retro map."],
        ["AC2", "Fish live in rivers."],
    ]);
});

const met = (id, extra = {}) => ({ id, verdict: "met", evidence: `qa/${id}.md, turn 300`, ...extra });

test("QA and the review are done only with a verdict and evidence on every owner line", () => {
    const lines = ownerLines(P547);
    const all = lines.map((l) => met(l.id));
    assert.equal(checkDone("qa", { status: "done", checks: all }, null, lines).result.status, "done");
    const none = checkDone("qa", { status: "done" }, null, lines).result;
    assert.equal(none.status, "pending");
    assert.match(none.note, /no `checks`/);
    assert.match(checkDone("review", { status: "done", merge: true, checks: all.slice(1) }, null, lines).result.note, /no verdict for Goal/);
    assert.match(checksError(lines, [...all.slice(0, 3), { id: "D3", verdict: "met" }]), /D3: a verdict needs its evidence/);
    assert.match(checksError(lines, [...all.slice(0, 3), { id: "D3", verdict: "kinda", evidence: "x" }]), /D3: verdict must be one of/);
    assert.equal(checkDone("build", { status: "done" }, null, lines).result.status, "done");
    assert.equal(checkDone("review", { status: "done", merge: false }, null).result.status, "done");
});

test("the crew merges only when every owner line is met: #547 would not have merged", () => {
    const lines = ownerLines(P547);
    const all = lines.map((l) => met(l.id));
    assert.equal(mergeRefusal(lines, { merge: true, checks: all }), null);
    assert.equal(mergeRefusal([], { merge: true }), null);
    // #547's review: D3 put off by build-4 and called not shown, with merge true.
    const review547 = { merge: true, checks: [...all.slice(0, 3), met("D3", { evidence: "army wins 35 -> 107; the judge says not shown" })] };
    assert.match(mergeRefusal(lines, review547), /D3 is met but put off/);
    assert.match(mergeRefusal(lines, { merge: true, checks: [...all.slice(0, 3), met("D3", { verdict: "partly" })] }), /D3 is partly/);
    assert.match(mergeRefusal(lines, { merge: true, checks: [...all.slice(0, 3), met("D3", { note: "worth the next tuning pass" })] }), /D3 is met but put off/);
    assert.match(mergeRefusal(lines, { merge: true }), /no `checks`/);
    // QA found D3 unmet: the review's met needs the commit after QA that fixed it.
    const qa = [...all.slice(0, 3), { id: "D3", verdict: "unmet", evidence: "no army reason names a clan" }];
    assert.match(mergeRefusal(lines, { merge: true, checks: all }, qa), /D3 was unmet in QA and no fix after QA is named/);
    assert.match(mergeRefusal(lines, { merge: true, checks: [...all.slice(0, 3), met("D3", { fixed: "abc123" })] }, qa, () => false), /D3 was unmet in QA/);
    assert.equal(mergeRefusal(lines, { merge: true, checks: [...all.slice(0, 3), met("D3", { fixed: "abc123" })] }, qa, (sha) => sha === "abc123"), null);
});

test("a retro waits for the owner's notes, `go`, or 72 hours after the step before", () => {
    const closed = new Date("2026-11-01T00:00:00Z");
    const steps = [step("relay", "closed", {}), step("wait")];
    steps[0].closedAt = closed.toISOString();
    const at = (ms) => new Date(closed.getTime() + ms);
    assert.equal(waitOver(steps, steps[1], at(RETRO_WAIT_MS - 1)), false);
    assert.equal(waitOver(steps, steps[1], at(RETRO_WAIT_MS)), true);
    assert.equal(waitOver(steps, step("wait", "open", { notes: "the scout starves" }), at(0)), true);
    assert.equal(waitOver(steps, step("wait", "open", { go: true }), at(0)), true);
    const retro = { ...piece(5, ["kind:retro"]), steps };
    assert.equal(pieceAction(retro, at(0)), null);
    assert.deepEqual(pieceAction(retro, at(RETRO_WAIT_MS)).action, "waited");
});

test("a retro or a fixes piece the crew opened can run; a retro needs no Spec line", () => {
    const retro = piece(5, ["kind:retro"], [], { author: BOT, body: "**Goal:** M4 read back." });
    assert.equal(holdReason(retro), null);
    assert.deepEqual(pieceAction(retro), { action: "start" });
    const m4 = { number: 7, title: "M4" };
    const fixes = piece(8, ["relay:fixes"], [], { author: BOT, milestone: m4 });
    const others = [piece(3, [], [], { milestone: m4 }), piece(4, ["relay:paused"], [], { milestone: m4 }), piece(6, [], [], { milestone: { number: 2 } }), fixes];
    assert.deepEqual(waitsFor(others, fixes), [3]);
    assert.match(holdReason({ ...fixes, before: [3] }), /other pieces \(#3\)/);
    assert.equal(holdReason({ ...fixes, before: [] }), null);
});

test("findings sort into fix and ask", () => {
    const result = {
        findings: [
            { title: "Disband all sends one", class: "fix", repro: "play/disband.lines" },
            { title: "No repro", class: "fix" },
            { title: "Less fun", class: "ask" },
        ],
        ideas: [{ title: "Herds" }, { body: "no title" }],
    };
    const m = { number: 7, title: "M4" };
    const { fix, ask } = sortFindings(result, { milestone: m });
    assert.deepEqual(fix.map((i) => i.title), ["Disband all sends one"]);
    assert.deepEqual(ask.map((i) => i.title), ["No repro", "Less fun", "Herds"]);
    assert.equal(sortFindings(result, { milestone: m, retro: true }).fix.length, 0);
    assert.equal(sortFindings(result).fix.length, 0);
    assert.equal(findingText(fix[0], "#9 play"), "**Disband all sends one** Repro: play/disband.lines (#9 play)");
});

test("the crew rewrites the PR's steps table, or puts it under Closes", () => {
    const table = "| Step | State |\n|---|---|\n| #1 review | done |\n\n$1.00 at list price so far.";
    const old = "Closes #9.\n\n| Step | State |\n|---|---|\n| #1 review | pending |\n\n$0.50 at list price so far.\n\n## Verdict\n\nmerge";
    assert.equal(withTable(old, table, 9), `Closes #9.\n\n${table}\n\n## Verdict\n\nmerge`);
    assert.equal(withTable("Closes #9.\n\n## Verdict", table, 9), `Closes #9.\n\n${table}\n\n\n## Verdict`);
});

test("a PR description the review rewrote without Closes gets it back", () => {
    const table = "| Step | State |\n|---|---|\n| #1 review | done |\n\n$1.00 at list price so far.";
    const rewritten = "| Step | State |\n|---|---|\n| #1 review | pending |\n\n$0.50 at list price so far.\n\n## Verdict\n\nmerge";
    assert.equal(withTable(rewritten, table, 9), `Closes #9.\n\n${table}\n\n## Verdict\n\nmerge`);
    assert.equal(withTable("## Verdict", table, 9), `Closes #9.\n\n${table}\n\n\n## Verdict`);
    assert.equal(withTable(null, table, 9), `Closes #9.\n\n${table}\n\n\n`);
});

test("a retro waits for its milestone's open pieces that aren't paused, the fixes piece included", () => {
    const m4 = { number: 7, title: "M4" };
    const retro = piece(9, ["kind:retro"], [], { author: BOT, milestone: m4 });
    const fixes = piece(8, ["relay:fixes"], [], { author: BOT, milestone: m4 });
    const others = [piece(3, [], [], { milestone: m4 }), piece(4, ["relay:paused"], [], { milestone: m4 }), piece(6, [], [], { milestone: { number: 2 } }), fixes, retro];
    assert.deepEqual(waitsFor(others, retro), [3, 8]);
    assert.deepEqual(waitsFor([piece(4, ["relay:paused"], [], { milestone: m4 }), retro], retro), []);
    assert.equal(milestoneTag({ title: "M4: Settling" }), "m4");
    assert.equal(milestoneTag({ title: "Later" }), null);
    assert.match(retroBody({ title: "M4" }), /docs\/proposals\/m5\.md/);
});

test("a proposal's pieces are its lettered sections with a Goal, After keys made numbers", () => {
    const md = [
        "# M4", "", "## 1. Foundation", "", "### S. The game proves itself", "", "**Goal:** a stage.", "", "**Spec:** sonnet high", "",
        "### E. A game that ends", "", "**Goal:** an end.", "", "**After:** #S", "",
        "## 3. Order and cost", "", "### Not a piece", "", "text",
    ].join("\n");
    const pieces = parseProposal(md);
    assert.deepEqual(pieces.map((p) => [p.key, p.title]), [["S", "The game proves itself"], ["E", "A game that ends"]]);
    assert.equal(pieceField(pieces[0].body, "Spec"), "sonnet high");
    assert.equal(withNumbers(pieces[1].body, { S: 150 }), "**Goal:** an end.\n\n**After:** #150");
});

test("holdReason needs a ready piece from the owner with the spec's model", () => {
    assert.equal(holdReason(piece(9, [])), null);
    assert.equal(holdReason(piece(9, ["waiting"])), "waiting on the owner");
    assert.equal(holdReason(piece(9, ["relay:paused"])), "paused");
    assert.equal(holdReason(piece(9, [], [], { milestone: null })), "no milestone");
    assert.equal(holdReason({ ...piece(9, []), labels: ["kind:piece"] }), "not ready");
    assert.equal(holdReason({ ...piece(9, []), author: "someone" }), "not opened by the owner");
    assert.match(holdReason(piece(9, [], [], { body: "**Goal:** rivers" })), /Spec/);
    assert.match(holdReason(piece(9, [], [], { body: "**Spec:** opus low" })), /Spec-review/);    // Once the spec step exists, its model is on the step, not the body.
    assert.equal(holdReason(piece(9, [], [step("spec")], { body: "**Goal:** rivers" })), null);
});

test("a piece waits for the pieces its After line names to be merged", () => {
    assert.deepEqual(afterOf("**Goal:** units.\n**After:** #31 and #32, for the map"), [31, 32]);
    assert.deepEqual(afterOf("**Goal:** units."), []);
    const after = [{ number: 31, merged: true }, { number: 32, merged: false }];
    assert.equal(holdReason(piece(9, [], [], { after })), "after #32, not merged yet");
    assert.equal(holdReason(piece(9, [], [], { after: [after[0]] })), null);
});

test("CI is green when every check finished and none failed", () => {
    const run = (status, conclusion) => ({ status, conclusion });
    assert.equal(checksGreen([run("completed", "success"), run("completed", "skipped")]), true);
    assert.equal(checksGreen([run("completed", "success"), run("in_progress", null)]), false);
    assert.equal(checksGreen([run("completed", "failure")]), false);
    assert.equal(checksGreen([]), false);
});

test("nextWork takes the oldest piece that can run", () => {
    const [older, newer] = [piece(2, []), piece(9, [])];
    assert.equal(nextWork([newer, older]).piece.number, 2);
    const waiting = piece(1, ["waiting"]);
    assert.equal(nextWork([waiting, newer]).piece.number, 9);
    assert.equal(nextWork([waiting]), null);
});

test("applyResult closes, retries once, then blocks", () => {
    const meta = { id: "build-1", attempts: 0, reply: "use the river map" };
    const done = applyResult(meta, { status: "done", summary: "Built it.", decisions: [{ decision: "Rivers flow east", why: "the map tilts" }, { why: "no decision" }] }, true);
    assert.equal(done.outcome, "done");
    assert.equal(done.meta.summary, "Built it.");
    assert.deepEqual(done.meta.decisions, [{ decision: "Rivers flow east", why: "the map tilts" }]);
    assert.equal(done.meta.reply, undefined);
    const first = applyResult(meta, { status: "pending", note: "half way" }, true);
    assert.deepEqual([first.outcome, first.meta.attempts, first.meta.note], ["pending", 1, "half way"]);
    const second = applyResult(first.meta, null, false);
    assert.equal(second.outcome, "blocked");
    assert.match(second.why, /2 times/);
    // A crashed session may not have read the owner's reply, so it's kept for the next one.
    assert.equal(applyResult(meta, null, false).meta.reply, "use the river map");
    assert.match(applyResult(meta, null, true, "Waiting on the test helper to finish.").meta.note, /without a result\. Its last message: "Waiting on the test helper to finish\."/);
    assert.equal(applyResult(meta, null, true).meta.note, "The session ended without saying where it got to.");
    assert.equal(applyResult(meta, { status: "pending", note: "half way" }, true, "Waiting.").meta.note, "half way");
    const blocked = applyResult(meta, { status: "blocked", blocker: "Needs a Steam account" }, true);
    assert.deepEqual([blocked.outcome, blocked.why], ["blocked", "Needs a Steam account"]);
});

test("readResult accepts only a known status, and a blocker with its reason", () => {
    assert.equal(readResult('{"status":"done"}').status, "done");
    assert.equal(readResult('{"status":"blocked"}'), null);
    assert.equal(readResult('{"status":"great"}'), null);
    assert.equal(readResult("not json"), null);
    assert.equal(readResult(null), null);
});

test("sessionStats measures the last turn's context", () => {
    const last = { message: { usage: { input_tokens: 10, cache_creation_input_tokens: 990, cache_read_input_tokens: 49_000, output_tokens: 0 } } };
    const result = {
        total_cost_usd: 1.25,
        modelUsage: {
            "claude-sonnet-x": { inputTokens: 100, outputTokens: 200, cacheReadInputTokens: 300, cacheCreationInputTokens: 400, contextWindow: 200_000 },
            "claude-haiku-x": { inputTokens: 5, outputTokens: 5, contextWindow: 200_000 },
        },
    };
    assert.deepEqual(sessionStats(last, result, "sonnet", 1), { cost: 1.25, context: 25, compactions: 1 });
    assert.deepEqual(sessionStats(null, null, "sonnet"), { cost: 0, context: 0, compactions: 0 });
    assert.equal(dollars(2.143), "$2.14");
});

test("usagePoints is each window's rise, and what was used since a reset", () => {
    assert.deepEqual(usagePoints({ session: 20, weekly: 9 }, { session: 38.4, weekly: 11 }), { fiveHour: 18, weekly: 2 });
    assert.deepEqual(usagePoints({ session: 45, weekly: 9 }, { session: 3, weekly: 10 }), { fiveHour: 3, weekly: 1 });
    assert.deepEqual(usagePoints(null, { session: 3, weekly: 10 }), { fiveHour: null, weekly: null });
});

test("a step's body is its status, its choice and its links, a build's to its brief", () => {
    const s = { id: "build-1", model: "opus", effort: "low", points: 10, part: "canvas", why: "Rivers are open." };
    const body = stepBody(piece(4, []), s, { pr: 7, route: "runs on the vendor with the most room" });
    assert.match(body, /^\*\*Status:\*\* ready\n\nStep `build-1` at capability \*\*opus low\*\*, which runs on the vendor with the most room, 10 points, canvas\. Rivers are open\./);
    assert.match(body, /Piece #4 · PR #7 · \[spec\.md\]\(https:\/\/github\.com\/DontPanic345\/sansfiat\/blob\/relay\/4\/relay\/specs\/4\/spec\.md\)/);
    assert.match(body, /spec\.md\) · \[the brief\]\(https:\/\/github\.com\/DontPanic345\/sansfiat\/blob\/relay\/4\/relay\/specs\/4\/build-1\.md\)$/);
    const closed = repointLinks(body, piece(4, []), "abc123");
    assert.match(closed, /blob\/abc123\/relay\/specs\/4\/spec\.md\) · \[the brief\]\(\S+\/blob\/abc123\/relay\/specs\/4\/build-1\.md\)$/);
    assert.doesNotMatch(closed, /blob\/relay\/4\//);
    assert.doesNotMatch(stepBody(piece(4, []), { id: "review", model: "sonnet", effort: "high", why: "w" }), /brief/);
    const done = withStatus(body, statusLine({ cost: 1.3, minutes: 12.6, attempts: 0 }, "done"));
    assert.match(done, /^\*\*Status:\*\* done, \$1\.30, 13 minutes\n/);
    assert.equal(statusLine({ cost: 2.51, minutes: 24.4, attempts: 0, vendor: "codex", ran: { model: "gpt-6.2-astra", effort: "medium" } }, "done"), "done, $2.51, 24 minutes on codex gpt-6.2-astra medium");
    assert.equal(done.match(/\*\*Status:\*\*/g).length, 1);
    assert.equal(statusLine({ cost: 0.5, minutes: 3, attempts: 1 }, "pending", "half way"), "not finished (attempt 1 of 2), $0.50, 3 minutes: half way");
    assert.equal(withStatus("old body", "skipped"), "**Status:** skipped\n\nold body");
});

test("initProblem refuses the wrong model and anything but auto mode", () => {
    assert.equal(initProblem({ model: "claude-sonnet-x", permissionMode: "auto" }, "sonnet"), null);
    assert.match(initProblem({ model: "claude-opus-x", permissionMode: "auto" }, "sonnet"), /mismatch/);
    assert.match(initProblem({ model: "claude-sonnet-x", permissionMode: "default" }, "sonnet"), /not auto/);
    assert.match(initProblem(null, "sonnet"), /no init frame/);
});

test("parseCommand and applyModel read the owner's commands", () => {
    assert.deepEqual(parseCommand("Thanks.\n/relay model build-2 Opus high"), { name: "model", args: ["build-2", "Opus", "high"] });
    assert.deepEqual(parseCommand("/relay run"), { name: "run", args: [] });
    assert.equal(parseCommand("no command here"), null);
    const meta = { id: "build-2", model: "sonnet", effort: "medium" };
    assert.deepEqual(applyModel(meta, ["Opus", "high"]), { ...meta, model: "opus", effort: "high" });
    assert.deepEqual(applyModel(meta, ["low"]), { ...meta, effort: "low" });
    assert.equal(applyModel(meta, ["fast"]), null);
});

test("atLevel moves headings outside code fences", () => {
    assert.equal(atLevel("# A\n## B\n```\n# c\n```", 2), "## A\n### B\n```\n# c\n```");
});

const files = (extra = {}) => ({
    prompts: { spec: "# Spec step", build: "# Build step", review: "# Review step", session: "# Every session" },
    brief: "# build-1: Rivers\n\nBuild rivers.",
    spec: "# Spec\n\n## Decisions",
    design: { "docs/design/map.md": "# Map\n\nRivers run downhill.", "docs/design/sea.md": null },
    designFiles: ["docs/design/map.md", "docs/design/clans.md"],
    diffStat: " engine/core/src/world.rs | 10 +",
    ...extra,
});

test("a spec session gets the piece, its design files and the spec prompt", () => {
    const text = sessionPrompt(piece(4, []), step("spec"), files());
    assert.match(text, /piece #4/);
    assert.match(text, /relay\/4/);
    assert.match(text, /- rivers/);
    assert.match(text, /Rivers run downhill/);
    assert.match(text, /docs\/design\/sea\.md`\n\nThat file doesn't exist yet/);
    assert.match(text, /- `docs\/design\/clans\.md`/);
    assert.doesNotMatch(text, /- `docs\/design\/map\.md`/);
    assert.match(text, /# Spec step/);
    assert.ok(text.indexOf("# Spec step") < text.indexOf("# Every session"));
});

test("a build session gets its brief, not the design, and the owner's reply", () => {
    const p = piece(4, [], [
        step("spec", "closed", { summary: "Wrote the spec.", decisions: [{ decision: "Rivers flow south", why: "" }] }),
        step("build-1", "closed", { summary: "Built rivers.", decisions: [{ decision: "Rivers flow east", why: "the map tilts" }] }),
    ]);
    const text = sessionPrompt(p, step("build-1", "open", { reply: "Use 0.5", note: "tests half done" }), files());
    assert.match(text, /^# build-1: Rivers/m);
    assert.doesNotMatch(text, /Rivers run downhill/);
    assert.match(text, /Use 0\.5/);
    assert.match(text, /commits are on the branch/);
    assert.match(text, /tests half done/);
    assert.match(text, /\*\*spec\*\*: Wrote the spec\.\n- \*\*build-1\*\*/);
    assert.doesNotMatch(text, /Rivers flow south/);
    assert.match(text, /\*\*build-1\*\*: Built rivers\.\n  - Decided: Rivers flow east \(the map tilts\)/);
    assert.throws(() => sessionPrompt(p, step("build-2"), files({ brief: null })), /build-2\.md is missing/);
});

test("a review session gets the piece, the diff, the whole spec and the steps, with no brief", () => {
    const text = sessionPrompt(piece(4, [], [step("build-1", "closed", { cost: 1 })]), step("review"), files({ brief: null }));
    assert.match(text, /Review this piece as built/);
    assert.match(text, /- rivers/);
    assert.match(text, /world\.rs \| 10/);
    assert.match(text, /# The whole spec/);
    assert.match(text, /# The steps\n\nPut this table .*\n\n\| Step \|/);
});

test("a QA session gets the piece, the owner's lines word for word, the spec's plan, the design, the earlier steps and its prompts", () => {
    const p = piece(4, [], [step("build-1", "closed", { summary: "Built it. Not done: the take half." })], { body: P547.replace("**Play:** sonnet", "**QA:** opus high, three seeds\n**Design:** docs/design/map.md") });
    const prompts = { ...files().prompts, qa: "# QA step", "players/player": "# The player", "players/judge": "# The judge" };
    const spec = "# Spec\n\n## Rules\n\nx\n\n## Play and proof\n\nLead Red on small 2 and watch the planner.\n\n## Steps\n\ny";
    const text = sessionPrompt(p, step("qa"), files({ prompts, spec, started: "2026-11-07T01:00:00Z", cap: 90 }));
    assert.match(text, /QA this piece's branch: a verdict on every owner line, then two led games, one on the piece and one general/);
    assert.match(text, /# The owner's lines[\s\S]*- \*\*D3\*\*: The AI and its planner \(`units\/ai.rs`\) play by the new rule, and makes clever strategic decisions about which clans to take and which to defend\./);
    assert.match(text, /# The spec's plan for play and proof[\s\S]*Lead Red on small 2/);
    assert.doesNotMatch(text, /## Steps\n\ny/);
    assert.match(text, /Rivers run downhill/);
    assert.match(text, /Not done: the take half/);
    assert.match(text, /# QA step[\s\S]*# The player[\s\S]*# The judge/);
    assert.match(text, /started at 2026-11-07T01:00:00Z, and the crew stops it after 90 minutes/);
    assert.match(sessionPrompt(p, step("qa"), files({ prompts, spec: "# Spec" })), /The spec names none/);
    assert.equal(qaPlan("# Spec\n\n## How we prove it\n\nz"), "## How we prove it\n\nz");
});

test("a review session gets the owner's lines and QA's verdicts", () => {
    const qa = step("qa", "closed", { checks: [{ id: "D3", verdict: "unmet", evidence: "no army reason | names a clan" }], summary: "QA'd." });
    const text = sessionPrompt(piece(4, [], [qa], { body: P547 }), step("review"), files({ brief: null }));
    assert.match(text, /# The owner's lines[\s\S]*`fixed`, the commit after QA's/);
    assert.match(text, /# QA's verdicts\n\n\| Line \| QA's verdict \| Evidence \|\n\|---\|---\|---\|\n\| D3 \| unmet \| no army reason \\\| names a clan \|/);
});

test("a retro session works in the milestone's retro folder, and the game step gets the owner's notes", () => {
    const retro = piece(5, ["kind:retro"], [], { body: "**Goal:** M4 read back.", milestone: { number: 7, title: "M4" } });
    const prompts = { ...files().prompts, retro: "# The retro\n\nShared.\n\n## An angle file\n\nVerdict first.\n\n## `ladder`\n\nCost it.\n\n## `game`\n\nNotes first.\n" };
    const ladder = sessionPrompt(retro, step("ladder"), files({ prompts }));
    assert.match(ladder, /retro #5/);
    assert.match(ladder, /relay\/retro\/m4\//);
    assert.match(ladder, /The ladder angle, as `retro.md` says below under `ladder`/);
    assert.match(ladder, /Shared\.[\s\S]*Verdict first\.[\s\S]*Cost it\./);
    assert.doesNotMatch(ladder, /Notes first\./);
    assert.doesNotMatch(ladder, /owner's notes/);
    const game = sessionPrompt(retro, step("game"), files({ prompts, notes: "The scout starves." }));
    assert.match(game, /relay\/retro\/m4\/owner\.md[\s\S]*The scout starves\./);
    assert.match(sessionPrompt(retro, step("game"), files({ prompts, notes: null })), /None came in 72 hours/);
});

test("stepsTable shows each step's state and spend", () => {
    const table = stepsTable([
        step("review"),
        { ...step("build-1", "closed", { model: "opus", effort: "low", part: "canvas", points: 10, cost: 1.5, minutes: 12.6, fiveHour: 8, weekly: 1, attempts: 0, sessions: 1 }), stateReason: "completed" },
        { ...step("spec", "closed", { cost: 2 }), stateReason: "completed" },
    ]);
    const rows = table.split("\n");
    assert.equal(rows[3], "| #100 build-1 | done | canvas |  | opus | low | 10 | 1 | $1.50 | 13 | 8 | 1 |");
    assert.match(rows[4], /\| #100 review \| pending \|/);
    assert.equal(rows.at(-1), "$3.50 at list price so far.");
});

test("redact hides secrets of eight characters or more, and any GitHub token", () => {
    assert.equal(redact("token abcdefgh and xy", ["abcdefgh", "xy"]), "token *** and xy");
    const ghs = "ghs_" + "a1B2".repeat(9);
    assert.equal(redact(`password=${ghs}\n`, []), "password=***\n");
    assert.equal(redact("ghost_writer ghs_short", []), "ghost_writer ghs_short");
});

const WHOLE = ["**Goal:** a rival.", "**Whole:** opus medium: one session", "**Design:** docs/design/map.md"].join("\n");

test("a Whole line gives the piece one step, with no spec, that runs and then is finished", () => {
    assert.deepEqual(wholeChoice(WHOLE), { model: "opus", effort: "medium", why: "opus medium: one session" });
    assert.equal(wholeChoice(piece(1, []).body), null);
    assert.equal(holdReason(piece(1, [], [], { body: WHOLE })), null);
    assert.equal(stepKind("whole"), "whole");
    assert.equal(pieceAction(piece(1, [], [step("whole")], { body: WHOLE })).step.meta.id, "whole");
    assert.equal(pieceAction(piece(1, [], [step("whole", "closed")], { body: WHOLE })), null);
});

test("a whole step runs five hours, and starts only on a 5-hour window that is at most half used", () => {
    assert.equal(capOf("whole"), 300 * 60_000);
    assert.equal(capOf("build-1"), 90 * 60_000);
    assert.equal(stopOf("whole"), WHOLE_STOP);
    assert.equal(pace({ session: 49, weekly: 0, weeklyResetsAt: resets }, day(1), stopOf("whole")).ok, true);
    const used = pace({ session: 60, weekly: 0, weeklyResetsAt: resets, sessionResetsAt: resets }, day(1), stopOf("whole"));
    assert.equal(used.ok, false);
    assert.equal(used.until, resets);
    assert.equal(pace({ session: 60, weekly: 0, weeklyResetsAt: resets }, day(1), stopOf("review")).ok, true);
});

test("a whole session gets the piece, its design, its cap and the whole prompt", () => {
    const f = files({ prompts: { whole: "# Whole step", session: "# Every session" }, started: "2026-11-10T00:00:00.000Z", cap: 300 });
    const text = sessionPrompt(piece(4, [], [], { body: WHOLE }), step("whole", "open", { model: "opus" }), f);
    assert.match(text, /Plan and build this whole piece in this one session, then hand it to the review/);
    assert.match(text, /stops it after 300 minutes/);
    assert.match(text, /a rival/);
    assert.match(text, /Rivers run downhill/);
    assert.ok(text.indexOf("# Whole step") < text.indexOf("# Every session"));
    assert.doesNotMatch(text, /# The diff to review/);
});

test("a whole step may hand on: the crew plans from its steps.json, the review alone or builds first", () => {
    const review = { id: "review", title: "Review the piece", model: "sonnet", effort: "high", why: "w" };
    assert.ok(checkSteps(JSON.stringify([review]), 0).steps);
    assert.match(checkSteps(JSON.stringify([review])).error, /build steps/);
    assert.equal(pieceAction(piece(1, [], [step("whole", "closed", { handed: true })], { body: WHOLE })).action, "plan");
    assert.equal(stepRank("whole") < stepRank("build-1"), true);
    const made = planSteps([{ id: "build-1" }, review], { model: "sonnet", effort: "medium", why: "sonnet" });
    assert.deepEqual(made.map((s) => s.id), ["build-1", "qa", "review"]);
    assert.deepEqual(planSteps([review], null), [review]);
});

test("a whole step gives no verdict: it is done only by handing on to the review", () => {
    assert.deepEqual(checkDone("whole", { status: "done", summary: "s" }, null), { result: { status: "done", summary: "s" }, handed: true });
    assert.equal(checkDone("whole", { status: "done", merge: true }, null).handed, true);
    const unread = checkDone("whole", { status: "done", merge: true }, "steps.json isn't JSON");
    assert.equal(unread.handed, false);
    assert.equal(unread.result.status, "pending");
    assert.match(unread.result.note, /hands on to the review/);
    assert.equal(checkDone("review", { status: "done" }, null).result.status, "pending");
    assert.equal(checkDone("review", { status: "done", merge: false }, null).result.status, "done");
    assert.equal(checkDone("build", { status: "done" }, null).result.status, "done");
    assert.equal(checkDone("whole", { status: "pending", note: "n" }, null).result.status, "pending");
});

test("a session's prompt gives its usage windows, and a designer's the milestone's open ideas", () => {
    const f = files({ prompts: { whole: "# Whole step", session: "# Every session" }, usage: { session: 3.2, weekly: 41 }, ideas: "- [ ] **Ports**: a harbour (#9 build-1)" });
    const text = sessionPrompt(piece(4, [], [], { body: WHOLE }), step("whole", "open", { model: "opus" }), f);
    assert.match(text, /stands at 3% and the week at 41% as you start, and a hook tells you both again every 10 minutes/);
    assert.match(text, /# The milestone's open ideas[\s\S]*\*\*Ports\*\*/);
    assert.doesNotMatch(sessionPrompt(piece(4, []), step("build-1"), files({ brief: "# b", ideas: "- [ ] **Ports**" })), /Ports/);
});

test("the usage limit ending a session is told apart from a failure", () => {
    assert.equal(hitLimit({ is_error: true, result: "API Error: 429 usage_limit_reached" }), true);
    assert.equal(hitLimit({ is_error: true, result: "something else broke" }), false);
    assert.equal(hitLimit({ is_error: false, result: "done; usage limit is fine" }), false);
    assert.equal(hitLimit({ is_error: true, api_error_status: 429, result: "You've hit your 5-hour limit · resets 3:40pm (UTC)" }), true);
    assert.equal(hitLimit(null), false);
});

test("ideas are lines on one issue: added once, ticked when taken, and the open ones go to a designer", () => {
    const body = withIdeas("Ideas.\n", [{ title: "Ports", body: "a harbour" }, { title: "Herds" }], "#9 build-1");
    assert.equal(body, "Ideas.\n- [ ] **Ports**: a harbour (#9 build-1)\n- [ ] **Herds** (#9 build-1)\n");
    assert.equal(withIdeas(body, [{ title: "Ports" }], "#10 play"), body);
    const ticked = tickIdeas(body, ["Ports"], "#11 whole");
    assert.match(ticked, /- \[x\] \*\*Ports\*\*: a harbour \(#9 build-1\) Taken by #11 whole\./);
    assert.equal(openIdeas(ticked), "- [ ] **Herds** (#9 build-1)");
    assert.equal(openIdeas("Ideas.\n"), null);
    assert.equal(allIdeas(ticked).split("\n").length, 2);
    assert.equal(allIdeas("Ideas.\n"), null);
});

test("a merge falls back to a merge commit when the repository refuses squash, and only then", async () => {
    const tried = [];
    const refuse = async (body) => {
        tried.push(body.merge_method);
        if (body.merge_method === "squash") throw new Error("GitHub PUT /pulls/7/merge: HTTP 405 Squash merges are not allowed on this repository.");
        return { merged: true };
    };
    assert.deepEqual(await mergePr({ number: 7 }, "abc", "T (#7)", refuse), { merged: true });
    assert.deepEqual(tried, ["squash", "merge"]);
    const conflict = async () => {
        throw new Error("GitHub PUT /pulls/7/merge: HTTP 405 Pull Request is not mergeable");
    };
    await assert.rejects(mergePr({ number: 7 }, "abc", "T (#7)", conflict), /not mergeable/);
});

test("a merged proposal's Ideas section names the proposed issues it takes or drops", () => {
    const md = "# M5\n\n## Ideas\n\n- #220, #239: taken in A\n- #272: dropped, the search is fast enough\n- #181: kept for M6\n\n## Pieces\n\n- #999 taken";
    assert.deepEqual(settledIdeas(md).map((i) => i.number), [220, 239, 272]);
    assert.equal(settledIdeas("# M5").length, 0);
});

test("the run log is one issue per milestone, and its report gives both windows", () => {
    assert.equal(logTitle({ title: "M5" }), "Relay log: M5");
    assert.equal(logTitle(null), "Relay log");
    assert.equal(usageReport({ session: 54.6, weekly: 60, weeklyResetsAt: resets }, day(5)), "5-hour 55%, week 60% of the 67.9% day 5 allows");
});

test("the usage hook speaks every ten minutes and as the window passes a mark, and says to commit, then to stop", () => {
    assert.equal(due(null, 1e9), false);
    assert.equal(due(0, 9 * 60_000), false);
    assert.equal(due(0, 10 * 60_000), true);
    const now = new Date("2026-11-12T00:00:00Z");
    const at = (session) => say({ session, weekly: 40, sessionResetsAt: new Date("2026-11-12T01:30:00Z") }, now);
    assert.equal(at(20), "Usage: 20% of the 5-hour window, which resets in 90 minutes; 40% of the week.");
    assert.match(at(75), /Commit and push what you have/);
    assert.match(at(85), /Stop here/);
    assert.equal(crossed(60, 69), false);
    assert.equal(crossed(60, 71), true);
    assert.equal(crossed(71, 84), false);
    assert.equal(crossed(71, 102), true);
    assert.equal(fromFile(null), null);
    const file = path.join(os.tmpdir(), `relay-usage-test-${process.pid}.json`);
    fs.writeFileSync(file, JSON.stringify({ session: 88, weekly: 40, sessionResetsAt: now }));
    assert.deepEqual(fromFile(file), { session: 88, weekly: 40, sessionResetsAt: now });
    fs.rmSync(file);
});

test("a session stopped by the usage limit, or by itself past the window's last mark, costs no attempt", () => {
    const pending = { status: "pending", note: "n" };
    assert.equal(freeStop({ limited: true, exitOk: false, result: null, after: null }), "limit");
    assert.equal(freeStop({ limited: false, exitOk: true, result: pending, after: { session: 86 } }), "window");
    assert.equal(freeStop({ limited: false, exitOk: true, result: pending, after: { session: 60 } }), null);
    assert.equal(freeStop({ limited: false, exitOk: false, result: pending, after: { session: 90 } }), null);
    assert.equal(freeStop({ limited: false, exitOk: true, result: { status: "blocked" }, after: { session: 90 } }), null);
});

test("a Haiku session goes without Monitor; the others keep it", () => {
    assert.deepEqual(barredTools("haiku"), ["--disallowedTools", "Monitor"]);
    assert.deepEqual(barredTools("sonnet"), []);
    assert.deepEqual(barredTools(undefined), []);
});

const TWIN_BODY = "**Goal:** rivers.\n**Spec:** opus low, settled.\n**Twin:** opus medium, does low hold up?\n**Spec-review:** opus medium\n**Design:** docs/design/map.md";

test("a piece's Twin line runs its spec twice, then a pick before spec-review", () => {
    const p = piece(9, [], [], { body: TWIN_BODY });
    const spec = { id: "spec", title: "Spec and briefs", model: "opus", effort: "low", why: "w" };
    const made = specSteps(p, spec, () => 0.9);
    assert.deepEqual(made.map((s) => s.id), ["spec", "spec-twin", "spec-pick"]);
    const [ladder, twin, pick] = made;
    assert.deepEqual(pairBranches(p), ["relay/9-spec-a", "relay/9-spec-b"]);
    assert.deepEqual([ladder.model, ladder.effort, ladder.branch], ["opus", "low", "relay/9-spec-b"]);
    assert.deepEqual([twin.model, twin.effort, twin.branch, twin.of], ["opus", "medium", "relay/9-spec-a", "spec"]);
    assert.match(twin.why, /does low hold up/);
    assert.deepEqual([pick.model, pick.effort, pick.of, pick.branch], ["opus", "medium", "spec", undefined]);
    assert.equal(specSteps(p, spec, () => 0.1)[0].branch, "relay/9-spec-a");
    assert.deepEqual(specSteps(piece(9, []), spec), [spec]);
    assert.deepEqual(["spec-review", "spec-pick", "spec-twin", "spec"].sort((a, b) => stepRank(a) - stepRank(b)), ["spec", "spec-twin", "spec-pick", "spec-review"]);
    assert.deepEqual(["spec-twin", "spec-pick"].map(stepKind), ["spec", "pick"]);
    const picked = piece(9, [], [step("spec", "closed", { branch: "relay/9-spec-b" }), step("spec-twin", "closed"), step("spec-pick", "closed")]);
    assert.equal(pieceAction(picked).action, "plan");
});

test("the pick's verdict reads back as runs: which won, which were good enough, and the extras", () => {
    const steps = [step("spec", "closed", { branch: "relay/9-spec-b" }), step("spec-twin", "closed", { branch: "relay/9-spec-a", of: "spec" }), step("spec-pick")];
    const pair = pairSteps(steps);
    assert.equal(pair.ladder.meta.id, "spec");
    assert.equal(pairSteps([step("spec")]), null);
    assert.equal(sideOf("relay/9-spec-a"), "A");
    assert.deepEqual(pickOutcome(pair, "A"), { chose: "twin", ladder: "none", twin: "all" });
    assert.deepEqual(pickOutcome(pair, "B"), { chose: "ladder", ladder: "all", twin: "none" });
    assert.deepEqual(pickOutcome(pair, "both"), { chose: "both", ladder: "part", twin: "part" });
    assert.equal(pickOutcome(pair, undefined), null);
    assert.deepEqual(pickVerdict(pair, { chose: "A", good: { A: true, B: true }, extras: "minor" }), { chose: "twin", good: { ladder: true, twin: true }, extras: "minor" });
    assert.deepEqual(pickVerdict(pair, {}), {});
    assert.equal(checkDone("pick", { status: "done" }, null).result.status, "done");
});

test("a twin is told it's the spec, on its own branch, and sees neither run's summary", () => {
    const p = piece(9, [], [step("spec", "closed", { summary: "Planned it on Opus low.", branch: "relay/9-spec-b" })], { body: TWIN_BODY });
    const text = sessionPrompt(p, step("spec-twin", "open", { of: "spec", branch: "relay/9-spec-a", reply: "Use 0.5" }), files());
    assert.match(text, /on its branch, `relay\/9-spec-a`/);
    assert.match(text, /# Your step: #9 spec\n/);
    assert.match(text, /this step, `spec`, only/);
    assert.match(text, /# Spec step/);
    assert.doesNotMatch(text, /Planned it on Opus low/);
});

test("a pick session gets the piece, its design and both specs as A and B", () => {
    const p = piece(9, [], [
        step("spec", "closed", { summary: "Planned it one way.", branch: "relay/9-spec-b", decisions: [{ decision: "Rivers flow east", why: "" }] }),
        step("spec-twin", "closed", { summary: "Planned it another.", branch: "relay/9-spec-a", of: "spec", ideas: [{ title: "Ports" }] }),
    ]);
    const prompts = { ...files().prompts, pick: "# Pick step" };
    const text = sessionPrompt(p, step("spec-pick", "open", { of: "spec" }), files({ prompts, sides: { A: " spec.md | 3 +", B: " spec.md | 9 +" } }));
    assert.match(text, /version A on `relay\/9-spec-a` and version B on `relay\/9-spec-b`/);
    assert.match(text, /land the result on `relay\/9`/);
    assert.match(text, /# The piece both versions planned/);
    assert.match(text, /Rivers run downhill/);
    assert.match(text, /# Version A\n\nPlanned it another\.\n\nIdeas, not built:\n- \*\*Ports\*\*\n\n```\nspec\.md \| 3 \+/);
    assert.match(text, /# Version B\n\nPlanned it one way\.\n- Decided: Rivers flow east\n\n```\nspec\.md \| 9 \+/);
    assert.ok(text.indexOf("# Version A") < text.indexOf("# Version B"));
    assert.doesNotMatch(text, /twin/i);
    assert.match(text, /# Pick step/);
});

test("the steps table says what each run landed and what the pick chose", () => {
    const table = stepsTable([
        { ...step("spec", "closed", { branch: "relay/9-spec-b", picked: "none", cost: 2 }), stateReason: "completed" },
        { ...step("spec-twin", "closed", { branch: "relay/9-spec-a", picked: "all", cost: 1 }), stateReason: "completed" },
        { ...step("spec-pick", "closed", { chose: "twin", cost: 1 }), stateReason: "completed" },
    ]);
    assert.match(table, /\| #100 spec \| done, none landed \|/);
    assert.match(table, /\| #100 spec-twin \| done, all landed \|/);
    assert.match(table, /\| #100 spec-pick \| done, chose twin \|/);
    assert.match(table, /\$4\.00 at list price so far\./);
});

test("unwrap puts each paragraph and list item on one line, and leaves blocks as they are", () => {
    const md = [
        "**Goal:** Clans are won",
        "by warriors.",
        "**Spec:** opus medium",
        "",
        "A paragraph wrapped",
        "  over lines.\r",
        "",
        "- An item that",
        "  carries on.",
        "  - A nested item",
        "1. A numbered",
        "   item.",
        "",
        "| a | b |",
        "|---|---|",
        "A line after a table.",
        "",
        "```",
        "code stays",
        "as it is",
        "```",
        "Ends with a break  ",
        "here.",
        "<!-- relay {\"id\":\"build-1\"} -->",
        "# Heading",
        "Text.",
    ].join("\n");
    const out = [
        "**Goal:** Clans are won by warriors.",
        "**Spec:** opus medium",
        "",
        "A paragraph wrapped over lines.",
        "",
        "- An item that carries on.",
        "  - A nested item",
        "1. A numbered item.",
        "",
        "| a | b |",
        "|---|---|",
        "A line after a table.",
        "",
        "```",
        "code stays",
        "as it is",
        "```",
        "Ends with a break  ",
        "here.",
        "<!-- relay {\"id\":\"build-1\"} -->",
        "# Heading",
        "Text.",
    ].join("\n");
    assert.equal(unwrap(md), out);
    assert.equal(unwrap(out), out);
});
