// The grader's entry. `node relay/grade/grade.mjs rules --bench DIR --engine DIR [--out DIR]` runs a
// benchmark's engine rule checks on a build's wasm (`ENGINE/www/pkg`, from `engine/build-web.sh`) and
// prints one JSON line a check, then one with the line verdicts. Later steps add page, puzzles, matches, results.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { load } from './sim.mjs';
import { runRules } from './rules.mjs';

function args(argv) {
  const o = { _: [] };
  for (let i = 0; i < argv.length; i++) {
    if (argv[i].startsWith('--')) o[argv[i].slice(2)] = argv[++i];
    else o._.push(argv[i]);
  }
  return o;
}

const COMMANDS = {
  async rules(o) {
    const mod = await load(o.engine);
    const { results, lines } = runRules(mod, resolve(o.bench));
    for (const r of results) console.log(JSON.stringify(r));
    console.log(JSON.stringify({ lines }));
    if (o.out) {
      mkdirSync(o.out, { recursive: true });
      writeFileSync(join(o.out, 'rules.json'), JSON.stringify({ results, lines }, null, 2) + '\n');
    }
  },
};

const o = args(process.argv.slice(2));
const cmd = COMMANDS[o._[0]];
if (!cmd || !o.bench || !o.engine) {
  console.error(`usage: node grade.mjs ${Object.keys(COMMANDS).join('|')} --bench DIR --engine DIR [--out DIR]`);
  process.exit(2);
}
await cmd(o);
