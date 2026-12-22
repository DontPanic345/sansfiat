// QA #547: watch an all-AI game turn by turn through the wasm Sim and check whose each clan is
// against who stands on its home. Usage: node rules.mjs SEED RADIUS TURNS [PKGDIR] > table.json
// Writes one JSON object: per-transition classification counts, Standing recomputation error, and
// sample rows. Works on main's pkg too when its view carries the same fields.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const [seed, radius, turns] = process.argv.slice(2, 5).map(Number);
const pkg = process.argv[5] || '/home/user/blind/b547/engine/www/pkg';
const { initSync, Sim } = await import(pathToFileURL(`${pkg}/web.js`).href);
initSync({ module: readFileSync(`${pkg}/web_bg.wasm`) });
const EPS = 1e-6;
const sim = new Sim(seed, radius);
let guard = 0;
while (sim.phase() !== 'choose' && guard++ < 2000) sim.act('{"type":"endTurn"}');
sim.act('{"type":"chooseCiv","civ":null}');
const snap = () => {
  const v = JSON.parse(sim.view());
  return v;
};
let cursor = JSON.parse(sim.events(0)).length;
const counts = {};
const bump = (k) => (counts[k] = (counts[k] || 0) + 1);
const samples = {};
const all = [];
const keep = (k, row) => { all.push({ k, ...row }); (samples[k] ||= []); if (samples[k].length < 6) samples[k].push(row); };
let maxErr = 0, errRows = [];
let prev = snap();
const pick = prev.turn;
const series = [];
for (let n = 0; n < turns; n++) {
  if (prev.over) break;
  sim.act('{"type":"endTurn"}');
  const cur = snap();
  const evs = JSON.parse(sim.events(cursor));
  cursor += evs.length;
  const byClan = {};
  for (const e of evs) if (e.clan != null) (byClan[e.clan] ||= []).push(e);
  // armies on each tile at the end of the turn (state after), by civ; scouts apart
  const armyOn = {}, scoutOn = {}, zoneOn = {};
  const civOut = (c) => cur.civs[c] && (cur.civs[c].out || cur.civs[c].fallen);
  for (const u of Object.values(cur.units)) {
    const isScout = u.kind === 'scout' || (u.state && u.state.scout !== undefined) || u.scout;
    if ((u.people ?? u.actor?.people ?? 0) <= EPS) continue;
    const m = isScout ? scoutOn : armyOn;
    (m[u.tile] ||= new Set()).add(u.civ);
    for (const z of (u.zone || u.held || [])) (zoneOn[z] ||= new Set()).add(u.civ);
  }
  for (const [id, c] of Object.entries(cur.clans)) {
    const p = prev.clans[id];
    if (!p) continue;
    const before = p.civ ?? null, after = c.civ ?? null;
    const home = c.home;
    const on = armyOn[home] ? [...armyOn[home]] : [];
    const sole = on.length === 1 ? on[0] : null;
    const ev = (byClan[id] || []).map((e) => e.kind + (e.text ? ':' + e.text : ''));
    const row = { turn: cur.turn, clan: Number(id), home, before, after, armies: on, scouts: scoutOn[home] ? [...scoutOn[home]] : [], freedBefore: p.freed ?? null, freedAfter: c.freed ?? null, ev };
    let k;
    if (on.length >= 2) k = before === after ? 'shared:none' : 'shared:CHANGED';
    else if (sole != null) {
      if (before === null) k = after === sole ? 'sole-unaligned:won' : 'sole-unaligned:NOT-WON(' + after + ')';
      else if (before === sole) k = after === before ? 'sole-own:stays' : 'sole-own:CHANGED';
      else k = after === null && c.freed ? 'sole-rival:freed' : after === sole ? 'sole-rival:WON-IN-ONE' : 'sole-rival:OTHER(' + after + ')';
    } else {
      if (before === after) k = 'no-army:same';
      else if (before === null) k = 'no-army:joined(' + (ev.find((e) => /join/i.test(e)) || 'no event').split(':')[1]?.replace(/Clan \d+ joins \w+: /, '').slice(0, 40) + ')';
      else if (after === null) k = 'no-army:LOST-CIV(' + ((ev.find((e) => /left|leave|freed|fall|unaligned/i.test(e)) || 'no event').slice(0, 60)) + ')';
      else k = 'no-army:SWITCHED';
      if (before !== after && (scoutOn[home] || zoneOn[home])) k += '+scout/zone';
    }
    if ((p.land ?? null) !== (c.land ?? null) && p.home === c.home) { const kk = 'land-changed:' + (before === after ? 'clan-civ-same' : 'CLAN-CIV-CHANGED'); bump(kk); keep(kk, { ...row, landBefore: p.land ?? null, landAfter: c.land ?? null }); }
    bump(k);
    if (!/no-army:same|sole-own:stays|shared:none/.test(k)) keep(k, row);
  }
  // Standing recomputed: aligned clan people + unit people, over all clans and units
  const tot = {}; let all = 0;
  for (const c of Object.values(cur.clans)) { all += c.people; if (c.civ != null) tot[c.civ] = (tot[c.civ] || 0) + c.people; }
  for (const u of Object.values(cur.units)) { const pp = u.people ?? 0; all += pp; tot[u.civ] = (tot[u.civ] || 0) + pp; }
  for (const [civ, r] of Object.entries(cur.civs)) {
    const mine = (tot[civ] || 0) / all;
    const err = Math.abs(mine - r.standing);
    if (err > maxErr) { maxErr = err; errRows = [{ turn: cur.turn, civ, recomputed: mine, reported: r.standing, out: r.out ?? null }]; }
  }
  if ((cur.turn - pick) % 25 === 0) series.push({ turn: cur.turn, since: cur.turn - pick, standing: Object.fromEntries(Object.entries(cur.civs).map(([k, r]) => [r.name ?? k, +(r.standing * 100).toFixed(2)])), clans: Object.fromEntries(Object.entries(cur.civs).map(([k, r]) => [r.name ?? k, r.clans])) });
  prev = cur;
}
console.log(JSON.stringify({ seed, radius, pick, last: prev.turn, over: prev.over, counts, maxStandingErr: maxErr, errRows, series, samples, all }, null, 1));
