// Which vendor runs a step. Each vendor's windows pace it on their own cycle; the M6 role rule says
// which steps stay on Claude, which balance between the two, and which cross to the vendor that did
// not do the work they judge. Pure functions, but for `readings` and `windowsLine`, which read.

import { log } from "./base.mjs";
import { VENDORS } from "./vendors/index.mjs";
import { pace, ramp, waitingOn, usageReport, SESSION_STOP } from "./pace.mjs";
import { stepKind, stepRank, stopOf, namedVendor, pieceField } from "./steps.mjs";

// The M6 role rule (docs/proposals/m6-relay.md §6.3 and §6.4). The retro changes this table.
export const ROLE = { spec: "claude", pick: "claude", play: "claude", retro: "claude", build: "balance", whole: "balance", "spec-review": "cross", review: "cross" };

export const roleOf = (id) => ROLE[stepKind(id)] ?? "balance";

export const HOUR_MS = 3600_000;

// A review waits this long for the vendor that didn't do its work before it falls back.
export const CROSS_WAIT_MS = 6 * HOUR_MS;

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

// The vendor a piece's `**Vendor:**` line pins its steps to, or null.
export const pieceVendor = (piece) => namedVendor(pieceField(piece.body, "Vendor"));

// Whether the piece's `**Review:** same` keeps its reviews on the vendor that did the work.
export const sameLine = (piece) => /^\s*same\b/i.test(pieceField(piece.body, "Review") ?? "");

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

// Which vendor runs `step`, as the balance rules say, or `{ wait, until, why, board }` when it has to
// wait. `known` holds the vendors' readings (a vendor missing from it isn't signed in or wasn't read).
// A result that runs says the vendor, why, and for a crossing step the `judged` vendor, and
// `sameVendor` when it fell back to the vendor that did the work. A wait for a review's cross vendor
// says `crossSince`, the time the crew first waited, which the caller keeps on the block.
export const vendorFor = (piece, step, known, now = new Date()) => {
    const { meta } = step;
    const kind = stepKind(meta.id);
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

    // 2. A step the owner pinned with /relay vendor.
    if (meta.pinned && names.includes(meta.vendor)) return lane(meta.vendor, "pinned by /relay vendor");

    // 3. The piece's **Vendor:** line pins every step but the crossing ones.
    const pinned = pieceVendor(piece);
    const crossing = kind === "spec-review" || kind === "review";
    if (!crossing && pinned && names.includes(pinned)) return lane(pinned, "the piece's **Vendor:** line");

    // 5. A crossing step: the vendor that did not do the work it judges.
    if (crossing) {
        const judged = judgedVendor(piece, step);
        const cross = otherVendor(judged);
        const done = (extra) => ({ judged, ...extra });
        if (sameLine(piece)) return names.includes(judged) ? lane(judged, "**Review:** same", done({})) : { ...balanced(names), judged };
        if (names.includes(cross)) {
            if (verdict(cross).ok) return lane(cross, `crosses from ${judged}, which ran most of the List $ it judges`, done({}));
            const since = meta.crossSince ? new Date(meta.crossSince) : now;
            const due = new Date(since.getTime() + CROSS_WAIT_MS);
            if (names.includes(judged) && now < due) {
                return {
                    wait: true,
                    ...done({}),
                    vendor: cross,
                    until: earliest([verdict(cross).until, due]),
                    why: `${cross}: ${verdict(cross).reason}; waiting for it up to six hours from ${since.toISOString()}`,
                    board: `${cross} for up to six hours`,
                    crossSince: since.toISOString(),
                };
            }
            if (!names.includes(judged)) return lane(cross, `crosses from ${judged}, which can't be read`, done({}));
        }
        // The other vendor isn't signed in, or it was over its line for six hours: the same vendor.
        return lane(judged, `the other vendor is unavailable, so it stays on ${judged}`, done({ sameVendor: true }));
    }

    // Twin and pick follow the spec's vendor, so the pick compares efforts and not vendors.
    if (meta.id === "spec-twin" || meta.id === "spec-pick") {
        const spec = (piece.steps ?? []).find((s) => s.meta.id === "spec");
        const v = spec?.meta.vendor ?? "claude";
        if (names.includes(v)) return lane(v, "a twinned spec's runs share its spec's vendor");
    }

    // 4. The M6 role rule: spec, play and the retro stay on Claude.
    if (roleOf(meta.id) === "claude") return names.includes("claude") ? lane("claude", "the M6 role rule keeps this step on Claude") : balanced(names);

    // 6. A balancing step: the vendor with the most room under its weekly line.
    return balanced(names);
};

// The walk over the ready work, oldest piece first: the first item that isn't a session (a start, a
// plan, a wait over) or a step whose vendor has room. `waiting` holds each step passed over with its
// wait, so the caller can stamp a review's crossSince and say why the run stopped.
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
