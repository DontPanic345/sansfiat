// Writes puzzles.md, the owner's sheet: `node puzzles-sheet.mjs RESULTS_DIR` where RESULTS_DIR holds base/ merge/ fix/ rushfix/
// nothingfix/ rushbase/ each with the puzzles.json `grade.mjs puzzles --out` wrote. A section a puzzle: its picture, the choice,
// the three outcomes in words, and what the controls did.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { words } from '../../../grade/puzzles.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const dir = process.argv[2];
const { puzzles, signed } = JSON.parse(readFileSync(join(here, 'puzzles.json'), 'utf8'));
const CONTROLS = [['base', 'the base'], ['merge', '#547\'s merge'], ['fix', 'the planner fix'], ['rushfix', 'rush on the fix'], ['nothingfix', 'do-nothing on the fix'], ['rushbase', 'rush on the base']];
const R = Object.fromEntries(CONTROLS.map(([b]) => [b, Object.fromEntries(JSON.parse(readFileSync(join(dir, b, 'puzzles.json'), 'utf8')).results.map((r) => [r.id, r]))]));
const list = (fs) => (fs.length ? fs.map(words).join('; or ') : '(none)');
const UNSEPARATED = (JSON.parse(readFileSync(join(here, 'puzzles-notes.json'), 'utf8')).unseparated);
let o = `# #547's decision puzzles: the owner's sheet

Sign off by setting \`signed\` in \`puzzles.json\` to the date; strike or reword any answer. (Now: signed ${signed ?? 'null'}.)

Twenty-five positions, each with one choice. A script plays the build's AI from the position to its deadline and scores what happened: good 1, defensible ½, poor 0. The first eight are the trials of \`stages.py\`, the floor: any AI that takes clans and answers a march passes them, a rusher too, so they gate the AI line and stay out of the mean. The other seventeen are on the retro maps, mostly mirrored pairs in which one twin rewards taking the clan and the other restraint; the five puzzles every control scored alike are struck, so five keep no twin. Pictures are the page at the start, the AI's army selected. The controls at the foot of each: the base fe5fe53, #547's merge, the planner fix, rush and do-nothing on the fix, rush on the base.

`;
for (const p of puzzles) {
  o += `## ${p.id}${p.kind === 'restraint' ? ' (restraint)' : ''}

![${p.id}](puzzles/${p.id}.png)

${p.why} Twin: ${p.twin}. Deadline: turn ${p.deadline}.

- **Good:** ${list(p.outcomes.good)}
- **Defensible:** ${list(p.outcomes.defensible)}
- **Poor:** anything else

Controls: ${CONTROLS.map(([b, n]) => `${n} ${R[b][p.id].outcome}`).join(', ')}.${UNSEPARATED.includes(p.id) ? ' **The fix, rush and do-nothing score this the same: a puzzle that tells them apart is wanted.**' : ''}

`;
}
writeFileSync(join(here, 'puzzles.md'), o);
