// Events: the owner's comments on a piece (`/relay` commands, a reply to a blocked step, a
// retro's notes) and a closed piece.

import fs from "node:fs";
import { OWNER, log } from "./base.mjs";
import { VENDORS } from "./vendors/index.mjs";
import { MODELS, EFFORTS, isRetro, holdReason, withStatus, stepsTable } from "./steps.mjs";
import { github, comment, addLabel, removeLabel, stopWaiting, isMerged, loadPiece, saveMeta, closeStep, setStepStatus } from "./github.mjs";
import { setBoard, setStatus } from "./board.mjs";
import { findPr, partnerOf, openProposal } from "./transitions.mjs";
import { dispatchRun } from "./commands.mjs";

// A `/relay …` command in a comment, or null.
export const parseCommand = (body) => {
    const m = /^\s*\/relay\s+(\S+)(.*)$/m.exec(body ?? "");
    if (!m) return null;
    return { name: m[1].toLowerCase(), args: m[2].trim().split(/\s+/).filter(Boolean) };
};

// `/relay model build-2 opus high`: applies the model and effort named after the step.
export const applyModel = (meta, args) => {
    const words = args.map((a) => a.toLowerCase());
    const model = words.findLast((w) => MODELS.includes(w));
    const effort = words.findLast((w) => EFFORTS.includes(w));
    if (!model && !effort) return null;
    return { ...meta, model: model ?? meta.model, effort: effort ?? meta.effort };
};

// `/relay vendor build-2 codex` pins an open step to a vendor, and `auto` unpins it: the block's
// vendor and pinned, and the board's Vendor (`board`, "" to clear it). Null for a name that's no vendor.
export const applyVendor = (meta, word) => {
    const name = (word ?? "").toLowerCase();
    if (name === "auto") {
        const { pinned, vendor, ...rest } = meta;
        return { meta: rest, board: "" };
    }
    if (!Object.keys(VENDORS).includes(name)) return null;
    return { meta: { ...meta, vendor: name, pinned: true }, board: name };
};

const findStep = (piece, id) => piece.steps.find((s) => s.meta.id === id && s.state === "open");

// The owner's reply on a piece with a blocked step goes to that step's next session.
// Both runs of a twinned spec were blocked together, so both get it.
const unblock = async (piece, step, reply) => {
    const partner = partnerOf(piece, step);
    const both = [step, ...(partner?.state === "open" && partner.meta.status === "blocked" ? [partner] : [])];
    for (const s of both) {
        const meta = { ...s.meta, status: "pending", attempts: 0 };
        if (reply) meta.reply = reply;
        delete meta.note;
        s.body = withStatus(s.body, reply ? "ready, with your reply" : "ready, retrying");
        await saveMeta(s, meta);
    }
    if (!piece.steps.some((s) => !both.includes(s) && s.state === "open" && s.meta.status === "blocked")) await stopWaiting(piece.number);
    await setStatus(piece, "Building");
};

const COMMANDS = {
    model: async (piece, [id, ...rest]) => {
        const step = findStep(piece, id);
        if (!step) return `No open step \`${id}\`.`;
        const meta = applyModel(step.meta, rest);
        if (!meta) return `Name a model (${MODELS.join(", ")}) or an effort (${EFFORTS.join(", ")}).`;
        const was = `${step.meta.model}/${step.meta.effort}`;
        await saveMeta(step, { ...meta, why: `The owner's choice (the spec had ${was}).${step.meta.why ? ` ${step.meta.why}` : ""}` });
        await setBoard(step.nodeId, { Model: meta.model, Effort: meta.effort });
        return `${id}: ${was} → ${meta.model}/${meta.effort}.`;
    },
    retry: async (piece, [id]) => {
        const step = id ? findStep(piece, id) : piece.steps.find((s) => s.state === "open" && s.meta.status === "blocked");
        if (!step) return id ? `No open step \`${id}\`.` : "No step is blocked.";
        await unblock(piece, step, null);
        await dispatchRun();
        return `${step.meta.id} gets two fresh attempts, starting now.`;
    },
    skip: async (piece, [id]) => {
        const step = findStep(piece, id);
        if (!step) return `No open step \`${id}\`.`;
        await setStepStatus(step, "skipped by the owner");
        await closeStep(step, "not_planned");
        step.state = "closed";
        if (!piece.steps.some((s) => s.state === "open" && s.meta.status === "blocked")) await stopWaiting(piece.number);
        return `${id} skipped.`;
    },
    pause: async (piece) => {
        await addLabel(piece.number, "relay:paused");
        return "Paused. A step that's running finishes first.";
    },
    retro: async (piece, [word]) => {
        if (!isRetro(piece) || word !== "go") return "On a retro, `/relay retro go` ends the wait for your notes. A retro starts once its milestone's other pieces are closed or paused.";
        const wait = findStep(piece, "wait");
        if (!wait) return "This retro isn't waiting.";
        await saveMeta(wait, { ...wait.meta, go: true });
        await dispatchRun();
        return "Going on without notes, starting now.";
    },
    vendor: async (piece, [id, word]) => {
        const step = id ? findStep(piece, id) : null;
        if (!step) return id ? `No open step \`${id}\`.` : "Name a step and a vendor: `vendor <step> <claude|codex|auto>`.";
        const next = applyVendor(step.meta, word);
        if (!next) return `Name a vendor (${Object.keys(VENDORS).join(", ")}) or \`auto\`.`;
        await saveMeta(step, next.meta);
        await setBoard(step.nodeId, { Vendor: next.board });
        return next.board ? `${id} runs on ${next.board}.` : `${id} is unpinned: the balance picks its vendor.`;
    },
    resume: async (piece) => {
        await removeLabel(piece.number, "relay:paused");
        return "Resumed from the next run.";
    },
    status: async (piece) => (piece.steps.length ? stepsTable(piece.steps) : "No steps yet: the next run starts the spec."),
    run: async (piece) => {
        // Asking for a run on a piece says it's ready, so the run has it to work on.
        if (piece.labels.includes("relay:proposed")) await removeLabel(piece.number, "relay:proposed");
        const readied = !piece.labels.includes("relay:ready");
        if (readied) await addLabel(piece.number, "relay:ready");
        await dispatchRun();
        const hold = holdReason({ ...piece, labels: [...new Set([...piece.labels, "relay:ready"])] });
        return `${readied ? "Labelled `relay:ready` and started" : "Started"} a run.${hold ? ` This piece is held (${hold}), so the run works on others.` : ""}`;
    },
};

