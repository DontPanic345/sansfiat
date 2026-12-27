import assert from "node:assert/strict";
import { test } from "node:test";
import { baseOf, baseBranch, baseRef, specBranch, pinChoice, pinSteps, fromMain, baseNote, benchDone } from "./bench.mjs";
import { drops, holdReason, specFrom, specDir, askChoice, stepKind, stepRank } from "./steps.mjs";
import { sessionPrompt } from "./prompt.mjs";

const piece = (body) => ({
    number: 630,
    title: "A clan is won by the warrior who stands on it",
    body,
    labels: ["kind:piece", "relay:ready"],
    milestone: { number: 9, title: "Benchmarks" },
    steps: [],
});

const BODY = "**Goal:** clans.\n**Spec:** opus medium\n**Spec-review:** opus medium\n**Base:** fe5fe53\n**Build:** sol only\n**Review:** opus medium only";

test("a Base line names the commit a benchmark builds from, and its base branch", () => {
    assert.equal(baseOf(piece(BODY)), "fe5fe53");
    assert.equal(baseOf(piece("**Base:** `FE5FE53e95f`: before #598")), "fe5fe53e95f");
    assert.equal(baseOf(piece("**Goal:** clans.")), null);
    assert.equal(baseOf(piece("**Base:** main")), null);
    assert.equal(baseBranch(piece(BODY)), "relay/630-base");
    assert.equal(baseRef(piece(BODY)), "origin/relay/630-base");
    assert.equal(baseRef(piece("**Goal:** clans.")), "origin/main");
});

test("a pin names a model, and an effort and hold when it gives them", () => {
    assert.deepEqual(pinChoice("sol only"), { model: "sol", effort: null, hold: "only", why: "sol only" });
    assert.deepEqual(pinChoice("opus high prefer: the top rung"), { model: "opus", effort: "high", hold: "prefer", why: "opus high prefer: the top rung" });
    assert.equal(pinChoice("same"), null);
    assert.equal(pinChoice(null), null);
});

