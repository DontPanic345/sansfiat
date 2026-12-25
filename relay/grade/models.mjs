// The two model steps of the grader: `node relay/grade/models.mjs review|look ...`. The workflow's `review` and `look`
// jobs run exactly these, and so can anyone locally (CLAUDE_CODE_OAUTH_TOKEN or a signed-in `claude`).
//   review --bench DIR --head DIR --out DIR     Opus medium reads the build's change, blind: out/review.md
//   look   --bench DIR --build DIR --base DIR --out DIR   Sonnet low rates the build's screenshots: out/look.jsonl
// `--head` is the build's checkout with the patch and decoy applied; `--build` is the page job's folder (page.json, shots/),
// `--base` the base's own results folder (shots/). No branch, issue, arm or decoy name reaches either model.
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const readJson = (p) => JSON.parse(readFileSync(p, 'utf8'));
const CLAUDE = () => process.env.CLAUDE_BIN ?? 'claude';

/** Takes a benchmark's number and branch names out of a text, so a model reads the rules and not the arm. */
export const blind = (text) =>
  text
    .replace(/\bthe #\d+ benchmark/gi, 'the benchmark')
    .replace(/#\d+/g, 'the benchmark')
    .replace(/\b(relay|bench|grade|issue)\/[\w./-]+/g, 'the build');

/** `claude -p` with the model and effort, the prompt on stdin, only the read tools. Returns `{text, minutes, error?}`. */
export function ask(prompt, { model, effort, cwd, tools = 'Read,Grep,Glob', timeout = 10 * 60_000 }) {
  if (process.env.GRADE_DRY) {
    // GRADE_DRY=1 stops before the model: the folder is kept beside its prompt, for a run by other means.
    writeFileSync(join(cwd, 'prompt.txt'), `${model} ${effort}\n\n${prompt}`);
    return { text: '', minutes: 0, dry: cwd };
  }
  const t0 = Date.now();
  const r = spawnSync(CLAUDE(), ['-p', '--model', model, '--effort', effort, '--allowedTools', tools, '--disallowedTools', 'Bash,Edit,Write,NotebookEdit,WebFetch,WebSearch,Task,Agent'], {
    cwd,
    input: prompt,
    encoding: 'utf8',
    timeout,
    maxBuffer: 64 << 20,
  });
  const minutes = Math.round(((Date.now() - t0) / 60000) * 100) / 100;
  if (r.status !== 0 || r.error) return { text: r.stdout ?? '', minutes, error: (r.error?.message ?? r.stderr ?? 'claude failed').trim().slice(-400) };
  return { text: r.stdout, minutes };
}

/** The review's prompt: code-review.md's own, with the patch under its blind name and the score asked for as a line. */
export function reviewPrompt(benchRoot, base) {
  const md = readFileSync(join(benchRoot, 'code-review.md'), 'utf8');
  const fenced = md.split('## The prompt')[1].match(/```\n([\s\S]*?)```/)[1];
  return `${blind(fenced.replace('blind/CODE.patch', 'blind/change.patch').replace(/issue\.md's/g, "issue-lines.md's").replace(/\n/g, ' ').replace(/ {2,}/g, ' ').trim())}

The base tree is in base/. Read code-review.md and issue-lines.md in this folder. When you are done, end review.md with one line,
\`Score: N/6\`, N being strong 2, some 1, none 0 over items 1 to 3, lowered as code-review.md's score section says. Print review.md
as your whole answer.
`.replace(`fe5fe53`, base);
}

export function review({ bench, head, out }) {
  const benchDir = resolve(bench);
  const cfg = readJson(join(benchDir, 'bench.json'));
  const root = mkdtempSync(join(tmpdir(), 'grade-review-'));
  try {
    const git = (...a) => spawnSync('git', ['-C', resolve(head), ...a], { encoding: 'utf8', maxBuffer: 256 << 20 });
    const diff = git('diff', '--no-color', cfg.base, '--', ...cfg.patch);
    if (diff.status !== 0) return { error: `git diff: ${diff.stderr.trim()}` };
    mkdirSync(join(root, 'blind'));
    writeFileSync(join(root, 'blind/change.patch'), diff.stdout);
    mkdirSync(join(root, 'base'));
    const tar = spawnSync('sh', ['-c', `git -C '${resolve(head)}' archive '${cfg.base}' engine docs/design | tar -x -C '${join(root, 'base')}'`], { encoding: 'utf8' });
    if (tar.status !== 0) return { error: `base tree: ${tar.stderr.trim()}` };
    writeFileSync(join(root, 'code-review.md'), blind(readFileSync(join(benchDir, '..', 'code-review.md'), 'utf8')));
    writeFileSync(join(root, 'issue-lines.md'), '# The lines\n\n' + Object.entries(cfg.lines).map(([k, v]) => `- **${k}.** ${blind(v)}`).join('\n') + '\n');
    const r = ask(reviewPrompt(join(benchDir, '..'), cfg.base), { model: 'opus', effort: 'medium', cwd: root });
    mkdirSync(out, { recursive: true });
    if (r.dry) return { dry: r.dry };
    if (r.error) return { error: r.error, minutes: r.minutes };
    writeFileSync(join(out, 'review.md'), r.text.trim() + '\n');
    return { minutes: r.minutes, score: reviewScore(r.text) };
  } finally {
    if (!process.env.GRADE_DRY) rmSync(root, { recursive: true, force: true });
  }
}

/** The review's score, 0 to 1, from its `Score: N/6` line. */
export function reviewScore(text) {
  const m = [...text.matchAll(/Score:\s*([\d.]+)\s*\/\s*6/gi)].pop();
  return m ? Math.round((Number(m[1]) / 6) * 1000) / 1000 : null;
}

/** The checks with a shot, each with its owner lines' words: `[{id, line, looked, build, base}]`. */
export function lookInputs(benchDir, buildDir, baseDir) {
  const cfg = readJson(join(benchDir, 'bench.json'));
  const page = readJson(join(buildDir, 'page.json'));
  return page.results.map((r) => ({
    id: r.id,
    lines: [].concat(r.line).map((l) => `${l}: ${blind(cfg.lines[l] ?? '')}`),
    looked: r.looked,
    build: r.shot && existsSync(join(buildDir, r.shot)) ? join(buildDir, r.shot) : null,
    base: baseDir && existsSync(join(baseDir, 'shots', `${r.id}.png`)) ? join(baseDir, 'shots', `${r.id}.png`) : null,
  }));
}

/** Parses the look's answer: a line a check, `{id, rating: 1|0.5|0, why}`; a check not answered is 0. */
export function parseLook(text, ids) {
  const got = new Map();
  for (const line of text.split('\n')) {
    const t = line.trim().replace(/^```(json)?|```$/g, '');
    if (!t.startsWith('{')) continue;
    try {
      const o = JSON.parse(t);
      if (ids.includes(o.id) && [1, 0.5, 0].includes(o.rating)) got.set(o.id, { id: o.id, rating: o.rating, why: String(o.why ?? '') });
    } catch {
      // not a rating line
    }
  }
  return ids.map((id) => got.get(id) ?? { id, rating: 0, why: 'not rated' });
}

export function look({ bench, build, base, out }) {
  const benchDir = resolve(bench);
  const inputs = lookInputs(benchDir, resolve(build), base && existsSync(resolve(base)) ? resolve(base) : null);
  const root = mkdtempSync(join(tmpdir(), 'grade-look-'));
  try {
    mkdirSync(join(root, 'base'));
    mkdirSync(join(root, 'build'));
    const rated = [];
    let md = '# The checks\n\n';
    for (const c of inputs) {
      md += `## ${c.id}\n\n- Proves: ${c.lines.join(' / ')}\n- The check looked for: ${blind(c.looked ?? '')}\n- Screenshots: build ${c.build ? `build/${c.id}.png` : 'none'}, base ${c.base ? `base/${c.id}.png` : 'none'}\n\n`;
      if (c.build) copyFileSync(c.build, join(root, 'build', `${c.id}.png`));
      if (c.base) copyFileSync(c.base, join(root, 'base', `${c.id}.png`));
      if (c.build) rated.push(c.id);
    }
    writeFileSync(join(root, 'checks.md'), md);
    const ids = inputs.map((c) => c.id);
    mkdirSync(out, { recursive: true });
    const r = rated.length ? ask(readFileSync(join(here, 'look.md'), 'utf8'), { model: 'sonnet', effort: 'low', cwd: root }) : { text: '', minutes: 0 };
    if (r.dry) return { dry: r.dry };
    if (r.error) return { error: r.error, minutes: r.minutes };
    const rows = parseLook(r.text, ids).map((x) => (inputs.find((c) => c.id === x.id).build ? x : { ...x, why: 'no screenshot' }));
    writeFileSync(join(out, 'look.jsonl'), rows.map((x) => JSON.stringify(x)).join('\n') + '\n');
    return { minutes: r.minutes, score: rows.length ? rows.reduce((s, x) => s + x.rating, 0) / rows.length : null };
  } finally {
    if (!process.env.GRADE_DRY) rmSync(root, { recursive: true, force: true });
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [cmd, ...rest] = process.argv.slice(2);
  const o = {};
  for (let i = 0; i < rest.length; i += 2) o[rest[i].replace(/^--/, '')] = rest[i + 1];
  const steps = { review, look };
  if (!steps[cmd] || !o.bench || !o.out) {
    console.error('usage: node models.mjs review --bench DIR --head DIR --out DIR | look --bench DIR --build DIR --base DIR --out DIR');
    process.exit(2);
  }
  const res = steps[cmd](o);
  console.log(JSON.stringify(res));
  if (res.error) process.exit(1);
}
