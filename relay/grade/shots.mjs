// A screenshot of each puzzle's position on a build's page, for the owner's sheet: `node shots.mjs --bench DIR --engine DIR --out DIR [--only ids]`
// stages the position (the page's `game.stage`), selects the first army of the AI's civ and shoots the page, as `<out>/<id>.png`.
import { pathToFileURL } from 'node:url';
import { join, resolve } from 'node:path';
import { mkdirSync, readFileSync } from 'node:fs';
import { PageRun } from './page.mjs';

const o = {};
for (let i = 2; i < process.argv.length; i += 2) o[process.argv[i].slice(2)] = process.argv[i + 1];
const bench = resolve(o.bench);
const out = resolve(o.out);
mkdirSync(out, { recursive: true });
const { open } = await import(pathToFileURL(join(resolve(o.engine), 'www', 'play.mjs')).href);
const { puzzles } = JSON.parse(readFileSync(join(bench, 'puzzles.json'), 'utf8'));
const only = o.only ? o.only.split(',') : null;
for (const pz of puzzles.filter((p) => !only || only.includes(p.id))) {
  const page = await open('');
  try {
    const run = new PageRun(page, JSON.parse(readFileSync(join(bench, 'bench.json'), 'utf8')), bench, out, pz.id);
    await run.stage(pz.position);
    const v = await run.view();
    const red = Object.values(v.civs).find((c) => c.name === pz.ai)?.id;
    const army = Object.values(v.units).filter((u) => u.kind === 'camp' && u.civ === red).sort((a, b) => a.id - b.id)[0];
    if (army) await run.select(`unit:${army.id}`, army.tile).catch(() => {});
    await page.shot(join(out, `${pz.id}.png`), 0.6);
    console.log(`${pz.id} ok`);
  } catch (e) {
    console.log(`${pz.id} ERR ${String(e.message).slice(0, 120)}`);
  } finally {
    await page.close().catch(() => {});
  }
}
