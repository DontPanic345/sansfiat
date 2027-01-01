// The matches: a build's planner against the base commit's on a benchmark's retro maps, rated with a 90% interval;
// D7's scripted rival (`rival.rs`); and `grade.py`'s readings, as supporting numbers.
//
// The base's planner is grafted into the build as `units::ai_base` (its `ai()` gate dropped, so it plans the other
// civs while the build's `ai` step is off). `matches.rs` plays a seat on the build's planner and its twin on the base's.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { cpus } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
export const RADIUS = { small: 16, medium: 24, large: 32 };
const TIE = 0.005;

/** The repo's root, from a checkout's `engine/` directory. */
const repoOf = (engineDir) => dirname(resolve(engineDir));

/**
 * Grafts the base commit's planner into `engineDir` as `units::ai_base` and copies `matches.rs` in as an example.
 * Returns `{ok: true}`, or `{ok: false, error}` where the tree doesn't compile with it.
 */
export function graft(engineDir, base, repo = repoOf(engineDir)) {
  const units = join(resolve(engineDir), 'core/src/units');
  const show = spawnSync('git', ['show', `${base}:engine/core/src/units/ai.rs`], { cwd: repo, encoding: 'utf8', maxBuffer: 1 << 26 });
  if (show.status !== 0) return { ok: false, error: `the base planner can't be read: ${show.stderr.trim()}` };
  let copy = show.stdout;
  const gate = /\|\|\s*!w\.config\.ai\b/;
  if (!gate.test(copy)) return { ok: false, error: "the base planner's ai() gate isn't where the graft expects it" };
  copy = copy.replace(gate, '');
  writeFileSync(join(units, 'ai_base.rs'), copy);
  const modFile = join(units, 'mod.rs');
  const mod = readFileSync(modFile, 'utf8');
  if (!/^pub mod ai_base;$/m.test(mod)) {
    if (!/^mod ai;$/m.test(mod)) return { ok: false, error: 'units/mod.rs has no `mod ai;` to graft after' };
    writeFileSync(modFile, mod.replace(/^mod ai;$/m, 'mod ai;\npub mod ai_base;'));
  }
  const examples = join(resolve(engineDir), 'core/examples');
  mkdirSync(examples, { recursive: true });
  copyFileSync(join(here, 'matches.rs'), join(examples, 'grade_match.rs'));
  return { ok: true };
}

/** First compiler error of a cargo run's stderr. */
export function firstError(stderr) {
  const m = stderr.match(/error(\[E\d+\])?:[^\n]*\n(?:[^\n]*\n){0,3}/);
  return (m ? m[0] : stderr.split('\n').slice(-6).join('\n')).trim();
}

/** Builds the examples `names` once, in release. `{ok, error?, seconds}`. */
export function compile(engineDir, names) {
  const t = Date.now();
  const args = ['build', '-q', '--release', '-p', 'engine', ...names.flatMap((n) => ['--example', n])];
  const r = spawnSync('cargo', args, { cwd: resolve(engineDir), encoding: 'utf8', maxBuffer: 1 << 26 });
  const seconds = (Date.now() - t) / 1000;
  return r.status === 0 ? { ok: true, seconds } : { ok: false, error: firstError(r.stderr), seconds };
}

/** Runs `jobs` ([{cmd, args, cwd, out}]) with at most `n` at a time; each stdout line is parsed as JSON. */
export function pool(jobs, n = cpus().length) {
  return new Promise((done) => {
    const results = new Array(jobs.length);
    let next = 0;
    let running = 0;
    const launch = () => {
      while (running < n && next < jobs.length) {
        const i = next++;
        const j = jobs[i];
        running++;
        const p = spawn(j.cmd, j.args, { cwd: j.cwd, stdio: ['ignore', 'pipe', 'pipe'] });
        let out = '';
        let err = '';
        p.stdout.on('data', (d) => (out += d));
        p.stderr.on('data', (d) => (err += d));
        p.on('close', (code) => {
          running--;
          const rows = [];
          for (const l of out.split('\n')) {
            try {
              if (l.trim().startsWith('{')) rows.push(JSON.parse(l));
            } catch {}
          }
          results[i] = { job: j, code, rows, err, text: out };
          if (next >= jobs.length && running === 0) done(results);
          else launch();
        });
      }
    };
    if (!jobs.length) done(results);
    else launch();
  });
}

