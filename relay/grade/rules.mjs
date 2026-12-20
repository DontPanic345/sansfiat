// Runs a benchmark's engine checks (`kind: "engine"` in its rules.json) on a build's wasm.
// A check is {id, line, kind, position, do: [...], expect: [...], ai?}; see README.md for the format.
// Each runs its position as a stage test (the AI off) unless it has `ai: true` (a stage the AI plays).
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import * as S from './sim.mjs';
import { resolve } from './facts.mjs';

export const readJson = (p) => JSON.parse(readFileSync(p, 'utf8'));

/** The position `name` of a benchmark's folder. */
export const loadPosition = (benchDir, name) => readJson(join(benchDir, 'positions', `${name}.json`));

/** A world for `pos`: `{sim, test}` or `{error}`. A stage test has the AI off and keeps its kept stores. */
export function stagePosition(mod, pos, ai = false) {
  if (ai) {
    const r = S.stage(mod, pos.spec);
    return r.error ? { error: `the position didn't stage: ${r.error}` } : { sim: r.sim, test: false };
  }
  const r = S.test(mod, { name: pos.name, claim: pos.name, turns: 1000, holds: [], orders: [], ...pos.spec });
  return r.error ? { error: `the position didn't stage: ${r.error}` } : { sim: r.sim, test: true };
}

/** What a check's steps and expects need to know of a staged position. */
export class Run {
  constructor(mod, pos, world) {
    this.mod = mod;
    this.pos = pos;
    this.sim = world.sim;
    this.test = world.test;
    this.ids = S.civIds(this.sim);
    this.lead = this.ids[pos.civs[pos.spec.lead ?? 0]];
    this.units = {};
    this.clanIds = {}; // the clan living on each mark's tile when the position stages, followed by id after
    const st0 = S.state(this.sim);
    for (const [m, tile] of Object.entries(pos.marks)) {
      const c = Object.values(st0.clans ?? {}).find((k) => k.home === tile);
      if (c) this.clanIds[m] = c.id;
    }
    const used = new Set();
    const units = Object.values(S.view(this.sim).units ?? {}).sort((a, b) => a.id - b.id);
    for (const [name, u] of Object.entries(pos.units ?? {})) {
      const hit = units.find((x) => x.civ === this.ids[u.civ] && x.kind === u.kind && !used.has(x.id));
      if (hit) {
        this.units[name] = hit.id;
        used.add(hit.id);
      }
    }
  }

  civ(name) {
    if (name === null) return null;
    if (!(name in this.ids)) throw new Error(`no civ ${name}`);
    return this.ids[name];
  }
  mark(m) {
    if (!(m in this.pos.marks)) throw new Error(`no mark ${m}`);
    return this.pos.marks[m];
  }
  unit(name) {
    if (!(name in this.units)) throw new Error(`no unit ${name}`);
    return this.units[name];
  }
  /** The state of the clan living on mark `m`. */
  clan(m) {
    const st = S.state(this.sim);
    if (st.error) throw new Error(st.error);
    const tile = this.mark(m);
    if (!(m in this.clanIds)) throw new Error(`no clan lives on mark ${m} (tile ${tile})`);
    const c = st.clans[this.clanIds[m]];
    if (!c) throw new Error(`the clan that lived on mark ${m} (tile ${tile}) is gone`);
    return c;
  }
  order(order) {
    return S.act(this.sim, { type: 'order', civ: this.lead, order });
  }
  end(n = 1) {
    return S.endTurn(this.sim, n, { step: this.test });
  }
}

const valueOf = (run, v) => (v && typeof v === 'object' && 'civ' in v ? run.civ(v.civ) : v);

/** Standing as the engine's state gives it: a civ's aligned clans' and units' people over everyone's. */
export function standingFromState(st, civ) {
  const clans = Object.values(st.clans);
  const units = Object.values(st.units ?? {});
  const total = clans.reduce((s, c) => s + c.people, 0) + units.reduce((s, u) => s + u.people, 0);
  const mine =
    clans.filter((c) => c.civ === civ).reduce((s, c) => s + c.people, 0) +
    units.filter((u) => u.civ === civ).reduce((s, u) => s + u.people, 0);
  return total > 0 ? mine / total : 0;
}

