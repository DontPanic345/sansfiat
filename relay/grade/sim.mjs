// Loads a build's wasm under Node and wraps the `Sim` calls a check makes. Every call that can
// throw returns `{error}` instead, so one broken build fails one check and not the run.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

/** The engine's wasm module for `engineDir` (its `www/pkg` built by `engine/build-web.sh`). */
export async function load(engineDir) {
  const dir = resolve(engineDir, 'www');
  const mod = await import(pathToFileURL(`${dir}/pkg/web.js`).href);
  mod.initSync({ module: readFileSync(`${dir}/pkg/web_bg.wasm`) });
  return mod;
}

/** Runs `f`; its value, or `{error}` when it throws. */
export function safe(f) {
  try {
    return f();
  } catch (e) {
    return { error: String(e?.message ?? e) };
  }
}


/** A staged world from a `StageSpec` (the AI plays every civ not led). */
export const stage = (mod, spec) => safe(() => ({ sim: mod.Sim.stage(JSON.stringify(spec)) }));

/** A stage test's world (the AI off, `holds` as the test has them) from a test's JSON object. */
export const test = (mod, json) => safe(() => ({ sim: mod.Sim.stage_test(JSON.stringify(json)) }));

export const state = (sim) => safe(() => JSON.parse(sim.state()));
export const view = (sim) => safe(() => JSON.parse(sim.view()));
export const layout = (sim) => safe(() => JSON.parse(sim.layout()));
export const inspect = (sim, target) => safe(() => JSON.parse(sim.inspect(target)));
export const list = (sim, kind) => safe(() => JSON.parse(sim.list(kind)));
export const events = (sim, from = 0) => safe(() => JSON.parse(sim.events(from)));
export const testState = (sim) => safe(() => JSON.parse(sim.test_state()));
export const testStep = (sim) => safe(() => JSON.parse(sim.test_step()));

/** Takes an action (an object or its JSON); `{ok: true}` or `{error}` with the engine's reason. */
export const act = (sim, action) =>
  safe(() => {
    sim.act(typeof action === 'string' ? action : JSON.stringify(action));
    return { ok: true };
  });

/** Ends `n` turns (a stage test's turns through `test_step`, so its own orders and holds run). */
export function endTurn(sim, n = 1, { step = false } = {}) {
  for (let i = 0; i < n; i++) {
    const r = step ? testStep(sim) : act(sim, { type: 'endTurn' });
    if (r?.error) return r;
  }
  return { ok: true };
}

/** The civ ids by page name, in the view's order: `{Red: 453, …}`. */
export function civIds(sim) {
  const v = view(sim);
  if (v.error) return v;
  const out = {};
  for (const c of Object.values(v.civs).sort((a, b) => a.id - b.id)) out[c.name] = c.id;
  return out;
}