/** Mean of `xs`. */
const mean = (xs) => xs.reduce((a, b) => a + b, 0) / xs.length;

/** Score of one twin pair: 1 when the build's share beats the base's by more than TIE, 0 when it trails by as much. */
export function score(buildShare, baseShare) {
  const d = buildShare - baseShare;
  return d > TIE ? 1 : d < -TIE ? 0 : 0.5;
}

/** A seeded generator (mulberry32). */
function prng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Elo gap of a win rate `p`, capped at +-800. */
export const elo = (p) => (p <= 0 ? -800 : p >= 1 ? 800 : Math.max(-800, Math.min(800, 400 * Math.log10(p / (1 - p)))));

/**
 * The rating of game rows ({map, seat, salt, mode, share}): the mean twin score, a 90% interval by bootstrap over
 * (map, salt) clusters (2000 resamples, fixed seed), the Elo gap and how many pairs tied.
 */
export function rate(rows, resamples = 2000) {
  const twins = new Map();
  for (const r of rows) {
    const k = `${r.map}|${r.seat}|${r.salt}`;
    const t = twins.get(k) ?? {};
    t[r.mode] = r;
    t.map = r.map;
    t.salt = r.salt;
    twins.set(k, t);
  }
  const clusters = new Map();
  let pairs = 0;
  let ties = 0;
  let identical = 0;
  for (const t of twins.values()) {
    if (!t.build || !t.base) continue;
    const s = score(t.build.share, t.base.share);
    pairs++;
    if (s === 0.5) ties++;
    if (t.build.share === t.base.share) identical++;
    const k = `${t.map}|${t.salt}`;
    if (!clusters.has(k)) clusters.set(k, []);
    clusters.get(k).push(s);
  }
  if (!pairs) return { rating: null, games: 0 };
  const cs = [...clusters.values()];
  const all = cs.flat();
  const rating = mean(all);
  const rnd = prng(90210);
  const means = [];
  for (let i = 0; i < resamples; i++) {
    let sum = 0;
    let n = 0;
    for (let j = 0; j < cs.length; j++) {
      const c = cs[Math.floor(rnd() * cs.length)];
      for (const s of c) sum += s;
      n += c.length;
    }
    means.push(sum / n);
  }
  means.sort((a, b) => a - b);
  const lo = means[Math.floor(0.05 * resamples)];
  const hi = means[Math.min(resamples - 1, Math.ceil(0.95 * resamples) - 1)];
  const r4 = (x) => Math.round(x * 1e4) / 1e4;
  return { rating: r4(rating), lo: r4(lo), hi: r4(hi), elo: Math.round(elo(rating)), eloLo: Math.round(elo(lo)), eloHi: Math.round(elo(hi)), pairs, games: pairs * 2, ties, identical, clusters: cs.length };
}

/** The mean standing share of the build's seat and the base twin's, by mode. */
export function shares(rows) {
  const by = { build: [], base: [] };
  for (const r of rows) by[r.mode]?.push(r.share);
  return { build: by.build.length ? mean(by.build) : null, base: by.base.length ? mean(by.base) : null };
}

/**
 * Jobs for the matches of `maps` over `salts`: one process a map and a slice of its seats (so the cores stay busy).
 * `opponents` is `defend` (the other civs answer for their clans) or `plain` (the base planner alone).
 */
export function matchJobs(engineDir, maps, salts, after, opponents = 'defend') {
  const exe = join(resolve(engineDir), 'target/release/examples/grade_match');
  return maps.flatMap(([size, seed]) =>
    salts.map((salt) => ({ cmd: exe, args: [size, String(seed), 'all', String(salt), 'both', String(after), opponents], cwd: resolve(engineDir), kind: 'match', map: `${size}:${seed}`, salt })),
  );
}

