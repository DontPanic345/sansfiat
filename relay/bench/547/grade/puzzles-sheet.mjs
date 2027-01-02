// Writes puzzles.md, the owner's sheet: `node puzzles-sheet.mjs RESULTS_DIR` where RESULTS_DIR holds base/ merge/ fix/ rush/,
// each with the puzzles.json `grade.mjs puzzles --out` wrote.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const dir = process.argv[2];
const { puzzles, signed, turn } = JSON.parse(readFileSync(join(here, 'puzzles.json'), 'utf8'));
const BUILDS = [['base', 'base'], ['merge', "#547's merge"], ['fix', 'planner fix'], ['rush', 'rush on the fix']];
const R = Object.fromEntries(BUILDS.map(([b]) => [b, JSON.parse(readFileSync(join(dir, b, 'puzzles.json'), 'utf8'))]));
const of = (b, id) => R[b].results.find((r) => r.id === id);
const pc = (x) => `${(100 * x).toFixed(2)}%`;
const row = (cells) => `| ${cells.join(' | ')} |\n`;
let o = `# #547's decision puzzles: the owner's sheet

Sign off by setting \`signed\` in \`puzzles.json\` to the date, or strike a position. (Now: signed ${signed ?? 'null'}.)

Twenty-eight positions, each with one army of Red's and a choice of where to send it. Every option is played by script to turn ${turn}, and its worth is Red's Standing there: 0 if Red's capital has fallen. The build's AI then picks the army's route, that route is played in the same world, and it scores 0 for the worst option's Standing, 1 for the best's, and in between by how near it comes. Nobody writes an answer: the best option is the one that measures best, on the planner fix here.

The first eight are the trials of \`stages.py\`, the floor: any AI that takes clans passes them, so they gate the AI line and stay out of the mean.

${row(['', ...BUILDS.map(([, n]) => n)])}${row(['---', ...BUILDS.map(() => '---')])}${row(['Mean of the other twenty', ...BUILDS.map(([b]) => R[b].summary.mean.toFixed(3))])}${row(['The floor', ...BUILDS.map(([b]) => R[b].summary.floor.mean.toFixed(3))])}
`;
for (const p of puzzles) {
  const { options, best } = of('fix', p.id);
  o += `## ${p.id}${p.kind === 'restraint' ? ' (restraint)' : ''}

![${p.id}](puzzles/${p.id}.png)

${p.why}${p.twin ? ` Twin: ${p.twin}.` : ''}

${row(Object.keys(options).map((k) => (k === best ? `**${k}**` : k)))}${row(Object.keys(options).map(() => '---'))}${row(Object.values(options).map(pc))}
AI scores: ${BUILDS.map(([b, n]) => `${n} ${of(b, p.id).score.toFixed(2)}`).join(', ')}.

`;
}
writeFileSync(join(here, 'puzzles.md'), o);