/** Evaluates one expect: `{met, looked, found}`. Throws on a name the position doesn't have. */
export function evaluate(run, expect) {
  if ('standing' in expect) {
    const civ = run.civ(expect.standing);
    const st = S.state(run.sim);
    const v = S.view(run.sim);
    if (st.error || v.error) return { met: false, looked: `${expect.standing}'s Standing`, found: st.error ?? v.error };
    const want = standingFromState(st, civ);
    const last = v.standing[v.standing.length - 1];
    const got = last?.[1]?.[civ];
    const met = typeof got === 'number' && Math.abs(got - want) < 1e-6;
    return {
      met,
      looked: `${expect.standing}'s Standing in view().standing equals its aligned clans' and units' people over all (${want.toFixed(6)})`,
      found: `view().standing gives ${got === undefined ? 'nothing' : got.toFixed(6)} on turn ${last?.[0]}`,
    };
  }
  if ('unit' in expect) {
    const v = S.view(run.sim);
    const u = v.units?.[run.unit(expect.unit)];
    const want = run.mark(expect.at);
    return {
      met: u?.tile === want,
      looked: `unit ${expect.unit} stands on ${expect.at} (tile ${want})`,
      found: u ? `it stands on tile ${u.tile}` : 'the unit is gone',
    };
  }
  if ('clan' in expect) {
    const c = run.clan(expect.clan);
    const subject = `the clan on ${expect.clan} (tile ${run.mark(expect.clan)})`;
    if ('civ' in expect) {
      const want = run.civ(expect.civ);
      const r = resolve({ field: 'civ', value: want, in: 'state' }, { state: c }, subject);
      return { ...r, looked: `${subject} belongs to ${expect.civ ?? 'no civ'}`, found: `its civ is ${c.civ === null ? 'none' : (Object.keys(run.ids).find((n) => run.ids[n] === c.civ) ?? c.civ)}` };
    }
    const where = expect.in ?? 'inspect';
    const sources = { state: c };
    if (where === 'inspect') {
      const i = S.inspect(run.sim, `#${c.id}`);
      if (i.error) return { met: false, looked: `${subject}'s inspect`, found: i.error };
      sources.inspect = i;
    }
    const fact = { in: where };
    if ('holds' in expect) fact.value = valueOf(run, expect.holds);
    if ('field' in expect) fact.field = expect.field;
    if ('words' in expect) fact.words = expect.words;
    return resolve(fact, sources, subject);
  }
  throw new Error(`an expect with no clan or standing: ${JSON.stringify(expect)}`);
}

const evaluateAll = (run, expects) =>
  expects.map((e) => {
    try {
      return evaluate(run, e);
    } catch (err) {
      return { met: false, looked: JSON.stringify(e), found: String(err.message) };
    }
  });

/** Runs one `do` step; `{error}` when the engine refuses it. Results of expects go to `into`. */
function step(run, s, into) {
  if ('move' in s || 'scout' in s) {
    const id = run.unit(s.move ?? s.scout);
    return run.order({ type: 'move', unit: id, to: run.mark(s.to) });
  }
  if ('raise' in s) {
    const before = new Set(Object.keys(S.view(run.sim).units ?? {}).map(Number));
    const order = { type: 'raise', n: s.raise };
    if (s.at) order.at = run.mark(s.at);
    const r = run.order(order);
    if (r.error) return r;
    if (s.as) {
      const added = Object.values(S.view(run.sim).units).find((u) => !before.has(u.id) && u.civ === run.lead && u.kind === 'camp');
      if (added) run.units[s.as] = added.id;
    }
    return r;
  }
  if ('claim' in s) return run.order({ type: 'claim', tiles: s.claim.map((m) => run.mark(m)) });
  if ('gift' in s) return S.act(run.sim, { type: 'setGift', food: s.gift });
  if ('end' in s) {
    for (let i = 0; i < s.end; i++) {
      const r = run.end(1);
      if (r.error) return r;
      if (s.each) into.push(...evaluateAll(run, s.each));
      if (s.until && evaluateAll(run, s.until).every((x) => x.met)) break;
    }
    return { ok: true };
  }
  if ('expect' in s) {
    into.push(...evaluateAll(run, s.expect));
    return { ok: true };
  }
  return { error: `unknown step ${JSON.stringify(s)}` };
}

