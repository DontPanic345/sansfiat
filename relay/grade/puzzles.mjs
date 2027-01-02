// The decision puzzles: a benchmark's `puzzles.json` is a list of set positions, each with one army and a choice of where
// to send it. The score is Standing: each option is played by script with the AI off, the build's own AI picks the army's
// route with the AI on, that route is played in the same quiet world, and the puzzle's score is where its Standing lies
// between the worst option (0) and the best (1). The format is in README.md ("Decision puzzles"). Nothing here is random:
// the same head scores the same.
import { existsSync } from 'node:fs';
import { availableParallelism } from 'node:os';
import { join } from 'node:path';
import { Worker } from 'node:worker_threads';
import * as S from './sim.mjs';
import { Run, stagePosition, loadPosition, readJson, standingFromState } from './rules.mjs';

const ARMY = 'a'; // the army whose choice a puzzle is
const EPS = 1e-9;
const LANES = 4; // the most workers a run starts, each with the build's wasm

/** The puzzle's position, with its lead civ set. */
function placed(benchDir, pz) {
  const pos = loadPosition(benchDir, pz.position);
  const lead = pos.civs.indexOf(pz.lead);
  if (lead < 0) throw new Error(`position ${pz.position} has no civ ${pz.lead} (it has ${pos.civs.join(', ')})`);
  return { ...pos, spec: { ...pos.spec, lead } };
}

/** The `ai` civ's Standing in a world; 0 once its capital has fallen. */
function standing(run, civ) {
  const st = S.state(run.sim);
  if (st.error) throw new Error(st.error);
  const id = run.ids[civ];
  return Object.values(st.civs).find((c) => c.id === id)?.fallen == null ? standingFromState(st, id) : 0;
}

/** An army's `{tile, people, dest}`, or null when it is gone. */
function unitAt(sim, id) {
  const u = S.inspect(sim, `#${id}`);
  return u.error || !(u.state.people > EPS) ? null : { tile: u.at.tile, people: u.state.people, dest: u.state.dest };
}

/**
 * Plays the position with the AI off for `turns` turns: the rival's steps each turn, and the `ai` civ's army sent to
 * `route[t]` on turn t (null: no order). `{standing, arrived, people}`: the civ's Standing at the end, the turn the army
 * first stood on `goal`, and the army's people at the end.
 */
function quiet(mod, pos, ids, pz, route, goal = null) {
  const army = ids.units[ARMY];
  const orders = [];
  for (let t = 0; t < pz.turn; t++) {
    for (const s of pz.rival ?? []) orders.push({ turn: t, civ: pos.civs.indexOf(pz.lead), order: { type: 'move', unit: ids.units[s.move], to: ids.mark(s.to) } });
    if (route[t] != null) orders.push({ turn: t, civ: pos.civs.indexOf(pz.ai), order: { type: 'move', unit: army, to: route[t] } });
  }
  // An order to an army that has died stops a run, so it is played again without that army's orders from there.
  const lost = new Map();
  for (;;) {
    const given = orders.filter((o) => o.turn < (lost.get(o.order.unit) ?? Infinity));
    const t = S.test(mod, { name: pz.id, claim: pz.id, turns: pz.turn + 1, holds: [], orders: given, ...pos.spec });
    if (t.error) throw new Error(t.error);
    let arrived = null;
    let error = null;
    let k = 0;
    while (k < pz.turn && !error) {
      error = S.testStep(t.sim).error ?? null;
      if (!error && ++k && arrived === null && goal !== null && unitAt(t.sim, army)?.tile === goal) arrived = k;
    }
    const gone = /(\d+) is not a unit/.exec(error ?? '');
    if (gone && !(lost.get(Number(gone[1])) <= k)) {
      lost.set(Number(gone[1]), k);
      continue;
    }
    if (error && !/has fallen|game is over/.test(error)) throw new Error(`turn ${k + 1}: ${error}`);
    return { standing: standing(new Run(mod, pos, { sim: t.sim, test: true }), pz.ai), arrived, people: unitAt(t.sim, army)?.people ?? 0 };
  }
}