test("Build and Review lines pin those steps, and the rest keep the spec's choice", () => {
    const steps = [
        { id: "build-1", title: "Rules", part: "easel", model: "haiku", effort: "high", points: 4, why: "Open 0." },
        { id: "build-2", title: "Planner", part: "canvas", model: "opus", effort: "low", points: 10, why: "Open 4." },
        { id: "review", title: "Review the piece", model: "opus", effort: "medium", why: "Judges." },
    ];
    const pinned = pinSteps(steps, BODY);
    assert.deepEqual(
        pinned.map((s) => [s.id, s.model, s.effort, s.hold]),
        [
            ["build-1", "sol", "high", "only"],
            ["build-2", "sol", "low", "only"],
            ["review", "opus", "medium", "only"],
        ],
    );
    assert.match(pinned[0].why, /^Open 0\. The piece's Build line pins it: sol only$/);
    assert.equal(pinned[1].part, "canvas");
    assert.deepEqual(pinSteps(steps, "**Goal:** clans.\n**Review:** same"), steps);
});

test("a benchmark may drop its spec-review and review, and ends at its last step", () => {
    const lean = "**Goal:** clans.\n**Spec:** opus medium\n**Spec-review:** none\n**Base:** fe5fe53\n**Build:** sol only\n**Review:** none";
    assert.equal(drops(lean, "Spec-review"), true);
    assert.equal(drops(lean, "Review"), true);
    assert.equal(drops(BODY, "Review"), false);
    // Only a benchmark drops them: without a Base line, none is no model and the piece waits.
    assert.equal(drops("**Spec-review:** none", "Spec-review"), false);
    const owner = (body) => ({ ...piece(body), author: "DontPanic345" });
    assert.equal(holdReason(owner(lean)), null);
    assert.match(holdReason(owner("**Goal:** clans.\n**Spec:** opus medium\n**Spec-review:** none")), /Spec-review/);
    const steps = [
        { id: "build-1", title: "Rules", part: "easel", model: "haiku", effort: "high", points: 4, why: "Open 0." },
        { id: "review", title: "Review the piece", model: "opus", effort: "medium", why: "Judges." },
    ];
    assert.deepEqual(pinSteps(steps, lean).map((s) => [s.id, s.model]), [["build-1", "sol"]]);
    const issue = (number, id, state) => ({ number, state, meta: { id } });
    const run = [issue(1, "spec", "closed"), issue(2, "build-1", "closed"), issue(3, "play", "open")];
    assert.equal(benchDone(piece(lean), run, run[2]), true);
    assert.equal(benchDone(piece(lean), run, run[1]), false);
    assert.equal(benchDone(piece(BODY), run, run[2]), false);
});

test("a base branch takes main's Relay but keeps the commit's specs, retro and runs, and leaves out the graders", () => {
    const entries = ["relay/README.md", "relay/prompts", "relay/players", "relay/specs", "relay/retro", "relay/bench", "relay/steps.mjs", "relay/vendors", ""];
    assert.deepEqual(fromMain(entries), ["relay/README.md", "relay/prompts", "relay/players", "relay/steps.mjs", "relay/vendors"]);
});

test("a benchmark session is told it builds on its base, and the review diffs against it", () => {
    assert.equal(baseNote(piece("**Goal:** clans.")), null);
    const step = { number: 700, state: "open", meta: { id: "review", model: "opus", effort: "medium" } };
    const files = { prompts: { review: "# Review step", session: "# Every session" }, design: {}, designFiles: [], diffStat: " engine/core/src/units/ai.rs | 40 +" };
    const text = sessionPrompt(piece(BODY), step, files);
    assert.match(text, /# A benchmark run/);
    assert.match(text, /builds from `fe5fe53`/);
    assert.match(text, /never merge `origin\/main` in/);
    assert.match(text, /The piece's changes against `relay\/630-base`/);
    assert.doesNotMatch(sessionPrompt(piece("**Goal:** clans."), step, files), /benchmark/);
});

test("an arm that builds another arm's spec shares its branch, spec and base, and runs no spec", () => {
    const from = "**Goal:** clans.\n**Spec:** from #640\n**Spec-review:** none\n**Base:** fe5fe53\n**Build:** sonnet low only\n**Review:** none";
    assert.equal(specFrom(from), 640);
    assert.equal(specFrom("**Spec:** from #640"), null);
    assert.equal(specFrom(BODY), null);
    assert.equal(specDir(piece(from)), "relay/specs/640");
    assert.equal(specDir(piece(BODY)), "relay/specs/630");
    assert.equal(specBranch(piece(from)), "relay/640");
    assert.equal(specBranch(piece(BODY)), null);
    assert.equal(baseBranch(piece(from)), "relay/640-base");
    assert.equal(holdReason({ ...piece(from), author: "DontPanic345" }), null);
    // Its steps are only builds, so one build that closes ends it.
    const issue = (number, id, state) => ({ number, state, meta: { id } });
    const run = [issue(2, "build-1", "open")];
    assert.equal(benchDone(piece(from), run, run[0]), true);
});

test("Build: none ends a benchmark after its spec", () => {
    const only = "**Goal:** clans.\n**Spec:** astra high only\n**Spec-review:** none\n**Base:** fe5fe53\n**Build:** none\n**Review:** none";
    const steps = [
        { id: "build-1", title: "Rules", part: "easel", model: "haiku", effort: "high", points: 4, why: "Open 0." },
        { id: "review", title: "Review the piece", model: "opus", effort: "medium", why: "Judges." },
    ];
    assert.deepEqual(pinSteps(steps, only), []);
    assert.equal(pinSteps(steps, "**Goal:** clans.\n**Build:** none").length, 2);
});

test("an Ask line runs one ask session on its model, and the piece ends with it", () => {
    const ask = "**Goal:** draft a rubric.\n**Base:** fe5fe53\n**Ask:** astra high only\n**Review:** none";
    assert.deepEqual(askChoice(ask), { model: "astra", effort: "high", hold: "only", why: "astra high only" });
    assert.equal(askChoice("**Ask:** astra high only"), null);
    assert.equal(stepKind("ask"), "ask");
    assert.equal(stepRank("ask"), 0);
    assert.equal(holdReason({ ...piece(ask), author: "DontPanic345" }), null);
    const issue = (number, id, state) => ({ number, state, meta: { id } });
    const run = [issue(2, "ask", "open")];
    assert.equal(benchDone(piece(ask), run, run[0]), true);
    const prompt = sessionPrompt(piece(ask), { meta: { id: "ask" } }, { prompts: { ask: "# Ask\n\nThe ask rules.", session: "# Every Relay session" } });
    assert.match(prompt, /Do the one job this piece asks/);
    assert.match(prompt, /draft a rubric/);
    assert.match(prompt, /The ask rules/);
    assert.match(prompt, /A benchmark run/);
});
