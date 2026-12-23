// QA sampler for #552: plays retro maps through the wasm Sim and checks, each turn, the store
// ledger (D2, AC3), the gift's places and nearest market (D1, AC2), hungry armies whose store gave
// (D2) and the alerts (D3). Usage: node sample.mjs ENGINE_DIR MODE TURNS size:seed …
// MODE: watch (all AI, no civ led) | idle1 | idle2 | idle3 (that civ led, no orders) | script1..3 (scripted lead)
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const [dir, mode, turnsArg, ...maps] = process.argv.slice(2);
const { initSync, Sim, sizes } = await import(pathToFileURL(`${dir}/www/pkg/web.js`).href);
initSync({ module: readFileSync(`${dir}/www/pkg/web_bg.wasm`) });
const SIZES = JSON.parse(sizes());
const TURNS = Number(turnsArg);
const sum = (b) => (b ?? []).reduce((a, x) => a + x, 0);
const hex = (a, b) => (Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]) + Math.abs(a[0] + a[1] - b[0] - b[1])) / 2;
const out = [];
for (const map of maps) {
  const [size, seed] = map.split(':');
  const sim = new Sim(Number(seed), SIZES.find((s) => s.name === size).radius);
  while (!sim.ended()) sim.act('{"type":"endTurn"}');
  const led = mode === 'watch' ? null : Number(mode.at(-1));
  const L = JSON.parse(sim.layout());
  const civIds = Object.keys(JSON.parse(sim.view()).civs).map(Number);
  const me = led === null ? null : civIds[led - 1];
  sim.act(JSON.stringify({ type: 'chooseCiv', civ: me }));
  let cursor = JSON.parse(sim.events(0)).length;
  let prev = JSON.parse(sim.view());
  const R = { map, mode, turns: 0, ledgerChecks: 0, ledgerBad: [], nearChecks: 0, nearBad: [], nobody: 0, civTurns: 0,
    settleGave: 0, settleTurns: 0, gaveCap: {}, gaveSet: {}, hungryGave: [], hungryTurns: 0, alerts: {}, alertLines: [], onMine: {}, onMineFeed: [], founds: [], settlesBad: [] , settlements: 0};
  for (let t = 0; t < TURNS; t++) {
    if (mode.startsWith('script')) sim.lead_orders();
    try { sim.act('{"type":"endTurn"}'); } catch (e) { R.over = String(e); break; }
    R.turns++;
    const v = JSON.parse(sim.view());
    const stores = (view) => {
      const m = new Map();
      for (const c of Object.values(view.civs)) m.set(`c${c.id}@${c.capital}`, { store: c.store, ledger: c.ledger, civ: c.id });
      for (const s of view.settlements ?? []) m.set(`s${s.id}c${s.civ}@${s.tile}`, { store: s.store, ledger: s.ledger, civ: s.civ });
      return m;
    };
    const a = stores(prev), b = stores(v);
    for (const [k, s] of b) {
      const p = a.get(k);
      if (!p || !s.ledger) continue;
      for (let g = 0; g < s.store.length; g++) {
        R.ledgerChecks++;
        const d = Object.values(s.ledger).reduce((x, basket) => x + basket[g], 0);
        if (Math.abs(p.store[g] + d - s.store[g]) > 1e-6 && R.ledgerBad.length < 8) R.ledgerBad.push({ t: v.turn, k, g, before: p.store[g], d, after: s.store[g] });
      }
    }
    const clans = Array.isArray(v.clans) ? v.clans : Object.values(v.clans);
    for (const c of Object.values(v.civs)) {
      if (!c.gift_places?.length) continue;
      R.civTurns++;
      for (const p of c.gift_places) {
        const cap = p.tile === c.capital;
        if (!cap) { R.settleTurns++; if (p.given > 0) R.settleGave++; }
        const o = cap ? R.gaveCap : R.gaveSet;
        o[c.name] = +((o[c.name] ?? 0) + p.given).toFixed(2);
      }
      const mine = new Set(c.gift_places.map((p) => p.market));
      const reach = clans.filter((k) => mine.has(k.market) && k.civ !== c.id).length;
      if (reach === 0) {
        R.nobody++;
        const roots = c.gift_places.map((p) => p.tile);
        let best = null;
        for (const m of Object.values(v.markets)) {
          if (mine.has(m.id)) continue;
          const n = clans.filter((k) => k.market === m.id && k.civ !== c.id).length;
          if (!n) continue;
          const d = Math.min(...roots.map((r) => hex([L.q[r], L.r[r]], [L.q[m.tile], L.r[m.tile]])));
          if (!best || d < best.d || (d === best.d && m.id < best.id)) best = { id: m.id, d, n };
        }
        R.nearChecks++;
        const g = c.gift_near;
        if ((best?.id ?? null) !== (g?.market ?? null) || (best && (best.d !== g.steps || best.n !== g.clans)) || (best && !c.gift_words))
          if (R.nearBad.length < 6) R.nearBad.push({ t: v.turn, civ: c.name, best, g });
      }
    }
    // an army hungry whose store gave and ends with less than it was short of
    for (const u of Object.values(v.units)) {
      if (!u.kind || !u.hungry || !u.draws_on) continue;
      R.hungryTurns++;
      const civ = v.civs[u.civ];
      const st = [...b.values()].find((s) => s.civ === u.civ && s === s && [...b.entries()].some(([k, x]) => x === s && k.endsWith('@' + u.draws_on.tile)));
      if (!st?.ledger) continue;
      const gave = -sum(st.ledger.gift);
      const foods = st.store.length - 2;
      const left = sum(st.store.slice(0, foods));
      if (gave > 1e-6 && left < u.eats && R.hungryGave.length < 12) R.hungryGave.push({ t: v.turn, army: u.id, civ: civ.name, gave: +gave.toFixed(2), left: +left.toFixed(2), eats: u.eats, came: u.came, pack: sum(u.store), line: u.line?.carry, hungry: u.hungry });
    }
    R.settlements = Math.max(R.settlements, (v.settlements ?? []).length);
    const ev = JSON.parse(sim.events(cursor));
    cursor += ev.length;
    const mine = me === null ? null : new Set(prev.civs[me]?.claim ?? []);
    for (const e of ev) {
      if (mine && mine.has(e.tile) && (e.kind === 'clanLeft' || e.kind === 'clanFreed' || e.kind === 'claimTaken' || e.kind === 'settlementTaken' || e.civ !== me)) {
        const k = e.kind + (e.alert ? ':alert' : ':feed');
        if (['campPillaged', 'clanJoined', 'clanLeft', 'clanFreed', 'skirmish', 'claimTaken', 'settlementTaken'].includes(e.kind)) R.onMine[k] = (R.onMine[k] ?? 0) + 1;
        if (!e.alert && ['campPillaged', 'clanJoined'].includes(e.kind) && R.onMineFeed.length < 6) R.onMineFeed.push(`${v.turn} ${e.text} | my capital fell: ${ev.some((x) => x.kind === "capitalFell" && x.civ === me)} | taken the same turn: ${ev.some((x) => x.kind === 'claimTaken' && x.tile === e.tile && x.alert)}`);
      }
      if (e.kind === 'settlementFounded') R.founds.push(`${v.turn} ${e.text}`);
      if (e.kind !== 'clanSettled' && /\bsettles?\b/i.test(e.text) && R.settlesBad.length < 5) R.settlesBad.push(`${e.kind}: ${e.text}`);
      if (e.alert) {
        R.alerts[e.kind] = (R.alerts[e.kind] ?? 0) + 1;
        R.alertLines.push(`${v.turn} ${e.kind} @${e.tile}: ${e.text}`);
      }
    }
    prev = v;
  }
  out.push(R);
}
console.log(JSON.stringify(out));
