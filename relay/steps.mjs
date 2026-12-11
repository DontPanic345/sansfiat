// A piece and its steps, as the crew reads them: the fields of a piece's body, each step's
// `<!-- relay {...} -->` block, the order steps run in, what the crew does next, and what a
// finished session's result.json does to its step. Pure logic, covered by relay.test.mjs.

import { MARKS } from "./usage-hook.mjs";
import { OWNER, BOT, GH_REPO } from "./base.mjs";
import { SESSION_STOP, WHOLE_STOP, dollars } from "./pace.mjs";
import { VENDORS } from "./vendors/index.mjs";

const MAX_ATTEMPTS = 2;

// The crew's safety net, not a budget: a session runs as long as its work takes, up to a 5-hour
// usage window. Prompts name no time; a step starts only in a job with this much left.
export const SESSION_TIMEOUT_MS = Number(process.env.RELAY_SESSION_MIN ?? 300) * 60_000;

export const MODELS = ["haiku", "sonnet", "opus"];

// The models a piece's line, steps.json or `/relay model` may name: the ladder's, or a vendor's own.
export const LINE_MODELS = [...MODELS, ...Object.values(VENDORS).flatMap((v) => v.own ?? [])];

export const EFFORTS = ["low", "medium", "high"];

// How firmly a step keeps to its model's vendor: `only` waits for it, `prefer` waits up to six hours
// before it runs elsewhere, `any` runs on the vendor with the most room.
export const HOLDS = ["only", "prefer", "any"];

// A build step's part in its piece's shape (prompts/spec.md).
export const PARTS = ["ford", "easel", "canvas", "clay", "kiln", "glaze", "magnum"];// The steps that judge, which never run at low effort.

const JUDGES = ["spec-review", "review"];

// How long a retro waits for the owner's notes.
export const RETRO_WAIT_MS = 72 * 3600_000;

// The `<!-- relay {...} -->` block in a step issue's body.
const META = /<!-- relay (\{.*?\}) -->/s;

export const readMeta = (body) => {
    const m = META.exec(body ?? "");
    return m ? JSON.parse(m[1]) : null;
};

export const writeMeta = (body, meta) => {
    // A summary holding "-->" would end the comment early, so it's escaped (still valid JSON).
    const block = `<!-- relay ${JSON.stringify(meta).replaceAll("-->", "--\\u003e")} -->`;
    return META.test(body ?? "") ? body.replace(META, () => block) : `${(body ?? "").trimEnd()}\n\n${block}\n`;
};

