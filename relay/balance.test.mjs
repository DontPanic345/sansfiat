import assert from "node:assert/strict";
import { test } from "node:test";
import { OWNER } from "./base.mjs";
import { ROLE, roleOf, vendorFor, walk, windowsLine, verdictsLine, stopUntil, readings, CROSS_WAIT_MS } from "./balance.mjs";
import { holdReason, readyWork, stepsTable, namedVendor } from "./steps.mjs";
import { parseCommand, applyVendor } from "./events.mjs";

// Readings made up here: the week is on its seventh day, so its line is 95%. A window's reset is an hour on.
const now = new Date("2026-12-03T12:00:00Z");
const resets = new Date(now.getTime() + 86400_000);
const reading = (session, weekly, sessionResetsAt = new Date(now.getTime() + 3600_000)) => ({ session, weekly, weeklyResetsAt: resets, sessionResetsAt });

const BODY = "**Goal:** rivers.\n**Spec:** opus low, because it's one module.\n**Spec-review:** opus medium, to read it cold.\n\n**In scope**\n\n- rivers";
const pc = (number, steps = [], body = BODY, extra = {}) => ({
    number,
    title: `Piece ${number}`,
    body,
    labels: ["kind:piece", "relay:ready"],
    author: OWNER,
    milestone: { number: 1, title: "M6" },
    after: [],
    steps,
    ...extra,
});
const st = (id, meta = {}, state = "open") => ({ number: 100, state, meta: { id, model: "sonnet", effort: "medium", ...meta } });
const done = (id, meta = {}) => st(id, meta, "closed");
const both = (claude, codex) => ({ claude, codex });

test("the M6 role rule: spec, twin, pick, play and the retro on Claude; builds and wholes balance; the reviews cross", () => {
    assert.equal(roleOf("spec"), "claude");
    assert.equal(roleOf("spec-twin"), "claude");
    assert.equal(roleOf("spec-pick"), "claude");
    assert.equal(roleOf("play"), "claude");
    assert.equal(roleOf("retro"), "claude");
    assert.equal(roleOf("check"), "claude");
    assert.equal(roleOf("build-3"), "balance");
    assert.equal(roleOf("whole"), "balance");
    assert.equal(roleOf("spec-review"), "cross");
    assert.equal(roleOf("review"), "cross");
    assert.equal(Object.keys(ROLE).length, 8);
});

test("a spec runs on Claude while Claude has room and Codex has more", () => {
    const known = both(reading(10, 40), reading(5, 10));
    assert.equal(vendorFor(pc(1), st("spec"), known, now).vendor, "claude");
});

test("a build goes to the vendor with more room under its weekly line", () => {
    const known = both(reading(10, 50), reading(10, 20));
    const pick = vendorFor(pc(1), st("build-1"), known, now);
    assert.equal(pick.vendor, "codex");
    assert.match(pick.why, /most room/);
});

test("a tie in room, to the whole percent, goes to the lower week", () => {
    // Claude: 95 - 40.4 rounds to 55 points, and so does Codex's 95 - 40.
    const known = both(reading(10, 40.4), reading(10, 40));
    assert.equal(vendorFor(pc(1), st("build-1"), known, now).vendor, "codex");
    assert.equal(vendorFor(pc(1), st("build-1"), both(reading(10, 40), reading(10, 40.4)), now).vendor, "claude");
});

test("a build with Codex not signed in runs on Claude", () => {
    assert.equal(vendorFor(pc(1), st("build-1"), { claude: reading(10, 50) }, now).vendor, "claude");
});

test("a spec-review on Codex after a Claude spec", () => {
    const steps = [done("spec", { vendor: "claude", cost: 0.5 }), st("spec-review")];
    const pick = vendorFor(pc(1, steps), steps[1], both(reading(10, 40), reading(10, 40)), now);
    assert.equal(pick.vendor, "codex");
    assert.equal(pick.judged, "claude");
    assert.equal(pick.sameVendor, undefined);
});