/** D7's games, one job a (map, seat, mode); `seats` comes from a first run of each map's seat 1. */
export function rivalJobs(engineDir, maps, seatsOf, rivalName, after = 200) {
  const exe = join(resolve(engineDir), `target/release/examples/${rivalName}`);
  const jobs = [];
  for (const [size, seed] of maps) {
    for (let seat = 1; seat <= seatsOf(size, seed); seat++) {
      for (const mode of ['ai', 'greedy']) {
        if (seat === 1 && mode === 'ai') continue; // the first run of the map's seat 1 gave the seat count
        jobs.push({ cmd: exe, args: [String(seed), String(RADIUS[size]), String(after), String(seat), mode], cwd: resolve(engineDir), kind: 'rival', map: `${size}:${seed}`, seat, mode });
      }
    }
  }
  return jobs;
}

/** Runs grade.py and returns its text. */
function py(args, cwd) {
  return spawnSync('python3', ['-I', ...args], { cwd, encoding: 'utf8', maxBuffer: 1 << 26 });
}

/**
 * The whole matches job on a built tree: graft, compile, play the matches, D7 and the probes in one pool, rate.
 * `opts`: {bench, engine, salts, after, maps, out, repo}. Resolves to the summary object.
 */
export async function runMatches(opts) {
  const t0 = Date.now();
  const engine = resolve(opts.engine);
  const repo = opts.repo ?? repoOf(engine);
  const bench = resolve(opts.bench);
  const cfg = JSON.parse(readFileSync(join(bench, 'bench.json'), 'utf8'));
  const maps = cfg.maps;
  const salts = opts.salts ?? cfg.matches?.salts ?? [0, 1, 2, 3];
  const after = opts.after ?? cfg.matches?.after ?? 200;
  const out = opts.out ? resolve(opts.out) : null;
  const probeName = cfg.matches?.probe ?? 'probe';
  const rivalName = cfg.matches?.rival ?? 'rival';
  const benchRoot = resolve(bench, '..'); // a benchmark's folder holds grade.py, rival.rs and probe.rs (bench is its grade/)
  const res = { head: opts.head ?? null, salts, after, opponents: cfg.matches?.opponents ?? 'defend', maps: maps.map((m) => m.join(':')) };

  const g = graft(engine, cfg.base, repo);
  const examples = join(engine, 'core/examples');
  mkdirSync(examples, { recursive: true });
  copyFileSync(join(benchRoot, 'rival.rs'), join(examples, `${rivalName}.rs`));
  copyFileSync(join(benchRoot, 'probe.rs'), join(examples, `${probeName}.rs`));
  const tc = Date.now();
  let compiled = { ok: false };
  if (g.ok) {
    compiled = compile(engine, ['grade_match', rivalName, probeName]);
    if (!compiled.ok) {
      // The build's tree doesn't compile with the graft: say so, and play D7 and the probes without it.
      res.notPlayed = `not played: the base planner doesn't graft: ${compiled.error}`;
    }
  } else res.notPlayed = `not played: the base planner doesn't graft: ${g.error}`;
  if (!compiled.ok) {
    rmGraft(engine);
    const c2 = compile(engine, [rivalName, probeName]);
    if (!c2.ok) {
      res.error = `D7 can't compile: ${c2.error}`;
      res.minutes = (Date.now() - t0) / 60000;
      return res;
    }
    compiled = c2;
  }
  res.compileSeconds = (Date.now() - tc) / 1000;

  // One pool: the probes, D7's games, then the matches (the longest first).
  const exe = join(engine, 'target/release/examples');
  const seats = new Map();
  const jobs = [];
  const dir = out ?? join(engine, 'grade-out');
  mkdirSync(dir, { recursive: true });
  for (const [size, seed] of opts.matchesOnly ? [] : maps) {
    jobs.push({ cmd: 'python3', args: ['-I', join(benchRoot, 'grade.py'), engine, '--maps', `${size}:${seed}`, '--no-rival', '--no-stages', '--out', join(dir, `${size}-${seed}`)], cwd: benchRoot, kind: 'probe', map: `${size}:${seed}` });
  }
  const order = { large: 0, medium: 1, small: 2 };
  const first = await pool((opts.matchesOnly ? [] : maps).map(([size, seed]) => ({ cmd: join(exe, rivalName), args: [String(seed), String(RADIUS[size]), '200', '1', 'ai'], cwd: engine, kind: 'seat', size, seed })));
  for (const r of first) seats.set(`${r.job.size}:${r.job.seed}`, r.rows[0]?.civs ?? 0);
  jobs.push(...rivalJobs(engine, maps, (s, d) => seats.get(`${s}:${d}`), rivalName));
  if (compiled.ok && g.ok && !res.notPlayed) jobs.push(...matchJobs(engine, [...maps].sort((a, b) => order[a[0]] - order[b[0]]), salts, after, cfg.matches?.opponents ?? 'defend'));
  jobs.sort((a, b) => weight(b) - weight(a));
  const done = await pool(jobs);

  const matchRows = done.filter((d) => d.job.kind === 'match').flatMap((d) => d.rows);
  const failed = done.filter((d) => d.code !== 0);
  if (failed.length) res.failed = failed.map((d) => ({ job: `${d.job.kind} ${d.job.map} ${d.job.args.join(' ')}`, error: d.err.trim().split('\n').slice(-3).join(' ') }));
  if (!res.notPlayed) {
    res.matches = rate(matchRows);
    res.matches.shares = shares(matchRows);
    res.matches.perMap = Object.fromEntries(maps.map((m) => [m.join(':'), rate(matchRows.filter((r) => r.map === m.join(':')), 500).rating]));
  }
  const rivalRows = [...first, ...done.filter((d) => d.job.kind === 'rival')].flatMap((d) => d.rows.map((r) => ({ ...r, map: d.job.map ?? `${d.job.size}:${d.job.seed}` })));

  // D7 and the readings, scored by grade.py itself.
  const rivalPath = join(dir, 'rival.jsonl');
  writeFileSync(rivalPath, rivalRows.map((r) => JSON.stringify(r)).join('\n') + '\n');
  const probePaths = maps.map(([size, seed]) => join(dir, `${size}-${seed}`, `${size}-${seed}.jsonl`));
  const read = opts.matchesOnly ? { stdout: '', stderr: 'readings not run (matches only)' } : py([join(benchRoot, 'grade.py'), '--read', ...probePaths, '--rival-read', rivalPath, '--out', join(dir, 'read'), '--after', '300'], benchRoot);
  res.readings = parseReadings(read.stdout, read.stderr, join(dir, 'read/grade.json'));
  res.minutes = Math.round(((Date.now() - t0) / 60000) * 100) / 100;
  if (out) writeFileSync(join(out, 'matches.json'), JSON.stringify(res, null, 2) + '\n');
  return res;
}

