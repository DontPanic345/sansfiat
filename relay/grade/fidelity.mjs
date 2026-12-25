// How well the copy of a pick plays like the pick: `node fidelity.mjs ENGINE_DIR SIZE:SEED… [--turns 50]`
// plays the real pick and its copy (pick.mjs) all on the AI and prints a table of total clan people and
// starving clans every 10 turns.
import { load } from './sim.mjs';
import { copyPickWith } from './pick.mjs';

const args = process.argv.slice(2);
const turns = args.includes('--turns') ? Number(args[args.indexOf('--turns') + 1]) : 50;
const [engineDir, ...maps] = args.filter((a, i) => a !== '--turns' && args[i - 1] !== '--turns');
const mod = await load(engineDir);
const sum = (sim) => {
  const clans = Object.values(JSON.parse(sim.state()).clans);
  return { people: clans.reduce((s, c) => s + c.people, 0), starving: clans.filter((c) => c.starving).length };
};
console.log('| Map | Turn | Pick people | Copy people | Off | Pick starving | Copy starving |');
console.log('|---|---|---|---|---|---|---|');
for (const m of maps) {
  const [size, seed] = m.split(':');
  const r = copyPickWith(mod, size, Number(seed));
  if (r.error) throw new Error(r.error);
  const real = r.sim;
  const copy = mod.Sim.stage(JSON.stringify(r.spec));
  for (const s of [real, copy]) if (s.phase() === 'choose') s.act('{"type":"chooseCiv","civ":null}');
  for (let t = 0; t <= turns; t++) {
    if (t % 10 === 0 && t > 0) {
      const [a, b] = [sum(real), sum(copy)];
      const off = ((b.people - a.people) / a.people) * 100;
      console.log(`| ${size} ${seed} | ${t} | ${a.people.toFixed(0)} | ${b.people.toFixed(0)} | ${off >= 0 ? '+' : ''}${off.toFixed(1)}% | ${a.starving} | ${b.starving} |`);
    }
    real.act('{"type":"endTurn"}');
    copy.act('{"type":"endTurn"}');
  }
}