test("a review after Codex-heavy builds runs on Claude", () => {
    const steps = [done("spec", { vendor: "claude", cost: 0.2 }), done("build-1", { vendor: "codex", cost: 2 }), done("build-2", { vendor: "codex", cost: 1 }), st("review")];
    const pick = vendorFor(pc(1, steps), steps[3], both(reading(10, 40), reading(10, 40)), now);
    assert.equal(pick.vendor, "claude");
    assert.equal(pick.judged, "codex");
});

test("the judged vendor is the one with the most List $, not the most steps", () => {
    const steps = [done("build-1", { vendor: "claude", cost: 3 }), done("build-2", { vendor: "codex", cost: 1 }), done("build-3", { vendor: "codex", cost: 1 }), st("review")];
    assert.equal(vendorFor(pc(1, steps), steps[3], both(reading(10, 40), reading(10, 40)), now).judged, "claude");
});

test("Review: same keeps a review on the vendor that did the work", () => {
    const steps = [done("build-1", { vendor: "codex", cost: 2 }), st("review")];
    const body = `${BODY}\n**Review:** same`;
    const pick = vendorFor(pc(1, steps, body), steps[1], both(reading(10, 40), reading(10, 40)), now);
    assert.equal(pick.vendor, "codex");
    assert.equal(pick.sameVendor, undefined);
});

test("a review waits five hours for the other vendor, then runs on the judged vendor with sameVendor at seven", () => {
    const steps = [done("build-1", { vendor: "claude", cost: 2 }), st("review")];
    const known = both(reading(10, 40), reading(80, 10));
    const at = (hours) => new Date(now.getTime() - hours * 3600_000).toISOString();
    const five = vendorFor(pc(1, steps), { ...steps[1], meta: { ...steps[1].meta, crossSince: at(5) } }, known, now);
    assert.equal(five.wait, true);
    assert.equal(five.vendor, "codex");
    assert.equal(five.crossSince, at(5));
    assert.equal(five.until.getTime(), new Date(now.getTime() + 3600_000).getTime());
    const seven = vendorFor(pc(1, steps), { ...steps[1], meta: { ...steps[1].meta, crossSince: at(7) } }, known, now);
    assert.equal(seven.wait, undefined);
    assert.deepEqual([seven.vendor, seven.sameVendor, seven.judged], ["claude", true, "claude"]);
});

test("the first wait for the other vendor stamps the time it started", () => {
    const steps = [done("build-1", { vendor: "claude", cost: 2 }), st("review")];
    const pick = vendorFor(pc(1, steps), steps[1], both(reading(10, 40), reading(80, 10)), now);
    assert.equal(pick.wait, true);
    assert.equal(pick.crossSince, now.toISOString());
    assert.equal(pick.until.getTime(), now.getTime() + 3600_000);
});

test("with Codex not signed in, a review runs on Claude at once, with sameVendor", () => {
    const steps = [done("build-1", { vendor: "claude", cost: 2 }), st("review")];
    const pick = vendorFor(pc(1, steps), steps[1], { claude: reading(10, 40) }, now);
    assert.deepEqual([pick.vendor, pick.sameVendor, pick.judged], ["claude", true, "claude"]);
});

test("a piece's Vendor line pins its builds but not its review", () => {
    const body = `${BODY}\n**Vendor:** codex`;
    const known = both(reading(10, 40), reading(10, 40));
    assert.equal(vendorFor(pc(1, [], body), st("build-2"), known, now).vendor, "codex");
    const steps = [done("spec", { vendor: "claude", cost: 0.2 }), done("build-1", { vendor: "codex", cost: 1 }), st("review")];
    assert.equal(vendorFor(pc(1, steps, body), steps[2], known, now).vendor, "claude");
});