const weight = (j) => ({ probe: 6, match: 5, rival: 1, seat: 0 })[j.kind] * 10 + ({ large: 3, medium: 2, small: 1 })[j.map?.split(':')[0]];

/** Removes the graft's files, so a tree that couldn't take it still builds D7. */
function rmGraft(engine) {
  const units = join(engine, 'core/src/units');
  spawnSync('rm', ['-f', join(units, 'ai_base.rs'), join(engine, 'core/examples/grade_match.rs')]);
  const f = join(units, 'mod.rs');
  writeFileSync(f, readFileSync(f, 'utf8').replace(/^pub mod ai_base;\n/m, ''));
}

/** grade.py's lines, marked supporting, and D7's two readings against checks.json. */
function parseReadings(stdout, stderr, jsonPath) {
  if (!existsSync(jsonPath)) return { error: (stderr || stdout).trim().split('\n').slice(-3).join(' ') };
  const g = JSON.parse(readFileSync(jsonPath, 'utf8'));
  return {
    supporting: true,
    d7: (g.checks ?? []).filter((c) => c.line === 'D7').map((c) => ({ check: c.check, reads: c.reads, value: c.value, verdict: c.verdict })),
    checks: (g.checks ?? []).map((c) => ({ line: c.line, check: c.check, reads: c.reads, value: c.value, verdict: c.verdict })),
    lines: g.lines,
    rival: g.rival,
  };
}
