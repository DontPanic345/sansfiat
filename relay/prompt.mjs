// A session's prompt: its step's prompt files first, then the piece, the spec, the brief and
// what the steps before it said, read from the piece's branch.

import fs from "node:fs";
import path from "node:path";
import { MARKS, USAGE_EVERY_MIN } from "./usage-hook.mjs";
import { REPO, readRepo } from "./base.mjs";
import { usageLine } from "./pace.mjs";
import { qaChoice, ownerLines, designPaths, RETRO_STEPS, stepKind, capOf, sortSteps, branchOf, specDir, pairBranches, sideOf, pairSteps, retroDir, atLevel, stepsTable } from "./steps.mjs";
import { ideaList } from "./ideas.mjs";
import { git } from "./git.mjs";
import { baseNote, baseRef } from "./bench.mjs";

// A finished step's summary and decisions, as later steps see them. The spec's and
// spec-review's decisions are in spec.md, so only their summaries come here.
export const soFar = (s) => {
    const own = !["spec", "spec-review"].includes(s.meta.id);
    const decided = (own ? s.meta.decisions ?? [] : []).map((d) => `\n  - Decided: ${d.decision}${d.why ? ` (${d.why})` : ""}`).join("");
    return `- **${s.meta.id}**: ${s.meta.summary}${decided}`;
};

// The `relay/prompts/` files each kind of step follows, besides `session.md`; a name with a
// slash is under `relay/`.
export const PROMPTS_FOR = {
    spec: ["spec"],
    "spec-review": ["spec-review", "spec"],
    build: ["build"],
    pick: ["pick"],
    // The retro's check plays main as the old play step did; a piece's QA step replaces it.
    play: ["play", "players/player", "players/judge"],
    qa: ["qa", "players/player", "players/judge"],
    review: ["review", "players/judge"],
    whole: ["whole"],
    retro: ["retro"],
};

// A step's prompt files: the retro's play check plays as a play step does.
export const promptsFor = (id) => (id === "check" ? [...PROMPTS_FOR.retro, ...PROMPTS_FOR.play] : PROMPTS_FOR[stepKind(id)]);

// The owner's lines as a checklist, word for word, for QA and the review.
export const linesList = (lines) => lines.map((l) => `- **${l.id}**: ${l.text}`).join("\n");