/** The new tests on a build against the base's list: played, and played again with armies as scouts. */
export function checkTests(mod, baseTests) {
  const listed = S.safe(() => JSON.parse(mod.Sim.tests()));
  if (listed.error) return { met: false, looked: 'the build lists its stage tests', found: listed.error };
  const fresh = listed.filter((t) => !baseTests.includes(t.name));
  const looked = `new stage tests (not in the base's ${baseTests.length}): one or two that win a clan with an army and pass, the copy with scouts for armies leaving its clans as they were`;
  if (fresh.length === 0) return { met: false, looked, found: 'no new stage tests' };
  const notes = [];
  let wins = 0;
  let passing = true;
  for (const t of fresh) {
    const play = (json) => {
      const r = S.test(mod, json);
      if (r.error) return { error: r.error };
      const clans = () => Object.fromEntries(Object.values(S.state(r.sim).clans).map((c) => [c.id, c.civ]));
      const start = clans();
      let err = null;
      for (let i = 0; i < json.turns; i++) {
        const s = S.testStep(r.sim);
        if (s.error) {
          err = s.error;
          break;
        }
      }
      const end = clans();
      const changed = Object.keys(end).filter((id) => end[id] !== start[id]);
      const ts = S.testState(r.sim);
      return { changed, passed: ts.passed === true, err };
    };
    const orig = JSON.parse(t.json);
    const a = play(orig);
    const copy = JSON.parse(t.json);
    copy.scouts = [...(copy.scouts ?? []), ...(copy.armies ?? []).map((x) => ({ civ: x.civ, at: x.at, pack: 20 }))];
    copy.armies = [];
    for (const o of copy.orders ?? []) {
      if (o.order?.unit?.camp !== undefined) o.order.unit = { scout: o.order.unit.camp };
    }
    const b = play(copy);
    const won = !a.error && a.changed.length > 0;
    const stays = b.error ? true : b.changed.length === 0;
    if (!a.passed) passing = false;
    if (won && stays) wins++;
    notes.push(`${t.name}: ${a.error ? `error ${a.error}` : `${a.passed ? 'passes' : 'fails'}, ${a.changed.length} clan(s) change civ`}; scout copy: ${b.error ? `refused (${b.error})` : `${b.changed.length} clan(s) change civ`}`);
  }
  const met = fresh.length <= 2 && passing && wins >= 1;
  return { met, looked, found: notes.join(' | ') };
}

/** Joins lines, a line that repeats once as "line (x3)". */
function squash(lines) {
  const out = [];
  for (const l of lines) {
    const last = out[out.length - 1];
    if (last && last.line === l) last.n++;
    else out.push({ line: l, n: 1 });
  }
  return out.map((x) => (x.n > 1 ? `${x.line} (x${x.n})` : x.line)).join('; ');
}

/** Runs one engine check on `mod`: `{id, line, met, looked, found, error?}`. */
export function runCheck(mod, benchDir, check, bench) {
  const out = { id: check.id, line: check.line };
  const done = (met, expects, error) => {
    out.met = met;
    out.looked = squash(expects.map((e) => e.looked));
    out.found = squash(expects.map((e) => `${e.met ? 'ok' : 'not'}: ${e.found}`));
    if (error) out.error = error;
    return out;
  };
  const expects = [];
  try {
    if (!check.position) {
      for (const e of check.expect ?? []) {
        if ('tests' in e) expects.push(checkTests(mod, bench.baseTests ?? []));
      }
      return done(expects.length > 0 && expects.every((e) => e.met), expects);
    }
    if (!existsSync(join(benchDir, 'positions', `${check.position}.json`))) {
      return done(false, [{ looked: `position ${check.position}`, found: 'no such position', met: false }], 'no such position');
    }
    const pos = loadPosition(benchDir, check.position);
    const world = stagePosition(mod, pos, check.ai === true);
    if (world.error) return done(false, [{ looked: `position ${check.position} stages`, found: world.error, met: false }], world.error);
    const run = new Run(mod, pos, world);
    for (const s of check.do ?? []) {
      const r = step(run, s, expects);
      if (r?.error) {
        expects.push({ met: false, looked: `the step ${JSON.stringify(s)} is accepted`, found: `refused: ${r.error}` });
        return done(false, expects, r.error);
      }
    }
    expects.push(...evaluateAll(run, check.expect ?? []));
    return done(expects.every((e) => e.met), expects);
  } catch (err) {
    expects.push({ met: false, looked: 'the check runs', found: String(err.message) });
    return done(false, expects, String(err.message));
  }
}

/** The line verdicts from the checks' results: met 2, partly 1, not met 0 (decision 6). */
export function lineVerdicts(results) {
  const lines = {};
  for (const r of results) {
    for (const l of [].concat(r.line)) (lines[l] ??= []).push(r);
  }
  return Object.fromEntries(
    Object.entries(lines)
      .sort(([a], [b]) => a.localeCompare(b, 'en', { numeric: true }))
      .map(([l, rs]) => {
        const n = rs.filter((r) => r.met).length;
        const score = n === rs.length ? 2 : n > 0 ? 1 : 0;
        return [l, { score, verdict: ['not met', 'partly', 'met'][score], checks: rs.map((r) => `${r.id}${r.met ? '' : ' (not met)'}`) }];
      }),
  );
}

/** Runs every engine check of a benchmark on `mod`; `{results, lines}`. */
export function runRules(mod, benchDir) {
  const rules = readJson(join(benchDir, 'rules.json'));
  const bench = readJson(join(benchDir, 'bench.json'));
  const results = rules.filter((c) => c.kind === 'engine').map((c) => runCheck(mod, benchDir, c, bench));
  return { results, lines: lineVerdicts(results) };
}
