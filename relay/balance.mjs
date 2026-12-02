// Which vendor runs a step. Each vendor's windows pace it on their own cycle; the M6 role rule says
// which steps stay on Claude, which balance between the two, and which cross to the vendor that did
// not do the work they judge. Pure functions, but for `readings` and `windowsLine`, which read.

import { log } from "./base.mjs";
import { VENDORS, modelVendor, homeOf } from "./vendors/index.mjs";
import { pace, ramp, waitingOn, usageReport, SESSION_STOP } from "./pace.mjs";
import { stepKind, stepRank, stopOf, pieceField } from "./steps.mjs";

// The M6 role rule (docs/proposals/m6-relay.md §6.3 and §6.4). The retro changes this table.
export const ROLE = { spec: "claude", pick: "claude", play: "claude", retro: "claude", build: "balance", whole: "balance", "spec-review": "cross", review: "cross" };

export const roleOf = (id) => ROLE[stepKind(id)] ?? "balance";

export const HOUR_MS = 3600_000;

// A step waits this long for the vendor it prefers before it runs elsewhere.
export const PREFER_WAIT_MS = 6 * HOUR_MS;

// Each vendor's windows now, for the vendors that are signed in and can be read. A vendor that
// isn't, or can't be read, is left out with a log line.
export const readings = async (vendors = VENDORS) => {
    const out = {};
    for (const [name, vendor] of Object.entries(vendors)) {
        if (!vendor.signedIn) {
            log(`${name}: not read, because it isn't signed in`);
            continue;
        }
        try {
            out[name] = await vendor.usage();
        } catch (e) {
            log(`${name}: not read: ${e.message}`);
        }
    }
    return out;
};

// Each vendor's windows as the run log and status give them, a vendor not read saying why.
export const windowsLine = (known, now = new Date(), vendors = VENDORS) =>
    Object.entries(vendors)
        .map(([name, v]) => `${name}: ${known[name] ? usageReport(known[name], now) : `not read (${v.signedIn ? "it couldn't be read" : "not signed in"})`}`)
        .join("; ");

// Whether the piece's `**Review:** same` keeps its reviews on the vendor that did the work.
export const sameLine = (piece) => /^\s*same\b/i.test(pieceField(piece.body, "Review") ?? "");

const titled = (vendor) => vendor[0].toUpperCase() + vendor.slice(1);

// Where a step's model and hold send it, as its issue says before it runs.
export const routeLine = (piece, meta) => {
    const home = titled(homeOf(meta.model));
    if (meta.hold === "only") return `only runs on ${home}`;
    if (meta.hold === "prefer" || (!meta.hold && modelVendor(meta.model))) return `prefers ${home}`;
    const role = meta.hold === "any" ? "balance" : roleOf(meta.id);
    if (role === "cross") return sameLine(piece) ? "stays on the vendor that did the work it judges" : "crosses to the vendor that didn't do the work it judges";
    if (role === "claude") return "prefers Claude";
    return "runs on the vendor with the most room";
};

// The vendor a crossing step judges: the one that ran most List $ of the steps it judges (spec-review:
// the spec, its twin and its pick; review: every step before it). Ties go to the vendor that ran more
// steps, then to Claude. A step that ran with no vendor recorded ran on Claude, as main did before.
export const judgedVendor = (piece, step) => {
    const judges = (piece.steps ?? []).filter((s) =>
        step.meta.id === "spec-review" ? ["spec", "pick"].includes(stepKind(s.meta.id)) : stepRank(s.meta.id) < stepRank("review"),
    );
    const totals = {};
    for (const s of judges) {
        const v = s.meta.vendor ?? "claude";
        totals[v] ??= { cost: 0, steps: 0 };
        totals[v].cost += s.meta.cost ?? 0;
        totals[v].steps += 1;
    }
    const ranked = Object.entries(totals).sort(([a, x], [b, y]) => y.cost - x.cost || y.steps - x.steps || a.localeCompare(b));
    return ranked[0]?.[0] ?? "claude";
};

// The vendor other than `vendor`, of the vendors there are.
export const otherVendor = (vendor, vendors = VENDORS) => Object.keys(vendors).find((n) => n !== vendor) ?? vendor;

// The earliest of some `until`s, or null when none is known.
export const earliest = (untils) => {
    const times = untils.filter(Boolean).map((d) => new Date(d).getTime());
    return times.length ? new Date(Math.min(...times)) : null;
};

// How a step holds to a vendor: { hold, vendor, why, judged }. The block's hold (from the piece's
// line, steps.json or `/relay model`) comes first. Without one, a vendor's own model prefers that
// vendor, and a rung in Claude's names takes its role's: a crossing step prefers the vendor that did
// not do the work it judges (the same one with `**Review:** same`), twin and pick their spec's
// vendor, spec, play and the retro Claude, and builds and whole any vendor.
export const holdOf = (piece, step) => {
    const { meta } = step;
    const kind = stepKind(meta.id);
    const judged = kind === "spec-review" || kind === "review" ? judgedVendor(piece, step) : undefined;
    const as = (hold, vendor, why) => ({ hold, vendor, why, ...(judged && { judged }) });
    const home = homeOf(meta.model);
    if (meta.hold === "only") return as("only", home, `${meta.model} ${meta.effort} only runs on ${home}`);
    if (meta.hold === "prefer") return as("prefer", home, `${meta.model} ${meta.effort} prefers ${home}`);
    if (meta.hold === "any") return as("any", null, `${meta.model} ${meta.effort} runs on any vendor`);
    if (modelVendor(meta.model)) return as("prefer", home, `its model, ${meta.model}, is ${home}'s`);
    if (judged) {
        if (sameLine(piece)) return as("prefer", judged, "**Review:** same");
        return as("prefer", otherVendor(judged), `crosses from ${judged}, which ran most of the List $ it judges`);
    }
    if (meta.id === "spec-twin" || meta.id === "spec-pick") {
        const spec = (piece.steps ?? []).find((s) => s.meta.id === "spec");
        return as("prefer", spec?.meta.vendor ?? "claude", "a twinned spec's runs share its spec's vendor");
    }
    if (roleOf(meta.id) === "claude") return as("prefer", "claude", "the M6 role rule keeps this step on Claude");
    return as("any", null, "the M6 role rule balances this step");
};

