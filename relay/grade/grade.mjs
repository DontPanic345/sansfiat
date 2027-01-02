// The grader's entry. `node relay/grade/grade.mjs rules --bench DIR --engine DIR [--out DIR]` runs a
// benchmark's engine rule checks on a build's wasm (`ENGINE/www/pkg`, from `engine/build-web.sh`) and
// prints one JSON line a check, then one with the line verdicts. Later steps add page, puzzles, matches, results.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { load } from './sim.mjs';
import { runRules } from './rules.mjs';
import { runPage } from './page.mjs';
import { runCli, smallSweep } from './cli.mjs';
import { runPuzzles } from './puzzles.mjs';
import { runMatches } from './matches.mjs';
import { spawnSync } from 'node:child_process';
import { apply as applyDecoy } from './decoys.mjs';
import { buildResults, writeResults, loadAgreement } from './results.mjs';
import { readFileSync, existsSync } from 'node:fs';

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
    const { results, summary } = await runPuzzles(resolve(o.engine), resolve(o.bench), o.only ? o.only.split(',') : null);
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
  /** Applies a patch and a decoy to a head's checkout, as the jobs that build or review it do. */
  async prepare(o) {
    if (o.patch) {
      const r = spawnSync('git', ['-C', resolve(o.head), 'apply', resolve(o.patch)], { encoding: 'utf8' });
      if (r.status !== 0) throw new Error(`the patch doesn't apply: ${r.stderr.trim()}`);
    }
    if (o.decoy && o.decoy !== 'none') applyDecoy(o.decoy, join(resolve(o.head), 'engine'));
  },
  /** Cuts the sweep's maps to the small ones in a head's checkout, after its page is built and before its CLI is. */
  async 'small-sweep'(o) {
    console.log(smallSweep(join(resolve(o.head), 'engine')) ? 'the sweep plays the small maps' : 'the map list is not where it was: the sweep plays them all');
  },
  /** Joins the parts of a run (`--parts DIR`, a folder a part) into its results folder. */
  async results(o) {
    const bench = JSON.parse(readFileSync(join(o.bench, 'bench.json'), 'utf8'));
    const jobs = o.jobs && existsSync(o.jobs) ? JSON.parse(readFileSync(o.jobs, 'utf8')) : null;
    const note = o['local-models'] ? readFileSync(o['local-models'], 'utf8') : undefined;
    const built = buildResults({ bench, parts: resolve(o.parts), head: o.head, patch: o.patch, decoy: o.decoy, run: o.run, jobs, models: o.models, agree: loadAgreement(o.bench), localModels: note });
    writeResults(resolve(o.out), built, resolve(o.parts));
    console.log(built.md);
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
const needs = { prepare: ['head'], 'small-sweep': ['head'], results: ['bench', 'parts', 'head', 'out'] }[o._[0]] ?? ['bench', 'engine'];
if (!cmd || needs.some((k) => !o[k])) {
  console.error(`usage: node grade.mjs ${Object.keys(COMMANDS).join('|')} --bench DIR --engine DIR [--out DIR] (prepare: --head DIR [--patch FILE] [--decoy NAME]; small-sweep: --head DIR; results: --bench --parts --head --out [--patch --decoy --jobs --run --models])`);
  process.exit(2);
}
try {
  await cmd(o);
} catch (e) {
  console.error(e.message);
  process.exit(1);
}