/** The options a position offers its army: hold, go home, and for each mark go and stay, or go and step back. */
export function options(mod, benchDir, pz) {
  const pos = placed(benchDir, pz);
  const world = stagePosition(mod, pos, true);
  if (world.error) throw new Error(world.error);
  const ids = new Run(mod, pos, world);
  const start = unitAt(ids.sim, ids.units[ARMY]).tile;
  const home = Object.values(S.state(ids.sim).civs).find((c) => c.id === ids.ids[pz.ai]).capital;
  const to = (tile) => Array(pz.turn).fill(tile);
  const out = [{ option: 'hold', ...quiet(mod, pos, ids, pz, to(start)) }];
  if (home !== start) out.push({ option: 'go home', ...quiet(mod, pos, ids, pz, to(home)) });
  for (const [m, tile] of Object.entries(pos.marks)) {
    if (tile === start || tile === home) continue;
    const stay = quiet(mod, pos, ids, pz, to(tile), tile);
    out.push({ option: `${m} and stay`, ...stay });
    if (stay.arrived !== null && stay.arrived < pz.turn) out.push({ option: `${m} and back`, ...quiet(mod, pos, ids, pz, to(tile).fill(start, stay.arrived), tile) });
  }
  return out;
}

/** Where the build's AI sends the army each turn, the rest of the world on its AI: the tile it is bound for, or stands on. */
function route(mod, pos, pz) {
  const world = stagePosition(mod, pos, true);
  if (world.error) throw new Error(world.error);
  const run = new Run(mod, pos, world);
  const out = [];
  for (let t = 0; t < pz.turn; t++) {
    for (const s of pz.rival ?? []) if (s.move in run.units) run.order({ type: 'move', unit: run.units[s.move], to: run.mark(s.to) });
    if (run.end(1).error) break;
    const u = unitAt(run.sim, run.units[ARMY]);
    if (!u) break;
    out.push(u.dest ?? u.tile);
  }
  return out;
}

const round = (x) => Math.round(x * 1e4) / 1e4;

/** Where `got` lies between the worst and the best option, 0 to 1; null when the options are all alike. */
export function place(got, standings) {
  const [lo, hi] = [Math.min(...standings), Math.max(...standings)];
  return hi - lo < EPS ? null : Math.max(0, Math.min(1, (got - lo) / (hi - lo)));
}

/** Plays one puzzle on `mod`: `{id, kind, twin, score, standing, best, options, turn}` (an error scores 0). */
export function playPuzzle(mod, benchDir, pz) {
  const out = { id: pz.id, kind: pz.kind, twin: pz.twin, turn: pz.turn, ...(pz.floor ? { floor: true } : {}) };
  try {
    const pos = placed(benchDir, pz);
    const played = options(mod, benchDir, pz);
    const world = stagePosition(mod, pos, true);
    const ai = quiet(mod, pos, new Run(mod, pos, world), pz, route(mod, pos, pz));
    const best = played.reduce((a, b) => (b.standing > a.standing + EPS ? b : a));
    return {
      ...out,
      score: round(place(ai.standing, played.map((o) => o.standing)) ?? 0),
      standing: round(ai.standing),
      people: round(ai.people),
      best: best.option,
      options: Object.fromEntries(played.map((o) => [o.option, round(o.standing)])),
    };
  } catch (e) {
    return { ...out, score: 0, error: String(e.message) };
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

/** Plays every puzzle (or the `only` ids) of a benchmark on the build in `engineDir`, a worker a core: `{results, summary}`. */
export async function runPuzzles(engineDir, benchDir, only = null) {
  const file = join(benchDir, 'puzzles.json');
  if (!existsSync(file)) return { results: [], summary: { n: 0, mean: null, note: 'no puzzles' } };
  const { signed, turn, puzzles } = readJson(file);
  const list = puzzles.filter((p) => !only || only.includes(p.id)).map((p) => ({ ...p, turn }));
  const results = Array(list.length);
  let next = 0;
  const lane = () =>
    new Promise((done, fail) => {
      const w = new Worker(new URL('./puzzles-worker.mjs', import.meta.url), { workerData: { engineDir, benchDir } });
      const give = () => (next < list.length ? w.postMessage({ at: next, pz: list[next++] }) : w.terminate().then(done));
      w.on('message', (m) => {
        if (m.result) results[m.at] = m.result;
        give();
      });
      w.on('error', fail);
    });
  await Promise.all(Array.from({ length: Math.min(availableParallelism(), LANES, list.length) }, lane));
  return { results, summary: summarise(results, signed) };
}