// Which vendor runs `step`, or `{ wait, until, why, board }` when it has to wait. `known` holds the
// vendors' readings (a vendor missing from it isn't signed in or wasn't read). A step held `only`
// waits for its vendor. One that prefers a vendor runs there when it has room, waits for it up to six
// hours from `preferSince` (which the caller keeps on the block), then runs on the vendor with the most
// room. One held to `any` runs on the vendor with the most room. A crossing step's result says the
// `judged` vendor, and `sameVendor` when it fell back to it.
export const vendorFor = (piece, step, known, now = new Date()) => {
    const { meta } = step;
    const names = Object.keys(VENDORS).filter((n) => known[n]);
    const stop = stopOf(meta.id);
    const verdict = (n) => pace(known[n], now, stop);
    const lane = (vendor, why, extra = {}) => {
        const v = verdict(vendor);
        if (v.ok) return { vendor, why, ...extra };
        return { ...extra, wait: true, vendor, until: v.until ?? null, why: `${vendor}: ${v.reason}`, board: `${vendor} ${waitingOn(v)}` };
    };
    const balanced = (candidates) => {
        const roomy = candidates.filter((n) => verdict(n).ok);
        if (!roomy.length) {
            const untils = candidates.map((n) => verdict(n).until);
            return {
                wait: true,
                vendor: null,
                until: earliest(untils),
                why: candidates.map((n) => `${n}: ${verdict(n).reason}`).join("; "),
                board: candidates.map((n) => `${n} ${waitingOn(verdict(n))}`).join(", "),
            };
        }
        const room = (n) => ({ points: Math.round(ramp(known[n].weeklyResetsAt, now).weeklyLimit - known[n].weekly), weekly: known[n].weekly });
        const best = [...roomy].sort((a, b) => room(b).points - room(a).points || room(a).weekly - room(b).weekly)[0];
        return { vendor: best, why: `the most room under its weekly line (${room(best).points} points, ${Math.round(known[best].weekly)}% used)` };
    };
    if (names.length === 0) return { wait: true, vendor: null, until: null, why: "no vendor could be read", board: "no vendor could be read" };

    const { hold, vendor, why, judged } = holdOf(piece, step);
    const extra = judged ? { judged } : {};
    const fell = (r) => (judged && !r.wait && r.vendor === judged && vendor !== judged ? { ...r, sameVendor: true } : r);
    const spread = (lead) => {
        const b = balanced(names);
        return fell({ ...b, ...extra, why: `${lead}; ${b.why}` });
    };

    if (hold === "only") {
        if (names.includes(vendor)) return lane(vendor, why, extra);
        return { ...extra, wait: true, vendor, until: null, why: `${vendor} can't be read, and ${why}`, board: `${vendor} sign-in` };
    }
    if (hold === "any") return spread(why);
    if (!names.includes(vendor)) return spread(`${why}, but ${vendor} can't be read`);
    if (verdict(vendor).ok || names.length === 1) return lane(vendor, why, extra);
    const since = meta.preferSince ? new Date(meta.preferSince) : now;
    const due = new Date(since.getTime() + PREFER_WAIT_MS);
    if (now < due) {
        return {
            ...extra,
            wait: true,
            vendor,
            until: earliest([verdict(vendor).until, due]),
            why: `${vendor}: ${verdict(vendor).reason}; waiting for it up to six hours from ${since.toISOString()}`,
            board: `${vendor} for up to six hours`,
            preferSince: since.toISOString(),
        };
    }
    return spread(`${why}, but ${vendor} was over its line for six hours`);
};

// The walk over the ready work, oldest piece first: the first item that isn't a session (a start, a
// plan, a wait over) or a step whose vendor has room. `waiting` holds each step passed over with its
// wait, so the caller can stamp a step's preferSince and say why the run stopped.
export const walk = (work, known, now = new Date()) => {
    const waiting = [];
    for (const item of work) {
        if (item.action !== "step") return { go: item, waiting };
        const pick = vendorFor(item.piece, item.step, known, now);
        if (pick.wait) {
            waiting.push({ piece: item.piece, step: item.step, pick });
            continue;
        }
        return { go: { ...item, pick }, waiting };
    }
    return { go: null, waiting };
};

// Each vendor's verdict as a budget stop names it, under the stop of the step that waits first.
export const verdictsLine = (known, now, stop = SESSION_STOP, vendors = VENDORS) =>
    Object.keys(vendors)
        .map((n) => (known[n] ? `${n} ${pace(known[n], now, stop).reason}` : `${n} not read`))
        .join("; ");

// When a budget stop's wait run is dispatched: the earliest lift among the steps that wait.
export const stopUntil = (waiting) => earliest(waiting.map((w) => w.pick.until));