test("a Vendor line pinned to a vendor with Codex unsigned in falls back to Claude", () => {
    const body = `${BODY}\n**Vendor:** codex`;
    assert.equal(vendorFor(pc(1, [], body), st("build-2"), { claude: reading(10, 40) }, now).vendor, "claude");
});

test("a step pinned with /relay vendor runs there; pinned to a full vendor it waits for it", () => {
    const known = both(reading(10, 60), reading(80, 10));
    assert.equal(vendorFor(pc(1), st("build-1", { pinned: true, vendor: "claude" }), known, now).vendor, "claude");
    const waits = vendorFor(pc(1), st("build-1", { pinned: true, vendor: "codex" }), known, now);
    assert.equal(waits.wait, true);
    assert.equal(waits.vendor, "codex");
});

test("/relay vendor pins a step to a vendor, and auto unpins it", () => {
    assert.deepEqual(parseCommand("/relay vendor build-2 codex"), { name: "vendor", args: ["build-2", "codex"] });
    const pinned = applyVendor({ id: "build-2", model: "sonnet" }, "codex");
    assert.deepEqual(pinned, { meta: { id: "build-2", model: "sonnet", vendor: "codex", pinned: true }, board: "codex" });
    const unpinned = applyVendor(pinned.meta, "auto");
    assert.deepEqual(unpinned, { meta: { id: "build-2", model: "sonnet" }, board: "" });
    assert.equal(applyVendor({ id: "build-2" }, "gemini"), null);
});

test("a twin and its pick run on the spec's vendor, even where the other has more room", () => {
    const steps = [done("spec", { vendor: "codex", cost: 1 }), st("spec-twin"), st("spec-pick")];
    const known = both(reading(10, 10), reading(10, 60));
    assert.equal(vendorFor(pc(1, steps), steps[1], known, now).vendor, "codex");
    assert.equal(vendorFor(pc(1, steps), steps[2], known, now).vendor, "codex");
});

test("a whole step runs against its 50% stop: Claude at 60% waits, and Codex at 30% takes it", () => {
    const whole = st("whole", { model: "opus", effort: "medium" });
    const waits = vendorFor(pc(1), whole, { claude: reading(60, 10) }, now);
    assert.equal(waits.wait, true);
    assert.equal(waits.until.getTime(), now.getTime() + 3600_000);
    assert.equal(vendorFor(pc(1), whole, both(reading(60, 10), reading(30, 10)), now).vendor, "codex");
    assert.equal(vendorFor(pc(1), st("build-1"), { claude: reading(60, 10) }, now).vendor, "claude");
});

test("with Codex not signed in, every step runs on Claude, cross-reviews included", () => {
    const known = { claude: reading(10, 40) };
    const steps = [done("spec", { vendor: "claude", cost: 1 }), done("build-1", { vendor: "claude", cost: 1 }), st("spec-review")];
    for (const s of [st("spec"), st("build-1"), st("play"), st("whole", {}), steps[2]]) assert.equal(vendorFor(pc(1, steps), s, known, now).vendor, "claude", s.meta.id);
});

test("a step whose only vendor has no room waits until that vendor's verdict lifts", () => {
    const pick = vendorFor(pc(1), st("build-1"), { claude: reading(80, 10) }, now);
    assert.equal(pick.wait, true);
    assert.equal(pick.until.getTime(), now.getTime() + 3600_000);
    assert.match(pick.why, /5-hour usage 80%/);
});

test("the walk: an older piece's spec waiting on Claude's window doesn't stop a younger build on Codex", () => {
    const older = pc(1);
    const younger = pc(2);
    const work = [
        { piece: older, action: "step", step: st("spec") },
        { piece: younger, action: "step", step: st("build-1") },
    ];
    const { go, waiting } = walk(work, both(reading(80, 10), reading(10, 10)), now);
    assert.equal(go.piece.number, 2);
    assert.equal(go.pick.vendor, "codex");
    assert.equal(waiting.length, 1);
    assert.equal(waiting[0].piece.number, 1);
});

