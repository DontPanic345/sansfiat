// QA #547: plays a retro map all on the AI through the wasm Sim, one turn at a time, and classifies every
// change of a clan's civ after the pick. Checks, each turn end: every clan whose home holds the camps
// (armies) of exactly one civ is that civ's (was unaligned), unaligned (was a rival's) or unchanged (own);
// no clan changes civ without an event that says why; no join by land; Standing as the formula.
// Usage: node audit.mjs PKG_DIR SIZE SEED [TURNS_AFTER_PICK=200] > out.json
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const [pkg, size, seedArg, afterArg] = process.argv.slice(2);
const m = await import(pathToFileURL(`${pkg}/web.js`).href);
m.initSync({ module: readFileSync(`${pkg}/web_bg.wasm`) });
const radius = JSON.parse(m.sizes()).find((s) => s.name === size).radius;
const sim = new m.Sim(Number(seedArg), radius);
const after = Number(afterArg || 200);
let t = 0;
while (sim.phase() !== 'choose' && t < 800) {
  sim.act('{"type":"endTurn"}');
  t++;
}
const pick = JSON.parse(sim.state()).turn;
sim.act('{"type":"chooseCiv","civ":null}');
let cursor = JSON.parse(sim.events(0)).length;
const snap = () => {
  const s = JSON.parse(sim.state());
  const camps = new Map();
  for (const u of Object.values(s.units)) {
    const out = s.civs[u.civ]?.fallen != null;
    if (u.kind === 'camp' && u.people > 1e-9 && !out) {
      if (!camps.has(u.home)) camps.set(u.home, new Set());
      camps.get(u.home).add(u.civ);
    }
  }
  return { s, camps };
};
const tally = {
  map: `${size} ${seedArg}`, pick, turns: 0,
  changes: {}, // by cause
  sole_cases: { unaligned: 0, unaligned_won: 0, rival: 0, rival_freed: 0, own: 0, own_kept: 0 },
  contested_homes_with_clans: 0, contested_changes: 0,
  army_events_without_sole_army: 0,
  unexplained: [], land_joins: 0, violations: [], standing_err: 0,
  freed: { total: 0, then_won_army: 0, then_joined_gift_trade: 0, still_free_at_end: 0, retaken_by_from: 0, leaning_grew: 0 },
  scouts_on_unaligned_homes_no_army: 0, scout_wins: 0,
  zone_only_unaligned_homes: 0, zone_only_changes: 0,
  ended: null,
};
const freedWatch = new Map(); // clan -> {by, from, turn, lean0}
let prev = snap();
for (let i = 0; i < after; i++) {
  const before = prev;
  sim.act('{"type":"endTurn"}');
  const now = snap();
  const ev = JSON.parse(sim.events(cursor));
  cursor += ev.length;
  tally.turns++;
  const turn = now.s.turn - 1;
  const byClan = new Map();
  for (const e of ev) if (e.clan != null && ['clanJoined', 'clanLeft', 'clanFreed'].includes(e.kind)) {
    if (!byClan.has(e.clan)) byClan.set(e.clan, []);
    byClan.get(e.clan).push(e);
  }
  const fellNow = new Set(ev.filter((e) => e.kind === 'capitalFell' || e.kind === 'civFell').map((e) => e.civ));
  // Zones: tiles an army holds besides its own.
  const zoneOnly = new Map();
  for (const u of Object.values(now.s.units)) if (u.kind === 'camp' && u.people > 1e-9) for (const z of u.held || []) if (z !== u.home) {
    if (!zoneOnly.has(z)) zoneOnly.set(z, new Set());
    zoneOnly.get(z).add(u.civ);
  }
  const scoutTiles = new Set(Object.values(now.s.units).filter((u) => u.kind === 'scout').map((u) => u.home));
  for (const [id, c] of Object.entries(now.s.clans)) {
    const b = before.s.clans[id];
    const was = b ? b.civ ?? null : 'new';
    const is = c.civ ?? null;
    const set = now.camps.get(c.home);
    const evs = byClan.get(Number(id)) || [];
    if (set && set.size === 1 && was !== 'new') {
      const civ = [...set][0];
      if (was === null) {
        tally.sole_cases.unaligned++;
        if (is === civ) tally.sole_cases.unaligned_won++;
        else tally.violations.push({ turn, clan: Number(id), home: c.home, kind: 'sole army on unaligned home, not won', civ, is });
      } else if (was !== civ) {
        tally.sole_cases.rival++;
        if (is === null) tally.sole_cases.rival_freed++;
        else if (is !== civ || !evs.length) tally.violations.push({ turn, clan: Number(id), home: c.home, kind: 'sole army on rival home, not freed', civ, was, is });
      } else {
        tally.sole_cases.own++;
        if (is === civ) tally.sole_cases.own_kept++;
        else tally.violations.push({ turn, clan: Number(id), home: c.home, kind: 'own clan under own army changed', civ, is });
      }
    }
    if (set && set.size >= 2 && was !== 'new') {
      tally.contested_homes_with_clans++;
      if (was !== is) tally.contested_changes++;
    }
    if (!set && zoneOnly.has(c.home) && was === null) {
      tally.zone_only_unaligned_homes++;
      if (is !== null && evs.some((e) => e.by === 'army')) tally.zone_only_changes++;
    }
    if (!set && scoutTiles.has(c.home) && was === null) {
      tally.scouts_on_unaligned_homes_no_army++;
      if (is !== null && evs.some((e) => e.by === 'army')) tally.scout_wins++;
    }
    if (was === 'new' || was === is) continue;
    let cause = null;
    const e = evs[evs.length - 1];
    if (e) cause = e.kind === 'clanFreed' ? 'freed' : `${e.kind === 'clanJoined' ? 'join' : 'left'}:${e.by}`;
    else if (was !== null && (fellNow.has(was) || now.s.civs[was]?.fallen != null)) cause = 'civ fell';
    if (!cause) {
      cause = 'UNEXPLAINED';
      tally.unexplained.push({ turn, clan: Number(id), was, is, home: c.home });
    }
    if (cause.endsWith(':land')) tally.land_joins++;
    if (cause.startsWith('join:army') || cause.startsWith('left:army')) {
      if (!(set && set.size === 1 && [...set][0] === is)) tally.army_events_without_sole_army++;
    }
    tally.changes[cause] = (tally.changes[cause] || 0) + 1;
    if (cause === 'freed') {
      tally.freed.total++;
      freedWatch.set(id, { by: evs[0].other, from: was, turn, lean0: JSON.stringify(c.leaning || {}) });
    }
  }
  for (const [id, f] of [...freedWatch]) {
    const c = now.s.clans[id];
    if (!c) { freedWatch.delete(id); continue; }
    if (c.civ != null) {
      const evs = byClan.get(Number(id)) || [];
      const by = evs.length ? evs[evs.length - 1].by : '?';
      if (by === 'army' && c.civ === f.from) tally.freed.retaken_by_from++;
      else if (by === 'army') tally.freed.then_won_army++;
      else tally.freed.then_joined_gift_trade++;
      freedWatch.delete(id);
    } else if (JSON.stringify(c.leaning || {}) !== f.lean0 && Object.values(c.leaning || {}).some((v) => v > 0)) {
      f.grew = true;
    }
  }
  // Standing as the formula.
  const v = JSON.parse(sim.view());
  let all = 0;
  const mine = {};
  for (const c of Object.values(now.s.clans)) { all += c.people; if (c.civ != null) mine[c.civ] = (mine[c.civ] || 0) + c.people; }
  for (const u of Object.values(now.s.units)) { all += u.people; mine[u.civ] = (mine[u.civ] || 0) + u.people; }
  const rows = v.civs || {};
  for (const [cid, row] of Object.entries(rows)) {
    const want = (mine[cid] || 0) / all;
    tally.standing_err = Math.max(tally.standing_err, Math.abs(want - row.standing));
  }
  prev = now;
  if (sim.phase() === 'over' && tally.ended == null) tally.ended = now.s.turn;
}
tally.freed.still_free_at_end = freedWatch.size;
tally.freed.leaning_grew = [...freedWatch.values()].filter((f) => f.grew).length;
tally.violations = tally.violations.slice(0, 40);
tally.unexplained = tally.unexplained.slice(0, 40);
const s = JSON.parse(sim.state());
tally.final_standing = Object.fromEntries(Object.entries(JSON.parse(sim.view()).civs || {}).map(([k, r]) => [k, +r.standing.toFixed(4)]));
tally.final_clans_by_civ = {};
for (const c of Object.values(s.clans)) { const k = c.civ ?? 'none'; tally.final_clans_by_civ[k] = (tally.final_clans_by_civ[k] || 0) + 1; }
console.log(JSON.stringify(tally, null, 1));