export const HELP =
    "Commands: `run`, `retry [step]`, `skip <step>`, `model <step> <model> [effort]`, `vendor <step> <claude|codex|auto>`, `pause`, `resume`, `status`, `retro go` (on a retro: ends the wait for your notes).";

// A closed piece closes its open steps. Closed without merging, its branch head is tagged
// `proof/<n>` and its PR closed.
const closePiece = async (number) => {
    const piece = await loadPiece(number);
    for (const s of piece.steps.filter((s) => s.state === "open")) {
        await setStepStatus(s, `closed with #${number}`);
        await closeStep(s, "not_planned");
    }
    const pr = await findPr(piece);
    if (pr) {
        try {
            await github("POST", "/git/refs", { ref: `refs/tags/proof/${number}`, sha: pr.head.sha });
            await github("PATCH", `/pulls/${pr.number}`, { state: "closed" });
            log(`#${number}: tagged proof/${number} and closed PR #${pr.number}`);
        } catch (e) {
            log(`#${number}: couldn't tag the proof: ${e.message}`);
        }
    }
    await setStatus(piece, "Done");
    if (isRetro(piece) && (await isMerged(number))) await openProposal(piece);
    // A close frees the pieces waiting on it, so the next run needn't wait for the schedule.
    await dispatchRun().catch((e) => log(`couldn't start a run: ${e.message}`));
};

export const event = async () => {
    const e = JSON.parse(fs.readFileSync(process.env.GITHUB_EVENT_PATH, "utf8"));
    if (e.action === "closed" && !e.comment) {
        if (e.issue.labels.some((l) => ["kind:piece", "kind:retro"].includes(l.name))) await closePiece(e.issue.number);
        return;
    }
    if (e.comment?.user?.login !== OWNER || e.issue?.pull_request) return log("not the owner's comment on an issue; ignoring");
    const labels = e.issue.labels.map((l) => l.name);
    const cmd = parseCommand(e.comment.body);
    if (!labels.includes("kind:piece") && !labels.includes("kind:retro")) {
        if (cmd) await comment(e.issue.number, "`/relay` commands go on the piece's issue.");
        return;
    }
    const piece = await loadPiece(e.issue.number);
    const wait = isRetro(piece) ? findStep(piece, "wait") : null;
    if (!cmd && wait) {
        const notes = [wait.meta.notes, e.comment.body].filter(Boolean).join("\n\n");
        await saveMeta(wait, { ...wait.meta, notes });
        await dispatchRun();
        await comment(piece.number, "Got your notes. The game and players angles read them, starting now.");
        return;
    }
    if (!cmd) {
        const blocked = piece.steps.find((s) => s.state === "open" && s.meta.status === "blocked");
        if (!blocked) return log("a comment, not a command, and nothing is blocked");
        await unblock(piece, blocked, e.comment.body);
        await dispatchRun();
        await comment(piece.number, `Picked up. ${blocked.meta.id} carries on with your reply, starting now.`);
        return;
    }
    const handler = COMMANDS[cmd.name];
    const reply = handler ? await handler(piece, cmd.args) : `Unknown command \`${cmd.name}\`. ${HELP}`;
    await comment(piece.number, reply);
};