// A spec's section that plans play or QA, or null: the plan QA follows.
export const qaPlan = (spec) => {
    if (!spec) return null;
    const sections = spec.split(/^(?=#{2,3} )/m).filter((x) => /^#{2,3} .*\b(play|qa|proof|prove|check)/i.test(x));
    return sections.length ? sections.join("\n").trim() : null;
};

// QA's verdicts, as the review reads them.
export const verdictTable = (checks) =>
    ["| Line | QA's verdict | Evidence |", "|---|---|---|", ...(checks ?? []).map((c) => `| ${c.id} | ${c.verdict} | ${String(c.evidence ?? "").replaceAll("|", "\\|").replaceAll("\n", " ")} |`)].join("\n");

// `retro.md` as one retro step reads it: the shared sections and that step's own.
export const retroFor = (md, id) =>
    md
        .split(/^(?=## )/m)
        .filter((section) => {
            const step = /^## `([\w-]+)`/.exec(section)?.[1];
            return !step || step === id;
        })
        .join("");

export const promptPath = (name) => (name.includes("/") ? `relay/${name}.md` : `relay/prompts/${name}.md`);

// A session's whole prompt: its step first, then only the material that serves it, then
// the rules for its kind of step. Throws when a build step has no brief; the crew blocks
// the step on that.
// `files` holds `prompts` (name → text), `brief` and `spec` (null when missing), `design`
// (path → text, null for a named file that doesn't exist), `designFiles` (every path in
// docs/design/), `diffStat` (review only), `notes` (the retro's game step: the owner's notes,
// or null), `started` and `cap` (when the session started, and the minutes it may run), `usage`
// (the windows as the session starts, or null), `ideas` (the milestone's open ideas, or null) and
// `sides` (pick only: A's and B's diff stats against the piece's branch).
export const sessionPrompt = (piece, step, files) => {
    const kind = stepKind(step.meta.id);
    const retro = kind === "retro";
    // A twin is told it's the step it twins, so the two versions can't be told apart.
    const id = kind === "pick" ? step.meta.id : step.meta.of ?? step.meta.id;
    const where = retro ? `the milestone's retro files live in \`${retroDir(piece)}/\`` : `its spec lives in \`${specDir(piece)}/\``;
    const clock = files.started
        ? ` The session started at ${files.started}, and the crew stops it after ${files.cap} minutes: check the clock (\`date -u\`) before giving up on time.`
        : "";
    // A vendor with no hook hears its windows once; the crew stops it at the last mark.
    const used = !files.usage
        ? ""
        : files.vendor?.hook === false
          ? ` ${usageLine(files.usage)} as you start. No hook repeats them: the crew stops the session itself as the 5-hour window passes ${MARKS[1]}%, so commit and push as you go.`
          : ` ${usageLine(files.usage)} as you start, and a hook tells you both again every ${USAGE_EVERY_MIN} minutes and as the 5-hour window passes ${MARKS.join("% and ")}%.`;
    // A crossing step that fell back to the vendor that did the work says so, and the PR says so.
    const fell = files.sameVendor
        ? ` This ${kind === "review" ? "review" : "step"} ran on the same vendor as the work it judges, because the other was over its line for six hours or couldn't sign in: say so in your summary${kind === "review" ? " and in the PR's description" : ""}.`
        : "";
    const parts = [
        `You are a Relay session for Sans Fiat, in GitHub Actions with no other context: one cold session ` +
            `doing one step of ${retro ? "retro" : "piece"} #${piece.number}, "${piece.title}". You are on its branch, ` +
            `\`${step.meta.branch ?? branchOf(piece)}\`, and ${where}. This prompt holds how Relay works; the design and the code hold the rest.${clock}${used}${fell}`,
    ];
    if (kind === "build") {
        if (!files.brief) throw new Error(`${specDir(piece)}/${id}.md is missing`);
        parts.push(atLevel(files.brief.trim(), 1));
    } else if (kind === "pick") {
        const pair = pairSteps(piece.steps);
        const [a, b] = pairBranches(piece);
        parts.push(
            `# Your step: #${piece.number} ${step.meta.id}\n\nTwo sessions wrote this piece's spec from the same commit: version A on \`${a}\` and ` +
                `version B on \`${b}\`. Judge them, as the Pick step below says, and land the result on \`${branchOf(piece)}\`.`,
        );
        parts.push(atLevel(`# The piece both versions planned\n\n${piece.body.trim()}`));
        for (const s of [pair.ladder, pair.twin].sort((x, y) => sideOf(x.meta.branch).localeCompare(sideOf(y.meta.branch)))) {
            const side = sideOf(s.meta.branch);
            const decided = (s.meta.decisions ?? []).map((d) => `\n- Decided: ${d.decision}${d.why ? ` (${d.why})` : ""}`).join("");
            const ideas = ideaList(s.meta.ideas);
            parts.push(
                `# Version ${side}\n\n${s.meta.summary ?? "No summary."}${decided}${ideas ? `\n\nIdeas, not built:\n${ideas}` : ""}\n\n` +
                    `\`\`\`\n${(files.sides?.[side] ?? "").trim()}\n\`\`\``,
            );
        }
    } else if (retro) {
        const s = RETRO_STEPS.find((r) => r.id === step.meta.id);
        parts.push(`# Your step: #${piece.number} ${step.meta.id}\n\n${s.title}, as \`retro.md\` says below under \`${s.id}\`. The retro:`);
        parts.push(atLevel(`# The retro\n\n${piece.body.trim()}`));
        if (step.meta.id === "game") {
            parts.push(
                files.notes
                    ? `# The owner's notes\n\nWrite them to \`${retroDir(piece)}/owner.md\` as they are, then read them as the angles' evidence.\n\n"""${files.notes}"""`
                    : `# The owner's notes\n\nNone came in 72 hours: the angles go without them, and say so.`,
            );
        }
    } else {
        const what = {
            spec: "Write the spec, the briefs and steps.json for this piece",
            "spec-review": "Review the spec, the briefs and steps.json for this piece",
            qa: `QA this piece's branch: a verdict on every owner line, then hunt for bugs through the text view, the engine and the page, leading a civ on ${qaChoice(piece.body)?.seeds ?? 1} seed${(qaChoice(piece.body)?.seeds ?? 1) > 1 ? "s" : ""}`,
            review: "Review this piece as built",
            whole: "Plan and build this whole piece in this one session, then hand it to the review",
        }[kind];
        parts.push(`# Your step: #${piece.number} ${id}\n\n${what}, as agreed with the owner. The piece:`);
        parts.push(atLevel(`# The piece\n\n${piece.body.trim()}`));
    }
    const bench = baseNote(piece);
    if (bench) parts.push(bench);
    const lines = ownerLines(piece.body);
    if (["qa", "review"].includes(kind) && lines.length) {
        const how =
            kind === "qa"
                ? "Copied by the crew from the piece, word for word. Give each one a verdict in `result.json` under `checks`, as the QA step below says. A spec, brief or summary that words a line differently doesn't change it: the line here is the one you check."
                : "Copied by the crew from the piece, word for word. Give each one a verdict in `result.json` under `checks`, as QA did. The crew merges on `\"merge\": true` only when every line is met; a line QA found short of met is met only with `fixed`, the commit after QA's that fixed it.";
        parts.push(`# The owner's lines\n\n${how}\n\n${linesList(lines)}`);
    }
    if (kind === "qa") {
        const plan = qaPlan(files.spec);
        parts.push(plan ? `# The spec's plan for play and proof\n\nA plan, not the lines: where it words a line differently, the owner's line holds.\n\n${atLevel(plan, 2)}` : "# The spec's plan for play and proof\n\nThe spec names none: choose the maps and checks yourself.");
    }
    if (kind === "review") {
        const qa = piece.steps.find((s) => ["qa", "play"].includes(s.meta.id) && Array.isArray(s.meta.checks));
        if (qa) parts.push(`# QA's verdicts\n\n${verdictTable(qa.meta.checks)}`);
    }
    if (step.meta.note) parts.push(`# The last attempt didn't finish\n\nPick up from here.\n\n${step.meta.note}`);
    if (step.meta.reply) {
        parts.push(
            `# The owner's reply to this step's blocker\n\nThe earlier attempt's commits are on the branch. Act on the reply for this step, ` +
                `\`${id}\`, only: a later step is another session's, even if the reply says to carry on.\n\n"""${step.meta.reply}"""`,
        );
    }
    if (!["build", "retro"].includes(kind)) {
        const named = Object.entries(files.design ?? {});
        const builds = named.length
            ? named.map(([f, text]) => `## \`${f}\`\n\n${text ? atLevel(text.trim(), 3) : "That file doesn't exist yet."}`).join("\n\n")
            : "The piece names no design file.";
        const others = (files.designFiles ?? []).filter((f) => !(f in (files.design ?? {})));
        const rest = others.length ? `\n\nThe other design files, to read as you need them:\n\n${others.map((f) => `- \`${f}\``).join("\n")}` : "";
        parts.push(`# The design\n\n${builds}${rest}`);
    }
    if (kind === "review") {
        parts.push(`# The diff to review\n\nThe piece's changes against \`${baseRef(piece).replace("origin/", "")}\`:\n\n\`\`\`\n${(files.diffStat ?? "").trim()}\n\`\`\``);
        if (files.spec) parts.push(`# The whole spec\n\n${atLevel(files.spec.trim())}`);
        parts.push(`# The steps\n\nPut this table in the PR description under the judge's block. The crew rewrites it with your own row after you finish:\n\n${stepsTable(piece.steps)}`);
    }
    if (["spec", "whole", "qa"].includes(kind) && files.ideas) {
        const what =
            kind === "qa"
                ? "Sessions before you noticed these. A finding that repeats an open line adds nothing: leave it out. A ticked line was taken by a piece: if what it names still happens, say so in a finding that quotes its title and says what you saw."
                : "Sessions before you noticed these. Take into this piece each one that is obvious to do within its goal, and name its title under `took` in `result.json`.";
        parts.push(`# The milestone's ${kind === "qa" ? "" : "open "}ideas\n\n${what}\n\n${files.ideas}`);
    }
    // QA reads every step's summary: a build that put a line off says so there. Its player, a
    // helper, is given none of it. The two versions of a twinned spec stay apart; the pick's summary
    // says what landed.
    const done = sortSteps(piece.steps).filter((s) => s.state === "closed" && s.meta.summary && !s.meta.branch);
    if (done.length) parts.push(`# This piece so far\n\n${done.map(soFar).join("\n")}`);
    for (const name of [...promptsFor(step.meta.id), "session"]) {
        const text = name === "retro" && files.prompts[name] ? retroFor(files.prompts[name], id) : files.prompts[name];
        if (text) parts.push(atLevel(text.trim(), 1));
    }
    return parts.join("\n\n") + "\n";
};

// The files a step's prompt draws on, read from the piece's branch. `extra` holds what the
// crew read elsewhere: `usage` and `ideas`.
export const stepPrompt = (piece, step, extra = {}) => {
    const kind = stepKind(step.meta.id);
    const prompts = Object.fromEntries([...promptsFor(step.meta.id), "session"].map((n) => [n, readRepo(promptPath(n))]));
    const designDir = path.join(REPO, "docs/design");
    const files = {
        prompts,
        ...extra,
        brief: readRepo(`${specDir(piece)}/${step.meta.id}.md`),
        spec: readRepo(`${specDir(piece)}/spec.md`),
        design: Object.fromEntries(designPaths(piece.body).map((f) => [f, readRepo(f)])),
        designFiles: fs.existsSync(designDir) ? fs.readdirSync(designDir).map((f) => `docs/design/${f}`) : [],
        diffStat: kind === "review" ? git("diff", "--stat=120", `${baseRef(piece)}...HEAD`) : "",
        notes: piece.steps.find((s) => s.meta.id === "wait")?.meta.notes ?? null,
        started: new Date().toISOString(),
        cap: capOf(step.meta.id) / 60_000,
        sameVendor: step.meta.sameVendor === true,
    };
    if (kind === "pick") {
        files.sides = {};
        for (const b of pairBranches(piece)) {
            git("fetch", "-q", "origin", b);
            files.sides[sideOf(b)] = git("diff", "--stat=120", `HEAD...origin/${b}`);
        }
    }
    return sessionPrompt(piece, step, files);
};
