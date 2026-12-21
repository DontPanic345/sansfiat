// The grader's entry. `node relay/grade/grade.mjs rules --bench DIR --engine DIR [--out DIR]` runs a
// benchmark's engine rule checks on a build's wasm (`ENGINE/www/pkg`, from `engine/build-web.sh`) and
// prints one JSON line a check, then one with the line verdicts. Later steps add page, puzzles, matches, results.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { load } from './sim.mjs';
import { runRules } from './rules.mjs';
import { runPage } from './page.mjs';
import { runCli } from './cli.mjs';
import { runPuzzles } from './puzzles.mjs';
import { runMatches } from './matches.mjs';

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
  async page(o) {
    const out = o.out ?? '.';
    const { results, lines, groups } = await runPage(resolve(o.engine), resolve(o.bench), resolve(out), o.only ? o.only.split(',') : null);
    for (const r of results) console.log(JSON.stringify(r));
    console.log(JSON.stringify({ lines, groups }));
    console.log(JSON.stringify({ note: 'P10: see puzzles and matches' }));
    if (o.out) {
      mkdirSync(o.out, { recursive: true });
      writeFileSync(join(o.out, 'page.json'), JSON.stringify({ results, lines, groups }, null, 2) + '\n');
    }
  },
  async puzzles(o) {
    const mod = await load(o.engine);
    const { results, summary } = runPuzzles(mod, resolve(o.bench), o.only ? o.only.split(',') : null);
    for (const r of results) console.log(JSON.stringify(r));
    console.log(JSON.stringify({ puzzles: summary }));
    if (summary.note) console.log(summary.note);
    if (o.out) {
      mkdirSync(o.out, { recursive: true });
      writeFileSync(join(o.out, 'puzzles.json'), JSON.stringify({ results, summary }, null, 2) + '\n');
    }
  },
  async matches(o) {
    const res = await runMatches({ bench: o.bench, engine: o.engine, out: o.out, head: o.head, matchesOnly: o['matches-only'] !== undefined, salts: o.salts ? o.salts.split(',').map(Number) : undefined, after: o.after ? Number(o.after) : undefined });
    const { readings, ...rest } = res;
    console.log(JSON.stringify(rest));
    for (const c of readings?.checks ?? []) console.log(JSON.stringify({ supporting: true, ...c }));
    if (readings?.error) console.log(JSON.stringify({ supporting: true, error: readings.error }));
    console.log(JSON.stringify({ summary: summary(res) }));
  },
  async cli(o) {
    const cli = resolve(o.cli ?? join(o.engine, 'target/release/sansfiat'));
    const results = runCli(cli, resolve(o.bench), o.out ? resolve(o.out) : null, o.only ? o.only.split(',') : null, o.sweep ? resolve(o.sweep) : null);
    for (const r of results) console.log(JSON.stringify(r));
    if (o.out) {
      mkdirSync(o.out, { recursive: true });
      writeFileSync(join(o.out, 'cli.json'), JSON.stringify({ results }, null, 2) + '\n');
    }
  },
};

function summary(r) {
  const m = r.matches;
  const d7 = (r.readings?.d7 ?? []).map((c) => `${c.reads} ${typeof c.value === 'number' ? c.value.toFixed(3) : c.value} (${c.verdict})`).join('; ');
  const rating = r.notPlayed ?? (m?.rating == null ? 'no games' : `rating ${m.rating} [${m.lo}, ${m.hi}], Elo ${m.elo} [${m.eloLo}, ${m.eloHi}], ${m.games} games, ${m.ties} of ${m.pairs} pairs tied`);
  return `matches: ${rating}; D7 (supporting): ${d7 || 'not read'}; ${r.minutes} min`;
}

const o = args(process.argv.slice(2));
const cmd = COMMANDS[o._[0]];
if (!cmd || !o.bench || !o.engine) {
  console.error(`usage: node grade.mjs ${Object.keys(COMMANDS).join('|')} --bench DIR --engine DIR [--out DIR]`);
  process.exit(2);
}
await cmd(o);
