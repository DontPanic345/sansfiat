// A benchmark piece: one rerun of an old piece, built from the commit its `**Base:**` line names
// instead of main, so build shapes, models and prompts can be compared on the same work. Its
// branch starts from `relay/<n>-base`, which is that commit with main's Relay on top, so its
// sessions follow today's prompts on the old game. Its PR goes against that branch, the crew
// never merges it and files none of its ideas; the grader records the head SHA it graded.
// `**Build:**` and `**Review:**` lines pin those steps' model, so an arm of a
// benchmark runs the models it names whatever the spec chose; `**Spec-review:** none` and
// `**Review:** none` drop those steps, and the piece ends at its last build or QA step.
// `**Build:** none` ends it after its spec; `**Spec:** from #<n>` builds arm #<n>'s spec from
// that arm's branch and runs no spec; `**Ask:**` runs one session that does what the body asks.
// Pure logic, covered by bench.test.mjs.

import { LINE_MODELS, EFFORTS, HOLDS, pieceField, drops, specFrom, askChoice } from "./steps.mjs";

// `**Base:** fe5fe53`: the commit a benchmark piece builds from, or null.
export const baseOf = (piece) => {
    const m = /^\s*`?([0-9a-f]{7,40})\b/i.exec(pieceField(piece?.body, "Base") ?? "");
    return m ? m[1].toLowerCase() : null;
};

// A benchmark's base branch; an arm that builds another arm's spec shares that arm's.
export const baseBranch = (piece) => `relay/${specFrom(piece?.body) ?? piece.number}-base`;

// The branch a benchmark arm's own branch starts from when it builds another arm's spec, or null.
export const specBranch = (piece) => {
    const from = specFrom(piece?.body);
    return from ? `relay/${from}` : null;
};

// What the piece's changes are measured against: its base branch, or main.
export const baseRef = (piece) => (baseOf(piece) ? `origin/${baseBranch(piece)}` : "origin/main");

// `sol only`, `sol medium only`, `opus medium: why`: a model, and the effort and hold when named;
// null when the line names no model. `same` names none.
export const pinChoice = (line) => {
    const words = (line ?? "")
        .toLowerCase()
        .split(/[\s,;:()]+/)
        .map((w) => w.replace(/^[*_`'"]+|[.*_`'"!?]+$/g, ""))
        .filter(Boolean);
    const model = words.find((w) => LINE_MODELS.includes(w));
    if (!model) return null;
    const effort = words.find((w) => EFFORTS.includes(w)) ?? null;
    const hold = words.find((w) => HOLDS.includes(w)) ?? "only";
    return { model, effort, hold, why: line.trim() };
};

const pin = (s, choice, line) => ({
    ...s,
    model: choice.model,
    effort: choice.effort ?? s.effort,
    hold: choice.hold,
    why: `${s.why ?? ""} The piece's ${line} line pins it: ${choice.why}`.trim(),
});

// The steps from steps.json with the piece's `Build` line on every build and its `Review` line on
// the review, or without the review when a benchmark drops it. A pin without an effort keeps the
// effort the spec chose.
export const pinSteps = (steps, body) => {
    const build = pinChoice(pieceField(body, "Build"));
    const review = pinChoice(pieceField(body, "Review"));
    return steps
        .filter((s) => !(s.id === "review" && drops(body, "Review")))
        .filter((s) => !(/^build-\d+$/.test(s.id) && drops(body, "Build")))
        .map((s) => {
            if (build && /^build-\d+$/.test(s.id)) return pin(s, build, "Build");
            if (review && s.id === "review") return pin(s, review, "Review");
            return s;
        });
};

// Whether a benchmark that drops its review is done once \`step\` is: every other step is closed.
export const benchDone = (piece, steps, step) =>
    Boolean(baseOf(piece)) &&
    drops(piece.body, "Review") &&
    steps.length > (specFrom(piece.body) || askChoice(piece.body) ? 0 : 1) &&
    steps.every((s) => s.state === "closed" || s.number === step.number);

// The top-level entries of `relay/` a base branch takes from main: everything but a piece's specs,
// the retro's files and the runs, which belong to the commit it builds on, and the benchmarks'
// graders, which no run may see.
const OWN = /^relay\/(specs|retro|runs|bench)$/;

export const fromMain = (entries) => entries.filter((p) => p && !OWN.test(p));

// What a benchmark session is told about where it stands.
export const baseNote = (piece) => {
    const sha = baseOf(piece);
    if (!sha) return null;
    const ref = baseRef(piece);
    return (
        `# A benchmark run\n\nThis piece reruns earlier work to compare how Relay builds it. It builds from \`${sha}\`, ` +
        `not main: \`${baseBranch(piece)}\` is that commit with main's Relay on top. Measure and compare against ` +
        `\`${ref}\` wherever your prompt says main, never merge \`origin/main\` in, and leave the game on main out of your ` +
        `reading. Its PR is against \`${baseBranch(piece)}\` and the crew never merges it: a fixed grader reads what the ` +
        `builds do in the game. Ideas and findings stay in your result: none is filed.`
    );
};
