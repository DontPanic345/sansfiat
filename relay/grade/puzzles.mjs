// The decision puzzles: a benchmark's `puzzles.json` is a list of set positions, each with one choice. A puzzle stages
// its position with the AI on, plays the `ai` civ's turns on the build's own planner while the `lead` civ's scripted
// `rival` steps are given each turn, ends turns to the deadline and scores what happened: good 1, defensible 0.5,
// poor 0. The format is in README.md ("Decision puzzles"). Nothing here is random: the same head scores the same.
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import * as S from './sim.mjs';
import { Run, stagePosition, loadPosition, readJson } from './rules.mjs';

export const SCORE = { good: 1, defensible: 0.5, poor: 0 };
const EPS = 1e-9;
const LIMIT = 40; // the most turns a reference run plays

/** The puzzle's position, with its lead civ set. */
function placed(benchDir, pz) {
  const pos = loadPosition(benchDir, pz.position);
  const lead = pos.civs.indexOf(pz.lead);
  if (lead < 0) throw new Error(`position ${pz.position} has no civ ${pz.lead} (it has ${pos.civs.join(', ')})`);
  return { ...pos, spec: { ...pos.spec, lead } };
}

/** What the world looks like at one turn's end, as the facts read it. */
function snapshot(run, turn) {
  const st = S.state(run.sim);
  const v = S.view(run.sim);
  if (st.error || v.error) throw new Error(st.error ?? v.error);
  const name = (id) => (id == null ? null : (Object.keys(run.ids).find((n) => run.ids[n] === id) ?? String(id)));
  const clans = {};
  // A clan splits when it grows, so a mark's clan is whatever lives on its home tile: the civ with the most people there.
  const living = Object.values(st.clans);
  for (const m of Object.keys(run.clanIds)) {
    const here = living.filter((k) => k.home === run.pos.marks[m]);
    const people = new Map();
    for (const k of here) people.set(k.civ, (people.get(k.civ) ?? 0) + k.people);
    const top = [...people.entries()].sort((a, b) => b[1] - a[1] || String(a[0]).localeCompare(String(b[0])))[0];
    clans[m] = here.length === 0 ? 'gone' : name(top[0]);
  }
  const units = {};
  for (const [u, id] of Object.entries(run.units)) {
    const x = v.units?.[id];
    units[u] = x && x.people > EPS ? { tile: x.tile, people: x.people } : null;
  }
  const armies = Object.values(v.units ?? {})
    .filter((u) => u.kind === 'camp' && u.people > EPS)
    .map((u) => ({ civ: name(u.civ), tile: u.tile, people: u.people }));
  const held = {};
  for (const c of Object.values(st.civs)) held[name(c.id)] = c.fallen == null;
  return { turn, clans, units, armies, held };
}

const marks = (f) => Object.keys(f).filter((k) => ['clan', 'army', 'capital', 'stood'].includes(k));

/** Whether `fact` holds over the history `H` (a snapshot a turn from 0), for the `ai` civ of the puzzle. */
export function holds(fact, H, run, ai) {
  const end = H[H.length - 1];
  if (fact.all) return fact.all.every((f) => holds(f, H, run, ai));
  if (fact.any) return fact.any.some((f) => holds(f, H, run, ai));
  if (fact.not) return !holds(fact.not, H, run, ai);
  if ('clan' in fact) {
    // A clan that moves off its home keeps the civ it had when it went (the copy's economy moves clans).
    const own = (s) => s.clans[fact.clan];
    const last = own(end) === 'gone' ? [...H].reverse().map(own).find((x) => x !== 'gone') : own(end);
    if (last !== fact.civ) return false;
    const firstOf = (m) => H.find((s) => s.clans[m] === fact.civ)?.turn;
    const t = firstOf(fact.clan);
    if (fact.by !== undefined && !(t <= fact.by)) return false;
    if (fact.first) {
      // Won before every other clan of the position the civ ends up with, or on the same turn.
      for (const m of Object.keys(end.clans)) {
        if (m === fact.clan || end.clans[m] !== fact.civ || H[0].clans[m] === fact.civ) continue;
        if (firstOf(m) < t) return false;
      }
    }
    return true;
  }
  if ('army' in fact) {
    const u = end.units[fact.army];
    const alive = u != null;
    if ('alive' in fact && alive !== fact.alive) return false;
    if ('warriors_at_least' in fact && !(alive && u.people >= fact.warriors_at_least - EPS)) return false;
    return true;
  }
  if ('capital' in fact) return end.held[fact.capital] === (fact.held !== false);
  if ('stood' in fact) {
    const tile = run.mark(fact.stood);
    return H.some((s) => s.turn >= 1 && s.armies.some((a) => a.civ === ai && a.tile === tile));
  }
  throw new Error(`a fact with nothing to read: ${JSON.stringify(fact)}`);
}

