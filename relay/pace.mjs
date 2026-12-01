// Pacing and usage: whether the subscription's windows let a step start, how the run log and
// the board say so, and what a step spent.

import { readUsage } from "./usage.mjs";
import { log } from "./base.mjs";

export const SESSION_STOP = 75;

// A whole step starts on a 5-hour window that is at most half used.
export const WHOLE_STOP = 50;

// Start a step only while the 5-hour window is under `stop`%, and the weekly window is under
// day-of-cycle / 7 × 95%. A stop says when it lifts, as `until`, where that's known.
// The weekly ramp: the day of the weekly cycle, and the share of the week it allows.
export const ramp = (weeklyResetsAt, now) => {
    const cycleStart = weeklyResetsAt.getTime() - 7 * 86400_000;
    const day = Math.min(7, Math.max(1, Math.floor((now.getTime() - cycleStart) / 86400_000) + 1));
    return { cycleStart, day, weeklyLimit: (day / 7) * 95 };
};

// Both windows as the run log gives them: "5-hour 55%, week 60% of the 67.9% day 5 allows".
export const usageReport = (u, now) => {
    const { day, weeklyLimit } = ramp(u.weeklyResetsAt, now);
    return `5-hour ${Math.round(u.session)}%, week ${Math.round(u.weekly)}% of the ${weeklyLimit.toFixed(1)}% day ${day} allows`;
};

export const pace = ({ session, weekly, weeklyResetsAt, sessionResetsAt }, now, stop = SESSION_STOP) => {
    const { cycleStart, day, weeklyLimit } = ramp(weeklyResetsAt, now);
    const [s, w] = [Math.round(session), Math.round(weekly)];
    if (session >= stop) {
        const resets = sessionResetsAt ? `, resets ${sessionResetsAt.toISOString()}` : "";
        return { ok: false, window: "5-hour", until: sessionResetsAt ?? null, reason: `5-hour usage ${s}% ≥ ${stop}%${resets}` };
    }
    if (weekly >= weeklyLimit) {
        const lifts = Math.floor((weekly * 7) / 95) + 1;
        const until = lifts > 7 ? weeklyResetsAt : new Date(cycleStart + (lifts - 1) * 86400_000);
        return { ok: false, window: "weekly", until, reason: `weekly usage ${w}% ≥ ${weeklyLimit.toFixed(1)}% (day ${day})` };
    }
    return { ok: true, reason: `5-hour ${s}%, weekly ${w}% < ${weeklyLimit.toFixed(1)}% (day ${day})` };
};

// The board's "Waiting on" for a budget stop, in the owner's time: "5-hour usage, until
// 14:20" or "weekly usage, until Thu 09:00".
export const waitingOn = (verdict, timeZone = "Pacific/Auckland") => {
    if (verdict.ok) return "";
    if (!verdict.until) return `${verdict.window} usage`;
    const day = verdict.window === "weekly" ? { weekday: "short" } : {};
    const when = new Intl.DateTimeFormat("en-GB", { ...day, hour: "2-digit", minute: "2-digit", hour12: false, timeZone }).format(verdict.until);
    return `${verdict.window} usage, until ${when}`;
};

export const dollars = (n) => `$${(n ?? 0).toFixed(2)}`;

export const cents = (n) => Math.round((n ?? 0) * 100) / 100;

// The usage points a step took: the rise in each window from before the session to after.
// A window that reset in between counts what was used since the reset, a floor.
export const usagePoints = (before, after) => {
    const rise = (a, b) => (a == null || b == null ? null : Math.round(b < a ? b : b - a));
    return { fiveHour: rise(before?.session, after?.session), weekly: rise(before?.weekly, after?.weekly) };
};

// `usage` as the words a session's prompt gives.
export const usageLine = (u) => `The 5-hour usage window stands at ${Math.round(u.session)}% and the week at ${Math.round(u.weekly)}%`;

// Pacing from the subscription's usage windows, saying which route answered.
export const usage = async () => {
    const { route, usage: u } = await readUsage();
    log(`usage from the ${route} route`);
    return u;
};
