// D5: every legal raise (new army and into each army, each fighter, 1..4) from the positions of saved games:
// the preview against the army after. Usage: node raise.mjs ENGINE_DIR save.json…
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const [dir, ...saves] = process.argv.slice(2);
const { initSync, Sim } = await import(pathToFileURL(`${dir}/www/pkg/web.js`).href);
initSync({ module: readFileSync(`${dir}/www/pkg/web_bg.wasm`) });
for (const f of saves) {
  const full = JSON.parse(readFileSync(f, 'utf8'));
  let tried = 0, obs = 0; const bad = [];
  for (let cut = full.log.length; cut > 0 && cut > full.log.length - 200; cut -= 4) {
    const text = JSON.stringify({ ...full, log: full.log.slice(0, cut) });
    let sim; try { sim = Sim.load(text); } catch { continue; }
    const v = JSON.parse(sim.view());
    if (v.phase !== 'main' || v.player == null) continue;
    const armies = Object.values(v.units).filter((u) => u.civ === v.player && u.kind === 'camp');
    for (const into of [null, ...armies.map((u) => u.id)]) for (const fighter of ['warrior', 'archer', 'horseman']) for (const n of [1, 3]) {
      const order = { type: 'raise', n, ...(fighter === 'warrior' ? {} : { fighter }), ...(into == null ? {} : { into }) };
      const a = JSON.stringify({ type: 'order', civ: v.player, order });
      if (sim.check(a)) continue;
      const s2 = Sim.load(text);
      const adds = JSON.parse(s2.raiseAdds(a));
      const before = into == null ? { attack: 0, defence: 0 } : v.units[into];
      s2.act(a);
      const after = JSON.parse(s2.view()).units;
      const u = into == null ? Object.values(after).find((x) => x.civ === v.player && x.kind === 'camp' && !v.units[x.id]) : after[into];
      tried++; if (adds.obsidian_attack > 0) obs++;
      if (!u || Math.abs(u.attack - before.attack - adds.attack) > 0.01 || Math.abs(u.defence - before.defence - adds.defence) > 0.01)
        bad.push({ turn: v.turn, order, adds, got: u && [u.attack - before.attack, u.defence - before.defence] });
    }
  }
  console.log(f.split('/').pop(), 'raises', tried, 'with obsidian', obs, 'mismatch', bad.length, JSON.stringify(bad.slice(0, 3)));
}