/** Words for a fact, for the sheet and the results. */
export function words(f) {
  if (f.all) return f.all.map(words).join(' and ');
  if (f.any) return `(${f.any.map(words).join(' or ')})`;
  if (f.not) return `not ${words(f.not)}`;
  if ('clan' in f) return `clan ${f.clan} is ${f.civ ?? 'unaligned'}${f.by ? ` by turn ${f.by}` : ''}${f.first ? ' first' : ''}`;
  if ('army' in f) return `army ${f.army} ${f.alive === false ? 'is gone' : f.warriors_at_least ? `has ${f.warriors_at_least}+ warriors` : 'is alive'}`;
  if ('capital' in f) return `${f.capital}'s capital ${f.held === false ? 'falls' : 'holds'}`;
  return `an army stood on ${f.stood}`;
}

/** The outcome of a history: good, then defensible, else poor. */
export function outcome(pz, H, run) {
  for (const kind of ['good', 'defensible']) {
    const hit = (pz.outcomes[kind] ?? []).findIndex((f) => holds(f, H, run, pz.ai));
    if (hit >= 0) return { outcome: kind, because: words(pz.outcomes[kind][hit]) };
  }
  return { outcome: 'poor', because: 'neither good nor defensible' };
}

/** The rival's steps, each turn, as orders of the lead civ; errors are ignored (an army may be gone). */
function rivalSteps(run, steps) {
  for (const s of steps ?? []) {
    if (!('move' in s) || !(s.move in run.units)) continue;
    run.order({ type: 'move', unit: run.units[s.move], to: run.mark(s.to) });
  }
}

/** Plays one puzzle on `mod`: `{id, kind, twin, outcome, score, deadline, because, turns}` (an error scores poor). */
export function playPuzzle(mod, benchDir, pz) {
  const out = { id: pz.id, kind: pz.kind, twin: pz.twin, deadline: pz.deadline, ...(pz.floor ? { floor: true } : {}) };
  try {
    const pos = placed(benchDir, pz);
    const world = stagePosition(mod, pos, true);
    if (world.error) throw new Error(world.error);
    const run = new Run(mod, pos, world);
    const H = [snapshot(run, 0)];
    for (let t = 1; t <= pz.deadline; t++) {
      rivalSteps(run, pz.rival);
      const r = run.end(1);
      if (r.error) throw new Error(`turn ${t}: ${r.error}`);
      H.push(snapshot(run, t));
    }
    const o = outcome(pz, H, run);
    return { ...out, ...o, score: SCORE[o.outcome], trace: trace(H, pz) };
  } catch (e) {
    return { ...out, outcome: 'poor', score: 0, because: 'the position did not play', error: String(e.message) };
  }
}

