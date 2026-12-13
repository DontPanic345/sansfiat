// Ideas and findings: the milestone's ideas issue and fixes piece, the lines a session's
// findings add to them, and the pieces a retro's proposal opens. Pure logic, covered by
// relay.test.mjs.

import { pieceField } from "./steps.mjs";

// A finished step's findings and ideas, sorted. A `fix` needs a repro and a milestone with a
// fixes piece to go to, and never comes from a retro; everything else is `ask`.
export const sortFindings = (result, { retro = false, milestone = null } = {}) => {
    const items = [...(Array.isArray(result?.findings) ? result.findings : []), ...(Array.isArray(result?.ideas) ? result.ideas : [])].filter((i) => i?.title);
    const fix = (i) => i.class === "fix" && i.repro && !retro && milestone;
    return { fix: items.filter(fix), ask: items.filter((i) => !fix(i)) };
};

// A finding as a line of the fixes piece or of the ideas issue.
// Ideas as a list, for the pick to read beside each version.
export const ideaList = (ideas) =>
    (Array.isArray(ideas) ? ideas : [])
        .filter((i) => i?.title)
        .map((i) => `- **${i.title}**${i.body ? `: ${i.body}` : ""}`)
        .join("\n");

export const findingText = (i, from) => `**${i.title}**${i.body ? `: ${i.body}` : ""}${i.repro ? ` Repro: ${i.repro}` : ""} (${from})`;

// The one issue that holds a milestone's ideas, a line each, ticked when a piece takes one.
export const ideasTitle = (milestone) => (milestone ? `Ideas from ${milestone.title}` : "Ideas");

export const IDEAS_BODY =
    "What sessions noticed and didn't build, one line each. A designer takes the obvious ones into its piece, which ticks them; the retro's proposal takes or drops the rest.\n";

const IDEA = /^- \[( |x)\] \*\*(.+?)\*\*/;

// The ideas issue's body with `ideas` added as open lines; a title already there is skipped.
export const withIdeas = (body, ideas, from) => {
    const have = new Set((body ?? "").split("\n").map((l) => IDEA.exec(l)?.[2]).filter(Boolean));
    const lines = ideas.filter((i) => !have.has(i.title) && have.add(i.title)).map((i) => `- [ ] ${findingText(i, from)}`);
    return lines.length ? `${(body ?? "").trimEnd()}\n${lines.join("\n")}\n` : body;
};

// The body with each idea a session `took` ticked.
export const tickIdeas = (body, took, from) =>
    (body ?? "")
        .split("\n")
        .map((l) => {
            const m = IDEA.exec(l);
            return m && m[1] === " " && took.includes(m[2]) ? `${l.replace("- [ ]", "- [x]")} Taken by ${from}.` : l;
        })
        .join("\n");

// The open lines, for a designer's prompt; null when there are none.
export const openIdeas = (body) => (body ?? "").split("\n").filter((l) => IDEA.exec(l)?.[1] === " ").join("\n") || null;

// Every line, open and ticked, for the play step, so a taken idea that still shows no effect is
// said against its own line; null when there are none.
export const allIdeas = (body) => (body ?? "").split("\n").filter((l) => IDEA.exec(l)).join("\n") || null;

// The proposed issues a merged proposal settles: each `#n` on a line of its `## Ideas`
// section that says taken or dropped.
export const settledIdeas = (md) => {
    const section = /^## Ideas\s*$([\s\S]*?)(?=^## |(?![\s\S]))/m.exec(md ?? "")?.[1] ?? "";
    return section
        .split("\n")
        .filter((l) => /\b(taken|dropped)\b/i.test(l))
        .flatMap((l) => [...l.matchAll(/#(\d+)/g)].map((m) => ({ number: Number(m[1]), line: l.replace(/^[\s|*-]+/, "").trim() })));
};

// The fixes piece a milestone's `fix` findings go to.
export const fixesBody = (milestone) =>
    [
        `**Goal:** Every \`fix\` finding of ${milestone} below works as the line it names says.`,
        "",
        "**Acceptance criteria:**",
        "- Each finding's repro is a test on the stage that fails on main and passes here.",
        "",
        "**Spec:** opus low: each fix restores a line the design already fixes",
        "",
        "**Spec-review:** opus medium",
        "",
        "**Play:** none",
        "",
        "**Shape:** Henry Ford: every finding is settled by the line it names.",
        "",
        "**In scope:** the findings below, and a test for each.",
        "",
        "**Out of scope:** a new or changed rule, design prose, a new lever, a band, or a `data.rs` number a design line doesn't already fix.",
        "",
        "## Findings",
        "",
    ].join("\n");

// The pieces in a proposal: each `### X. Title` section with a `**Goal:**` line, as
// { key, title, body }, in order. `#X` in an After line names another piece by its key.
export const parseProposal = (md) => {
    const pieces = [];
    let cur = null;
    for (const line of (md ?? "").split(/\r?\n/)) {
        const h = /^###\s+([A-Z][A-Za-z0-9]*)\.\s+(.+)$/.exec(line);
        if (h || /^##?\s/.test(line)) {
            if (cur) pieces.push(cur);
            cur = h ? { key: h[1], title: h[2].trim(), lines: [] } : null;
            continue;
        }
        if (cur) cur.lines.push(line);
    }
    if (cur) pieces.push(cur);
    return pieces
        .map(({ key, title, lines }) => ({ key, title, body: lines.join("\n").trim() }))
        .filter((p) => pieceField(p.body, "Goal"));
};

// A proposal piece's body with `#X` keys in its After line made issue numbers.
export const withNumbers = (body, numbers) =>
    body.replace(/^(\*\*After:\*\*.*)$/m, (line) => line.replace(/#([A-Z][A-Za-z0-9]*)\b/g, (m, k) => (numbers[k] ? `#${numbers[k]}` : m)));