test("on Claude alone at 60%, an older whole step (50% stop) waits while a younger build (75% stop) runs", () => {
    const known = { claude: reading(60, 10) };
    const work = [
        { piece: pc(1), action: "step", step: st("whole", { model: "opus", effort: "medium" }) },
        { piece: pc(2), action: "step", step: st("build-1") },
    ];
    const { go, waiting } = walk(work, known, now);
    assert.equal(go.piece.number, 2);
    assert.equal(go.pick.vendor, "claude");
    assert.equal(waiting[0].piece.number, 1);
});

test("the walk runs a start or a plan at once, ahead of a step that waits", () => {
    const work = [
        { piece: pc(1), action: "step", step: st("build-1") },
        { piece: pc(2), action: "start" },
    ];
    const { go } = walk(work, { claude: reading(80, 10) }, now);
    assert.equal(go.action, "start");
    assert.equal(go.piece.number, 2);
});

test("an After line still holds a piece, and readyWork says nothing of it until it merges", () => {
    const after = (merged) => pc(3, [], BODY, { after: [{ number: 31, merged }] });
    assert.deepEqual(readyWork([after(false)], now), []);
    assert.equal(holdReason(after(false)), "after #31, not merged yet");
    assert.deepEqual(
        readyWork([after(true)], now).map((w) => w.action),
        ["start"],
    );
});

test("readyWork gives every piece's next action, oldest first", () => {
    assert.deepEqual(
        readyWork([pc(9), pc(2)], now).map((w) => w.piece.number),
        [2, 9],
    );
});

test("with both vendors over their lines, the walk stops with the earliest until", () => {
    const known = both(reading(80, 10, new Date(now.getTime() + 3 * 3600_000)), reading(80, 10, new Date(now.getTime() + 3600_000)));
    const work = [
        { piece: pc(1), action: "step", step: st("spec") },
        { piece: pc(2), action: "step", step: st("build-1") },
    ];
    const { go, waiting } = walk(work, known, now);
    assert.equal(go, null);
    assert.equal(waiting.length, 2);
    assert.equal(stopUntil(waiting).getTime(), now.getTime() + 3600_000);
    assert.match(verdictsLine(known, now), /^claude 5-hour usage 80% ≥ 75%.*; codex 5-hour usage 80%/);
});

test("the run log gives both vendors' windows, each week beside its day's share, and says why a vendor isn't read", () => {
    const line = windowsLine({ claude: reading(55, 60) }, now, { claude: { signedIn: true }, codex: { signedIn: false } });
    assert.equal(line, "claude: 5-hour 55%, week 60% of the 95.0% day 7 allows; codex: not read (not signed in)");
});

test("readings leaves out a vendor that isn't signed in or can't be read", async () => {
    const got = await readings({
        claude: { signedIn: true, usage: async () => reading(10, 20) },
        codex: { signedIn: false },
        broken: { signedIn: true, usage: async () => Promise.reject(new Error("no route")) },
    });
    assert.deepEqual(Object.keys(got), ["claude"]);
    assert.equal(got.claude.session, 10);
});

test("stepsTable has a Vendor column, and shows the model that ran", () => {
    const table = stepsTable([done("build-1", { model: "sonnet", effort: "high", vendor: "codex", ran: { model: "gpt-6.2-sol", effort: "high" }, points: 5, cost: 0.5 })]);
    assert.match(table.split("\n")[0], /\| Vendor \| Model \| Effort \|/);
    assert.match(table.split("\n")[2], /\| codex \| gpt-6\.2-sol \| high \|/);
});

test("a Vendor line naming neither vendor holds the piece, and naming one doesn't", () => {
    assert.equal(holdReason(pc(1, [], `${BODY}\n**Vendor:** gemini`)), "the Vendor line names neither claude nor codex");
    assert.equal(holdReason(pc(1, [], `${BODY}\n**Vendor:** codex`)), null);
    assert.equal(namedVendor("Codex, for the live check"), "codex");
});
