// QA march run for #552 (D2, D6, D5): a led civ that keeps 0, gives the most, raises three warriors when it
// has no army and marches it to a clan home a few steps off. For every march it records the turns `route`
// says at the order and the turns it took; every raise, the preview's attack against the army after. Also
// the turns an army went hungry while its store gave and held less than it was short.
// Usage: node march.mjs ENGINE_DIR CIVINDEX TURNS size:seed …
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const [dir, idx, turnsArg, ...maps] = process.argv.slice(2);
const { initSync, Sim, sizes, rules } = await import(pathToFileURL(`${dir}/www/pkg/web.js`).href);
initSync({ module: readFileSync(`${dir}/www/pkg/web_bg.wasm`) });
const SIZES = JSON.parse(sizes());
const sum = (b) => (b ?? []).reduce((a, x) => a + x, 0);
for (const map of maps) {
  const [size, seed] = map.split(':');
  const sim = new Sim(Number(seed), SIZES.find((s) => s.name === size).radius);
  while (!sim.ended()) sim.act('{"type":"endTurn"}');
  const L = JSON.parse(sim.layout());
  const civ = Object.keys(JSON.parse(sim.view()).civs).map(Number)[Number(idx) - 1];
  sim.act(JSON.stringify({ type: 'chooseCiv', civ }));
  const order = (o) => JSON.stringify({ type: 'order', civ, order: o });
  sim.act('{"type":"setKeep","food":0}');
  sim.act(`{"type":"setGift","food":${JSON.parse(rules()).gift_max}}`);
  const R = { map, marches: [], offBy: 0, raises: 0, raiseBad: [], hungryGave: [], armyTurns: 0, hungry: 0, routeNull: 0 };
  let march = null, rng = 7;
  for (let t = 0; t < Number(turnsArg); t++) {
    let v = JSON.parse(sim.view());
    if (v.phase !== 'main') break;
    const armies = Object.values(v.units).filter((u) => u.civ === civ && u.kind === 'camp');
    if (!armies.length) {
      march = null;
      for (let n = 3; n > 0; n--) {
        const a = order({ type: 'raise', n });
        if (sim.check(a)) continue;
        const adds = JSON.parse(sim.raiseAdds(a));
        sim.act(a);
        const u = Object.values(JSON.parse(sim.view()).units).find((u) => u.civ === civ && u.kind === 'camp');
        R.raises++; if (adds.obsidian_attack > 0) R.obs = (R.obs ?? 0) + 1;
        if (Math.abs(u.attack - adds.attack) > 0.01 || Math.abs(u.defence - adds.defence) > 0.01) R.raiseBad.push({ t: v.turn, adds, got: [u.attack, u.defence] });
        break;
      }
    } else {
      const u = armies[0];
      if (!march && (u.dest == null || u.dest === u.tile)) {
        const homes = Object.values(v.clans).filter((k) => k.civ !== civ);
        for (let tries = 0; tries < 30 && !march; tries++) {
          rng = (rng * 48271) % 2147483647;
          const k = homes[rng % homes.length];
          const dist = (Math.abs(L.q[k.home] - L.q[u.tile]) + Math.abs(L.r[k.home] - L.r[u.tile]) + Math.abs(L.q[k.home] + L.r[k.home] - L.q[u.tile] - L.r[u.tile])) / 2;
          if (dist < 3 || dist > 8) continue;
          const a = order({ type: 'move', unit: u.id, to: k.home });
          if (sim.check(a)) continue;
          sim.act(a);
          const r = JSON.parse(sim.route(u.id));
          if (!r) { R.routeNull++; continue; }
          march = { trace: [], id: u.id, to: k.home, said: r.turns, days: r.cost, at: v.turn, hungry: 0, beasts: u.beasts ?? 0 };
        }
      }
    }
    try { sim.act('{"type":"endTurn"}'); } catch (e) { break; }
    v = JSON.parse(sim.view());
    for (const u of Object.values(v.units)) {
      if (u.civ !== civ || u.kind !== 'camp') continue;
      R.armyTurns++;
      if (!u.hungry) continue;
      R.hungry++;
      if (!u.draws_on) continue;
      const c = v.civs[civ];
      const st = c.capital === u.draws_on.tile ? c : (v.settlements ?? []).find((s) => s.tile === u.draws_on.tile);
      if (!st?.ledger) continue;
      const gave = -sum(st.ledger.gift), left = sum(st.store.slice(0, 5));
      const brought = u.came?.brought ?? 0, could = Math.min(u.line?.carry ?? u.eats, u.eats);
      if (gave > 1e-6 && brought < could - 0.01 && left < could - brought) R.hungryGave.push({ t: v.turn, gave: +gave.toFixed(2), left: +left.toFixed(2), eats: u.eats, brought: +brought.toFixed(2), carry: u.line?.carry });
    }
    if (march) {
      const u = v.units[march.id];
      if (!u) march = null;
      else {
        march.hungry += u.hungry ? 1 : 0;
        march.trace.push([v.turn, u.tile, u.dest, u.people, u.banked, JSON.parse(sim.route(u.id))?.turns ?? null, u.cut_by ?? null, v.contested?.includes(u.tile) ?? false, u.beasts ?? 0]);
        const took = v.turn - march.at;
        if (u.tile === march.to) { R.marches.push({ said: march.said, took, days: +march.days.toFixed(2), hungry: march.hungry, to: march.to, trace: march.trace }); march = null; }
        else if (u.dest !== march.to || took > march.said + 6) { R.marches.push({ said: march.said, took: `gave up at ${took} dest ${u.dest}`, hungry: march.hungry, to: march.to, trace: march.trace }); march = null; }
      }
    }
  }
  R.offBy = R.marches.filter((m) => m.said !== m.took).length;
  R.marches = { n: R.marches.length, exact: R.marches.length - R.offBy, off: R.marches.filter((m) => m.said !== m.took && m.hungry === 0).slice(0, 4) };
  R.hungryGave = R.hungryGave.slice(0, 5);
  console.log(JSON.stringify(R));
}