// A `**Name:** value` field in a piece's body (bold, list marker and colon placement vary), or
// null. A hard-wrapped value carries on to a blank line, a list item or the next field.
export const pieceField = (body, name) => {
    const lines = (body ?? "").split(/\r?\n/);
    const start = new RegExp(`^[\\s>*-]*${name}[*\\s]*:[*\\s]*(.+)$`, "i");
    const i = lines.findIndex((l) => start.test(l));
    if (i < 0) return null;
    const value = [start.exec(lines[i])[1]];
    for (const l of lines.slice(i + 1)) {
        if (!l.trim() || /^\s*([-*>#]|\d+\.)\s/.test(l) || /^\s*\*\*[^*]+:/.test(l)) break;
        value.push(l.trim());
    }
    return value.join(" ").trim();
};

// `sonnet high, 9 points …: why` or `sol high only: why`: a model, effort, the hold when the word
// after the effort names one, and why; or null.
export const readChoice = (line) => {
    const words = (line ?? "")
        .toLowerCase()
        .split(/[\s,;:()]+/)
        .map((w) => w.replace(/^[*_`'"]+|[.*_`'"!?]+$/g, ""))
        .filter(Boolean);
    const model = words.find((w) => LINE_MODELS.includes(w));
    const at = words.findIndex((w) => EFFORTS.includes(w));
    if (!model || at < 0) return null;
    const hold = HOLDS.includes(words[at + 1]) ? words[at + 1] : null;
    return { model, effort: words[at], ...(hold && { hold }), why: line };
};

export const specChoice = (body) => readChoice(pieceField(body, "Spec"));

export const specReviewChoice = (body) => readChoice(pieceField(body, "Spec-review"));

// A benchmark (a `Base:` line) whose `Spec-review:` or `Review:` line says `none` runs without that
// step: the benchmark's grader judges its builds. Any other piece keeps both.
export const drops = (body, field) => Boolean(pieceField(body, "Base")) && /^\s*none\b/i.test(pieceField(body, field) ?? "");

// `**QA:** opus high`: the QA step's model, at medium unless the line names an effort. An older
// piece's `**Play:**` line stands in for it. A piece with neither line gets QA on Opus medium;
// `none` skips it.
const COUNTS = { one: 1, two: 2, three: 3, four: 4, five: 5 };

export const QA_DEFAULT = { model: "opus", effort: "medium", seeds: 1, why: "The piece names no QA line, so the default: every owner line gets a verdict before the review." };

export const qaChoice = (body) => {
    const line = pieceField(body, "QA") ?? pieceField(body, "Play");
    if (line == null) return QA_DEFAULT;
    const words = line.toLowerCase().split(/[^a-z0-9]+/).filter(Boolean);
    const model = words.find((w) => MODELS.includes(w));
    if (!model || words[0] === "none") return null;
    const i = words.findIndex((w) => /^seeds?$/.test(w));
    const seeds = i > 0 ? Number(words[i - 1]) || COUNTS[words[i - 1]] || 1 : 1;
    return { model, effort: words.find((w) => EFFORTS.includes(w)) ?? "medium", seeds, why: line };
};

// A list field's items, word for word, wrapped lines joined: the field's own line when it holds
// text, then each `-`, `*` or numbered item up to the next field, heading or rule.
export const listField = (body, name) => {
    const rows = (body ?? "").split(/\r?\n/);
    const head = new RegExp(`^[\\s>*-]*${name}[*\\s]*:[*\\s]*(.*)$`, "i");
    const at = rows.findIndex((l) => head.test(l));
    if (at < 0) return [];
    const items = [];
    const inline = head.exec(rows[at])[1].trim();
    if (inline) items.push(inline);
    let open = Boolean(inline);
    for (const l of rows.slice(at + 1)) {
        if (/^\s*\*\*[^*]+:/.test(l) || /^\s*#/.test(l) || /^\s*---\s*$/.test(l)) break;
        const item = /^\s*(?:[-*]|\d+\.)\s+(.*)$/.exec(l);
        if (item) {
            items.push(item[1].replace(/^\[[ xX]\]\s+/, "").trim());
            open = true;
        } else if (!l.trim()) open = false;
        else if (open) items[items.length - 1] += ` ${l.trim()}`;
    }
    return items;
};

// The owner's lines, word for word: the Goal, each Decided item (`D1` on) and each Acceptance
// Criteria item (`AC1` on). Each one gets a verdict from QA and from the review, and the crew
// merges only when every one is met.
export const ownerLines = (body) => {
    const goal = pieceField(body, "Goal");
    return [
        ...(goal ? [{ id: "Goal", text: goal }] : []),
        ...listField(body, "Decided").map((text, i) => ({ id: `D${i + 1}`, text })),
        ...listField(body, "Acceptance criteria").map((text, i) => ({ id: `AC${i + 1}`, text })),
    ];
};

// The verdicts a QA step or a review gives an owner line.
export const VERDICT_WORDS = ["met", "partly", "unmet", "untestable"];

// Words that say a line was put off. A line whose verdict or evidence says one is unmet,
// whatever its verdict reads.
export const DEFERRED = /\b(next (tuning )?pass|not done|deferred|defer|later pass|follow[- ]?up|missed|out of time|no time|not shown|todo|not yet)\b/i;

// A step's `checks` against the owner's lines: the error, or null when every line has a verdict.
export const checksError = (lines, checks) => {
    if (!lines.length) return null;
    if (!Array.isArray(checks)) return "result.json has no `checks`: give every owner line a verdict";
    for (const l of lines) {
        const c = checks.find((x) => x?.id === l.id);
        if (!c) return `\`checks\` has no verdict for ${l.id}`;
        if (!VERDICT_WORDS.includes(c.verdict)) return `${l.id}: verdict must be one of ${VERDICT_WORDS.join(", ")}`;
        if (!String(c.evidence ?? "").trim()) return `${l.id}: a verdict needs its evidence (a file and a turn, or a command and what it printed)`;
    }
    return null;
};

// Whether a line's check reads as met: its verdict says met and nothing in it says it was put off.
export const isMet = (c) => c?.verdict === "met" && !DEFERRED.test(`${c.evidence ?? ""} ${c.note ?? ""}`);

// Why the crew won't merge on a review's `merge: true`, or null when it may. Every owner line must be
// met in the review's checks. A line QA found short of met is met only with the commit that fixed
// it (`fixed`), and `landed(sha)` says whether that commit is on the branch after QA's.
export const mergeRefusal = (lines, review, qa = null, landed = () => true) => {
    if (!lines.length) return null;
    const missing = checksError(lines, review?.checks);
    if (missing) return missing;
    const short = [];
    for (const l of lines) {
        const c = review.checks.find((x) => x.id === l.id);
        if (!isMet(c)) {
            short.push(`${l.id} is ${c.verdict === "met" ? "met but put off" : c.verdict}`);
            continue;
        }
        const found = (qa ?? []).find((x) => x?.id === l.id);
        if (found && !isMet(found) && !(c.fixed && landed(c.fixed))) short.push(`${l.id} was ${found.verdict} in QA and no fix after QA is named`);
    }
    return short.length ? `not every owner line is met: ${short.join("; ")}` : null;
};

// `**Whole:** opus medium`: one session does the whole piece, on this model and effort.
export const wholeChoice = (body) => readChoice(pieceField(body, "Whole"));

// `**Ask:** astra high only` on a benchmark: one session does the one job the piece's body asks,
// such as drafting a grader's rubric, on this model and effort, commits what it writes, and the
// piece ends; null otherwise.
export const askChoice = (body) => (pieceField(body, "Base") ? readChoice(pieceField(body, "Ask")) : null);

// `**After:** #31, #32`: the pieces this one waits to see merged.
export const afterOf = (body) => [...(pieceField(body, "After") ?? "").matchAll(/#(\d+)/g)].map((m) => Number(m[1]));

// Every check on a commit finished and none failed. No checks at all isn't green.
export const checksGreen = (runs) =>
    runs.length > 0 && runs.every((c) => c.status === "completed" && ["success", "neutral", "skipped"].includes(c.conclusion));

// The `docs/design/` files a piece's body names.
export const designPaths = (body) => [...new Set((body ?? "").match(/docs\/design\/[\w./-]+\.md/g) ?? [])];

// A retro's steps, in order: the play check, the three angles that don't need the owner's
// play, the wait for the owner's notes (the crew's, no session), the game and players angles,
// the retro and the proposal.
export const RETRO_STEPS = [
    { id: "check", title: "The milestone play check", model: "sonnet", effort: "medium", why: "Plays main across the retro maps, as a play step does." },
    { id: "ladder", title: "The ladder angle", model: "opus", effort: "medium", why: "Reads every step's cost against the ladder." },
    { id: "architecture", title: "The architecture angle", model: "opus", effort: "medium", why: "Reads the code's shape against docs/architecture.md." },
    { id: "relay", title: "The relay angle", model: "opus", effort: "medium", why: "Reads the crew, the prompts and the transcripts." },
    { id: "wait", title: "The owner's notes", model: "none", effort: "none", why: "Up to 72 hours for the owner's notes, or `/relay retro go`." },
    { id: "game", title: "The game and players angles", model: "opus", effort: "medium", why: "Reads the owner's notes; one session, two files." },
    { id: "retro", title: "The retro", model: "opus", effort: "medium", why: "Reads the angles and writes the retro." },
    { id: "proposal", title: "The next proposal", model: "opus", effort: "medium", why: "Writes the next milestone's proposals from the retro." },
];

const RETRO_IDS = RETRO_STEPS.map((s) => s.id);

// Steps run spec, spec-review, build-1 … build-N, qa, review; a retro's run in RETRO_STEPS.
// A whole piece has the one step, `whole`.
export const stepRank = (id) => {
    if (RETRO_IDS.includes(id)) return 2000 + RETRO_IDS.indexOf(id);
    if (id === "spec" || id === "whole" || id === "ask") return 0;
    if (id === "spec-twin") return 0.25;
    if (id === "spec-pick") return 0.5;
    if (id === "spec-review") return 1;
    if (id === "qa" || id === "play") return 999;
    if (id === "review") return 1000;
    const m = /^build-(\d+)$/.exec(id);
    return m ? 1 + Number(m[1]) : 500;
};

export const stepKind = (id) => {
    if (id === "wait") return "wait";
    if (RETRO_IDS.includes(id)) return "retro";
    if (id === "spec-pick") return "pick";
    if (id === "spec-twin") return "spec";
    // A piece started before QA may still hold a play step: it runs as QA does.
    if (id === "play") return "qa";
    return ["spec", "spec-review", "qa", "review", "whole", "ask"].includes(id) ? id : "build";
};

// The steps whose `result.json` carries the merge verdict the crew acts on.
export const VERDICTS = ["review"];

// How long a step's session may run, and the 5-hour usage it may start at.
export const capOf = () => SESSION_TIMEOUT_MS;

export const stopOf = (id) => (stepKind(id) === "whole" ? WHOLE_STOP : SESSION_STOP);

export const sortSteps = (steps) => [...steps].sort((a, b) => stepRank(a.meta.id) - stepRank(b.meta.id));

export const branchOf = (piece) => `relay/${piece.number}`;

// `**Spec:** from #612` on a benchmark: the piece builds the spec that benchmark arm #612 wrote,
// from that arm's branch, and runs no spec of its own; null otherwise.
export const specFrom = (body) => {
    if (!pieceField(body, "Base")) return null;
    const m = /^\s*from\s+#(\d+)\b/i.exec(pieceField(body, "Spec") ?? "");
    return m ? Number(m[1]) : null;
};

export const specDir = (piece) => `relay/specs/${specFrom(piece?.body) ?? piece.number}`;

// `**Twin:** opus medium: why`: the spec runs twice from the same commit, on the Spec line's model
// and effort and on the twin's, each on its own branch, and a pick on Opus medium lands one
// version, or parts of both, on the piece's branch. `-a` and `-b` are all the pick sees.
export const twinChoice = (body) => readChoice(pieceField(body, "Twin"));

export const pairBranches = (piece) => [`${branchOf(piece)}-spec-a`, `${branchOf(piece)}-spec-b`];

export const sideOf = (branch) => (branch.endsWith("-a") ? "A" : "B");

// The twinned spec, its twin and its pick, or null for a piece with no twin.
export const pairSteps = (steps) => {
    const find = (want) => steps.find((s) => s.meta.id === want);
    const twin = find("spec-twin");
    if (!twin) return null;
    return { ladder: find("spec"), twin, pick: find("spec-pick") };
};

// What the pick's `chose` (A, B or both) means: which run won, and how much of each landed.
export const pickOutcome = (pair, chose) => {
    if (chose === "both") return { chose: "both", ladder: "part", twin: "part" };
    if (chose !== "A" && chose !== "B") return null;
    const ladder = sideOf(pair.ladder.meta.branch) === chose;
    return { chose: ladder ? "ladder" : "twin", ladder: ladder ? "all" : "none", twin: ladder ? "none" : "all" };
};

// The pick's verdict as the retro reads it, A and B turned back into the runs: which it chose,
// whether each was good enough on its own, and how much the stronger one's extras matter.
export const pickVerdict = (pair, result) => {
    const verdict = {};
    const chose = pickOutcome(pair, result.chose)?.chose;
    if (chose) verdict.chose = chose;
    const good = result.good ?? {};
    const of = (s) => good[sideOf(s.meta.branch)];
    if (of(pair.ladder) != null || of(pair.twin) != null) verdict.good = { ladder: of(pair.ladder), twin: of(pair.twin) };
    if (result.extras != null) verdict.extras = result.extras;
    return verdict;
};

// The spec step, followed by its twin and its pick when the piece names a twin. `coin` puts the
// spec on `-a` or `-b`.
export const specSteps = (piece, spec, coin = Math.random) => {
    const twin = twinChoice(piece.body);
    if (!twin) return [spec];
    const [a, b] = pairBranches(piece);
    const [mine, its] = coin() < 0.5 ? [a, b] : [b, a];
    return [
        { ...spec, branch: mine },
        { ...spec, id: "spec-twin", title: `${spec.title} (twin)`, model: twin.model, effort: twin.effort, hold: twin.hold, of: "spec", branch: its, why: `The twin of spec: ${twin.why}` },
        { id: "spec-pick", title: "Pick between the spec's two versions", model: "opus", effort: "medium", of: "spec", why: "Compares the two versions blind and lands one, or parts of both." },
    ];
};

// steps.json's steps as the crew makes them: the QA step goes in before the review.
export const planSteps = (steps, qa) => {
    if (!qa) return steps;
    return [...steps.slice(0, -1), { id: "qa", title: "QA the branch against the owner's lines", model: qa.model, effort: qa.effort, why: `The piece's QA line: ${qa.why}` }, steps.at(-1)];
};

// `M4` → `m4`, from the milestone's title; null without one.
export const milestoneTag = (milestone) => {
    const m = /^M(\d+)\b/i.exec(milestone?.title ?? "");
    return m ? `m${m[1]}` : null;
};

export const retroDir = (piece) => `relay/retro/${milestoneTag(piece.milestone) ?? piece.number}`;

export const isRetro = (piece) => (piece.labels ?? []).includes("kind:retro");

export const isFixes = (piece) => (piece.labels ?? []).includes("relay:fixes");

// The steps the spec wrote to `relay/specs/<n>/steps.json`, as spec-review left them,
// checked. Returns { steps } or { error }. A whole step that hands on may leave no builds
// (`builds` 0): the review alone.
export const checkSteps = (text, builds = 1) => {
    let steps;
    try {
        steps = JSON.parse(text);
    } catch (e) {
        return { error: `steps.json isn't JSON: ${e.message}` };
    }
    const ids = Array.isArray(steps) ? steps.map((s) => s?.id) : [];
    if (ids.at(-1) !== "review" || ids.length < builds + 1) {
        return { error: "steps.json must list the build steps, then `review`" };
    }
    for (const [i, s] of steps.slice(0, -1).entries()) {
        if (s.id !== `build-${i + 1}`) return { error: `build step ${i + 1} in steps.json must be \`build-${i + 1}\`, not \`${s.id}\`` };
    }
    for (const s of steps) {
        if (!LINE_MODELS.includes(s.model)) return { error: `${s.id}: model must be one of ${LINE_MODELS.join(", ")}` };
        if (!EFFORTS.includes(s.effort)) return { error: `${s.id}: effort must be one of ${EFFORTS.join(", ")}` };
        if (s.hold != null && !HOLDS.includes(s.hold)) return { error: `${s.id}: hold must be one of ${HOLDS.join(", ")}` };
        if (s.id !== "review" && (!Number.isInteger(s.points) || s.points < 0 || s.points > 12)) return { error: `${s.id}: points must be a whole number from 0 to 12` };
        if (JUDGES.includes(s.id) && s.effort === "low") return { error: `${s.id}: a step that judges never runs at low effort` };
        if (s.id !== "review" && !PARTS.includes(s.part)) return { error: `${s.id}: part must be one of ${PARTS.join(", ")}` };
        if (!s.title) return { error: `${s.id}: no title` };
        if (!s.why) return { error: `${s.id}: no why for its model and effort` };
    }
    return { steps };
};

// A finished step's result as the crew takes it. A review is done only with its merge verdict. A
// whole step is done only by handing on to the steps its steps.json lists, which end in the review:
// it gives no verdict. `stepsError` is why that steps.json can't be read, or null. A QA step and a
// review are done only with a verdict on every one of `lines`, the owner's.
export const checkDone = (kind, result, stepsError, lines = []) => {
    if (result?.status !== "done") return { result, handed: false };
    if (kind === "whole") {
        if (!stepsError) return { result, handed: true };
        return { result: { status: "pending", note: `You reported done, but a whole step hands on to the review, and steps.json can't be read: ${stepsError}.` }, handed: false };
    }
    if (VERDICTS.includes(kind) && typeof result.merge !== "boolean") {
        return { result: { status: "pending", note: 'You reported done without `merge`: result.json needs `"merge": true` or `false`.' }, handed: false };
    }
    if (["qa", ...VERDICTS].includes(kind)) {
        const error = checksError(lines, result.checks);
        if (error) return { result: { status: "pending", note: `You reported done, but ${error}.` }, handed: false };
    }
    return { result, handed: false };
};

// The open pieces a fixes piece or a retro waits for: its milestone's others that aren't paused,
// the fixes piece too for a retro.
export const waitsFor = (pieces, piece) =>
    pieces
        .filter((p) => p !== piece && !isRetro(p) && (isRetro(piece) || !isFixes(p)) && p.milestone?.number === piece.milestone?.number && !p.labels.includes("relay:paused"))
        .map((p) => p.number);

// A retro issue's body.
export const retroBody = (milestone) => {
    const m = milestoneTag(milestone);
    const next = `m${Number(m.slice(1)) + 1}`;
    return [
        `**Goal:** ${milestone.title} read back from five angles in four sessions, the retro written from them, and ${next.toUpperCase()} proposed, for the owner to correct in the proposal PR.`,
        "",
        `The angles write \`relay/retro/${m}/\`: \`play.md\` (the check), \`ladder.md\`, \`architecture.md\`, \`relay.md\`, \`owner.md\`, \`game.md\` and \`players.md\`. ` +
            `The retro is \`docs/proposals/${m}-retro.md\`, and the proposal \`docs/proposals/${next}.md\` and \`${next}-relay.md\`.`,
    ].join("\n");
};

// Why a piece can't run now, or null when it can.
export const holdReason = (piece) => {
    if (!piece.labels.includes("relay:ready")) return "not ready";
    // Anyone can open an issue, but only the owner's and the crew's words reach a session.
    if (piece.author !== OWNER && piece.author !== BOT) return "not opened by the owner";
    if (piece.labels.includes("relay:paused")) return "paused";
    if (!piece.milestone) return "no milestone";
    if (piece.labels.includes("waiting")) return "waiting on the owner";
    const unmerged = (piece.after ?? []).filter((a) => !a.merged).map((a) => `#${a.number}`);
    if (unmerged.length) return `after ${unmerged.join(", ")}, not merged yet`;
    if (piece.before?.length) return `after the milestone's other pieces (${piece.before.map((n) => `#${n}`).join(", ")})`;
    if (piece.steps.length === 0 && !isRetro(piece) && !wholeChoice(piece.body) && !askChoice(piece.body)) {
        if (specFrom(piece.body)) return null;
        if (!specChoice(piece.body)) return "the body has no `Spec:` model and effort";
        if (!specReviewChoice(piece.body) && !drops(piece.body, "Spec-review")) return "the body has no `Spec-review:` model and effort";
    }
    return null;
};

// Whether a retro's wait is over: the owner's notes or `/relay retro go` came, or 72 hours
// passed since the step before it closed.
export const waitOver = (steps, wait, now) => {
    if (wait.meta.notes || wait.meta.go) return true;
    const before = sortSteps(steps).filter((s) => stepRank(s.meta.id) < stepRank("wait")).at(-1);
    return Boolean(before?.closedAt) && now - new Date(before.closedAt) >= RETRO_WAIT_MS;
};

// What the crew does next for one piece: "start" (it has no steps yet), "step" (run
// `step`), "plan" (the spec or spec-review is done and the next steps aren't made), "waited"
// (a retro's wait is over), or null.
export const pieceAction = (piece, now = new Date()) => {
    if (piece.steps.length === 0) return { action: "start" };
    const steps = sortSteps(piece.steps);
    const open = steps.find((s) => s.state === "open");
    if (open?.meta.id === "wait") return waitOver(steps, open, now) ? { action: "waited", step: open } : null;
    if (open) return open.meta.status === "blocked" ? null : { action: "step", step: open };
    if (steps.every((s) => ["spec", "spec-twin", "spec-pick", "spec-review"].includes(s.meta.id))) return { action: "plan" };
    // A whole step that handed on, whose steps aren't made yet.
    if (steps.length === 1 && steps[0].meta.id === "whole" && steps[0].meta.handed) return { action: "plan" };
    return null;
};

// The next piece and what to do with it, oldest first.
export const nextWork = (pieces, now = new Date()) => {
    for (const piece of [...pieces].sort((a, b) => a.number - b.number)) {
        if (holdReason(piece)) continue;
        const next = pieceAction(piece, now);
        if (next) return { piece, ...next };
    }
    return null;
};

// Every piece's next action, oldest first: the work the walk goes through (balance.mjs).
export const readyWork = (pieces, now = new Date()) =>
    [...pieces]
        .sort((a, b) => a.number - b.number)
        .flatMap((piece) => {
            if (holdReason(piece)) return [];
            const next = pieceAction(piece, now);
            return next ? [{ piece, ...next }] : [];
        });

// Markdown headings outside code fences move so the first sits at `level`, so quoted
// material nests under the prompt's own top-level sections.
export const atLevel = (md, level = 2) => {
    const first = /^(#{1,6})\s/m.exec(md);
    const by = first ? level - first[1].length : 0;
    let fenced = false;
    return md
        .split("\n")
        .map((line) => {
            if (/^\s*(```|~~~)/.test(line)) fenced = !fenced;
            const m = !fenced && /^(#{1,6})(\s.*)$/.exec(line);
            return m ? "#".repeat(Math.min(6, Math.max(1, m[1].length + by))) + m[2] : line;
        })
        .join("\n");
};

// A finished or stopped step's one-line status, at the top of its issue's body.
export const statusLine = (meta, outcome, note) => {
    const on = meta.ran ? ` on ${meta.vendor ?? "claude"} ${meta.ran.model} ${meta.ran.effort}` : "";
    const spent = `${dollars(meta.cost)}, ${Math.round(meta.minutes ?? 0)} minutes${on}`;
    if (outcome === "done") return `done, ${spent}`;
    if (outcome === "blocked") return `blocked: ${note}`;
    return `not finished (attempt ${meta.attempts} of ${MAX_ATTEMPTS}), ${spent}: ${note}`;
};

const STATUS = /^\*\*Status:\*\*.*$/m;

export const withStatus = (body, line) => (STATUS.test(body ?? "") ? body.replace(STATUS, () => `**Status:** ${line}`) : `**Status:** ${line}\n\n${body ?? ""}`);

// A step issue's body: its status, its capability and where that sends it (`route`, from
// balance.mjs's routeLine), why, and its links, which for a build include its brief. The vendor
// and model it ran on go in its status once it runs.
export const stepBody = (piece, s, { pr, route } = {}) => {
    const blob = `https://github.com/${GH_REPO}/blob/${branchOf(piece)}/${specDir(piece)}`;
    const at = `capability **${s.model} ${s.effort}**${route ? `, which ${route}` : ""}${s.points != null ? `, ${s.points} points` : ""}${s.part ? `, ${s.part}` : ""}`;
    const brief = stepKind(s.id) === "build" ? [`[the brief](${blob}/${s.id}.md)`] : [];
    const links = [`Piece #${piece.number}`, ...(pr ? [`PR #${pr}`] : []), `[spec.md](${blob}/spec.md)`, ...brief];
    return [`**Status:** ready`, `Step \`${s.id}\` at ${at}. ${s.why ?? ""}`.trim(), links.join(" · ")].join("\n\n");
};

// A step's body with its links into the piece's branch pointed at `ref`, which outlives the branch.
export const repointLinks = (body, piece, ref) => body.replaceAll(`/blob/${branchOf(piece)}/`, `/blob/${ref}/`);

// The steps table in a PR description replaced with `table`, or put under its "Closes" line.
// The description always opens with "Closes #<number>." so the merge closes the piece.
export const withTable = (body, table, number) => {
    const closing = new RegExp(`Closes #${number}\\b`);
    const lines = (closing.test(body ?? "") ? body : `Closes #${number}.\n\n${body ?? ""}`).split("\n");
    const start = lines.findIndex((l) => l.startsWith("| Step | State"));
    const end = lines.findIndex((l, i) => i > start && /at list price so far\.$/.test(l));
    if (start >= 0 && end >= 0) return [...lines.slice(0, start), table, ...lines.slice(end + 1)].join("\n");
    const closes = lines.findIndex((l) => closing.test(l));
    return [...lines.slice(0, closes + 1), "", table, "", ...lines.slice(closes + 1)].join("\n");
};

// How a session ended: what it wrote to result.json, or null when it wrote nothing usable.
export const readResult = (text) => {
    if (text == null) return null;
    try {
        const r = JSON.parse(text);
        if (!["done", "pending", "blocked"].includes(r.status)) return null;
        if (r.status === "blocked" && !r.blocker) return null;
        return r;
    } catch {
        return null;
    }
};

const clip = (text, n) => (text.length > n ? `${text.slice(0, n - 1)}…` : text);

// What a session's outcome does to its step's meta. Returns { meta, outcome }, where outcome
// is "done", "pending" or "blocked"; `why` says what blocked it.
// `said` is the session's last message, which stands in for a note it didn't write.
// Why a session that ended unfinished costs its step no attempt, or null: the usage limit ended it
// ("limit"), or it stopped itself as the hook told it to when the 5-hour window passed its last
// mark, or the crew stopped a session with no hook there (`stopped: "window"`): "window".
// Neither is the step's doing.
export const freeStop = ({ limited, exitOk, result, after, stopped = null }) => {
    if (limited) return "limit";
    if (stopped === "window") return "window";
    if (exitOk && result?.status === "pending" && (after?.session ?? 0) >= MARKS[1]) return "window";
    return null;
};

export const applyResult = (meta, result, exitOk, said = null) => {
    const next = { ...meta };
    // A session that crashed may not have read the reply, so the next one gets it again.
    if (exitOk) delete next.reply;
    const status = exitOk ? result?.status ?? "pending" : "pending";
    if (status === "done") {
        delete next.note;
        next.status = "done";
        if (result.summary) next.summary = result.summary;
        const decisions = (Array.isArray(result.decisions) ? result.decisions : []).filter((d) => d?.decision);
        if (decisions.length) next.decisions = decisions.map((d) => ({ decision: String(d.decision), why: String(d.why ?? "") }));
        return { meta: next, outcome: "done" };
    }
    if (status === "blocked") {
        next.status = "blocked";
        return { meta: next, outcome: "blocked", why: result.blocker };
    }
    next.attempts = (next.attempts ?? 0) + 1;
    const last = said?.trim() ? `The session ended without a result. Its last message: "${clip(said.trim(), 300)}"` : "The session ended without saying where it got to.";
    next.note = exitOk ? result?.note ?? last : "The session crashed, timed out or wrote no result.";
    if (next.attempts < MAX_ATTEMPTS) {
        next.status = "pending";
        return { meta: next, outcome: "pending" };
    }
    next.status = "blocked";
    return { meta: next, outcome: "blocked", why: `it ended ${next.attempts} times without finishing. Last: ${next.note}` };
};

// The steps table for `/relay status` and the PR description, with the piece's total cost.
export const stepsTable = (steps) => {
    const sorted = sortSteps(steps);
    const total = sorted.reduce((n, s) => n + (s.meta.cost ?? 0), 0);
    const num = (n, f = String) => (n != null ? f(n) : "");
    return [
        "| Step | State | Part | Vendor | Model | Effort | Points | Sessions | List $ | Minutes | 5-hour | Weekly |",
        "|---|---|---|---|---|---|---|---|---|---|---|---|",
        ...sorted.map((s) => {
            const m = s.meta;
            const landed = m.chose ? `, chose ${m.chose}` : m.picked ? `, ${m.picked} landed` : "";
            const state = s.state === "closed" ? (s.stateReason === "not_planned" ? "skipped" : `done${landed}`) : m.status ?? "pending";
            return `| #${s.number} ${m.id} | ${state} | ${m.part ?? ""} | ${m.vendor ?? ""} | ${m.ran?.model ?? m.model} | ${m.ran?.effort ?? m.effort} | ${num(m.points)} | ${m.sessions ?? m.attempts ?? 0} | ${num(m.cost, dollars)} | ${num(m.minutes, Math.round)} | ${num(m.fiveHour)} | ${num(m.weekly)} |`;
        }),
        "",
        `${dollars(total)} at list price so far.`,
    ].join("\n");
};