/** A line of what happened: each clan's owner and the units' people at the end, and when the clans changed hands. */
function trace(H, pz) {
  const end = H[H.length - 1];
  const moved = [];
  for (const m of Object.keys(end.clans)) {
    const s = H.find((x) => x.clans[m] !== H[0].clans[m]);
    if (s) moved.push(`${m}->${end.clans[m] ?? 'none'}${s.clans[m] === end.clans[m] ? '' : ` (first ${s.clans[m] ?? 'none'}`}@${s.turn}${s.clans[m] === end.clans[m] ? '' : ')'}`);
  }
  const people = Object.entries(end.units).map(([u, x]) => `${u}:${x ? Math.round(x.people * 10) / 10 : 'gone'}`);
  return `${moved.join(' ') || 'no clan changed'}; ${people.join(' ')}; held ${Object.entries(end.held).filter(([, h]) => !h).map(([c]) => c).join(',') || 'all'}`;
}

/** The deadline a scripted run gives: the turn `ref.until` first holds, plus `ref.slack`. AI off, so no build's own
 * planner moves a civ: only `ref.do` steps (`{civ, move: UNIT, to: MARK}`) given each turn. `{turn, error}`. */
export function reference(mod, benchDir, pz) {
  try {
    const pos = placed(benchDir, pz);
    const probe = stagePosition(mod, pos, true);
    if (probe.error) return { error: probe.error };
    const ids = new Run(mod, pos, probe);
    const orders = [];
    for (let k = 0; k < LIMIT; k++) {
      for (const s of pz.ref.do) {
        const civ = pos.civs.indexOf(s.civ);
        if (civ < 0 || !(s.move in ids.units)) throw new Error(`ref step ${JSON.stringify(s)} names no civ or unit`);
        orders.push({ turn: k, civ, order: { type: 'move', unit: ids.units[s.move], to: ids.mark(s.to) } });
      }
    }
    const t = S.test(mod, { name: pz.id, claim: pz.id, turns: LIMIT + 5, holds: [], orders, ...pos.spec });
    if (t.error) return { error: t.error };
    const run = new Run(mod, pos, { sim: t.sim, test: true });
    const H = [snapshot(run, 0)];
    for (let k = 1; k <= LIMIT; k++) {
      const r = S.testStep(t.sim);
      if (r.error) return { error: `turn ${k}: ${r.error}` };
      H.push(snapshot(run, k));
      if (holds(pz.ref.until, H, run, pz.ai)) return { turn: k, deadline: k + pz.ref.slack, trace: trace(H, pz) };
    }
    return { error: `the scripted run never reached ${words(pz.ref.until)} in ${LIMIT} turns`, trace: trace(H, pz) };
  } catch (e) {
    return { error: String(e.message) };
  }
}

/**
 * The mean of the scores, and by kind. A puzzle marked `floor` (one any clan-taking AI passes, a rusher too) is left out
 * of the mean and summed apart as `floor`, the gate the AI line reads beside the bar.
 */
export function summarise(results, signed) {
  const mean = (xs) => (xs.length ? xs.reduce((s, x) => s + x.score, 0) / xs.length : null);
  const kinds = {};
  for (const r of results) (kinds[r.kind] ??= []).push(r);
  const floor = results.filter((r) => r.floor);
  const scored = results.filter((r) => !r.floor);
  return {
    n: scored.length,
    mean: mean(scored),
    ...(floor.length ? { floor: { n: floor.length, mean: mean(floor) } } : {}),
    byKind: Object.fromEntries(Object.entries(kinds).map(([k, xs]) => [k, { n: xs.length, mean: mean(xs) }])),
    signed: signed ?? null,
    note: signed ? undefined : 'puzzles not signed off',
  };
}

/** Plays every puzzle (or the `only` ids) of a benchmark on `mod`: `{results, summary}`. */
export function runPuzzles(mod, benchDir, only = null) {
  const file = join(benchDir, 'puzzles.json');
  if (!existsSync(file)) return { results: [], summary: { n: 0, mean: null, note: 'no puzzles' } };
  const { signed, puzzles } = readJson(file);
  const list = puzzles.filter((p) => !only || only.includes(p.id));
  const results = list.map((p) => playPuzzle(mod, benchDir, p));
  return { results, summary: summarise(results, signed) };
}
