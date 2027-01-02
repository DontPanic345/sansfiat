// Decoys: planners swapped into a head. `node relay/grade/decoys.mjs apply NAME ENGINE_DIR` wraps the head's
// `plan_with` in `units/ai.rs` (renamed `plan_with_inner`) with the decoy's `plan_with`, which filters its decisions.
//   nothing: drops every decision; random: replaces each army's move with a hashed tile in its march;
//   rush: sends each army to the nearest clan home not its civ's, away from capitals.
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
export const DECOYS = ['nothing', 'random', 'rush'];

/** Applies decoy `name` to `engineDir`'s planner. Throws "the decoy doesn't apply" when the head has no `fn plan_with(`. */
export function apply(name, engineDir) {
  if (!DECOYS.includes(name)) throw new Error(`no decoy named ${name} (${DECOYS.join(', ')})`);
  const file = join(resolve(engineDir), 'core/src/units/ai.rs');
  const src = existsSync(file) ? readFileSync(file, 'utf8') : '';
  if (!/^fn plan_with\(/m.test(src)) throw new Error("the decoy doesn't apply");
  const decoy = readFileSync(join(here, 'decoys', `${name}.rs`), 'utf8');
  writeFileSync(file, src.replace(/^fn plan_with\(/m, 'fn plan_with_inner(').replace(/\n*$/, '\n\n') + decoy);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [cmd, name, dir] = process.argv.slice(2);
  if (cmd !== 'apply' || !name || !dir) {
    console.error(`usage: node decoys.mjs apply ${DECOYS.join('|')} ENGINE_DIR`);
    process.exit(2);
  }
  try {
    apply(name, dir);
  } catch (e) {
    console.error(e.message);
    process.exit(1);
  }
}
