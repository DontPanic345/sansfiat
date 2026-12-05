// Compares two atlas folders, main then candidate. Each holds atlas.json and atlas.png, as
// engine/www/assets/ does. Keys are matched by name, so a row that moved still compares.
//
//   node relay/specs/557/compare-atlas.mjs engine/www/assets CANDIDATE_DIR
//
// Fails (exit 1) on: sheet dimensions, the key set, any key's rectangle or anchor, the metadata of
// a cell other than the four unit cells, or the decoded RGBA pixels of such a cell. The four unit
// cells may change provenance (note, src), flat colour and pixels; their changed pixels are reported
// and do not fail. Exit 2 is a usage error.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { decode } from '../../../engine/www/assets/png.mjs';

const UNIT_KEYS = new Set(['unit.camp', 'unit.camp.mask', 'unit.scout', 'unit.scout.mask']);
const UNIT_FREE = new Set(['note', 'src', 'flat']); // a unit cell's metadata that may change

const [mainDir, candDir] = process.argv.slice(2);
if (!mainDir || !candDir) {
  console.error('usage: node relay/specs/557/compare-atlas.mjs MAIN_DIR CANDIDATE_DIR');
  process.exit(2);
}

function load(dir, label) {
  const json = JSON.parse(readFileSync(join(dir, 'atlas.json'), 'utf8'));
  const png = decode(readFileSync(join(dir, 'atlas.png')));
  const failures = [];
  if (json.width !== png.width || json.height !== png.height) {
    failures.push(`${label}: atlas.json says ${json.width}x${json.height}, atlas.png is ${png.width}x${png.height}`);
  }
  for (const [key, c] of Object.entries(json.cells)) {
    if (c.x < 0 || c.y < 0 || c.x + c.w > png.width || c.y + c.h > png.height) {
      failures.push(`${label}: ${key} ${c.x},${c.y} ${c.w}x${c.h} lies outside the sheet`);
    }
  }
  return { json, png, failures };
}

// Metadata without the rectangle, as a string with its keys sorted, so two cells compare by content.
function meta(cell, skip = new Set()) {
  const { x, y, w, h, ...rest } = cell;
  const sorted = Object.keys(rest).filter((k) => !skip.has(k)).sort();
  return JSON.stringify(sorted.map((k) => [k, rest[k]]));
}

// The count of pixels whose RGBA differs, over each atlas's own rectangle for the key.
function changedPixels(a, b, ca, cb) {
  let n = 0;
  for (let y = 0; y < ca.h; y++) {
    for (let x = 0; x < ca.w; x++) {
      const i = ((ca.y + y) * a.png.width + ca.x + x) * 4;
      const j = ((cb.y + y) * b.png.width + cb.x + x) * 4;
      for (let k = 0; k < 4; k++) {
        if (a.png.data[i + k] !== b.png.data[j + k]) { n++; break; }
      }
    }
  }
  return n;
}

const main = load(mainDir, 'main');
const cand = load(candDir, 'candidate');
const failures = [...main.failures, ...cand.failures];

if (main.json.width !== cand.json.width || main.json.height !== cand.json.height
  || main.png.width !== cand.png.width || main.png.height !== cand.png.height) {
  failures.push(`sheet is ${main.png.width}x${main.png.height} on main and ${cand.png.width}x${cand.png.height} on candidate`);
}

const mainKeys = Object.keys(main.json.cells);
const candKeys = Object.keys(cand.json.cells);
const missing = mainKeys.filter((k) => !(k in cand.json.cells));
const added = candKeys.filter((k) => !(k in main.json.cells));
if (missing.length) failures.push(`keys on main but not candidate: ${missing.join(', ')}`);
if (added.length) failures.push(`keys on candidate but not main: ${added.join(', ')}`);

let rectMoved = 0, metaChanged = [], pixelChanged = [], unitPixels = [];
for (const key of mainKeys) {
  const m = main.json.cells[key], c = cand.json.cells[key];
  if (!c) continue;
  const unit = UNIT_KEYS.has(key);
  if (m.x !== c.x || m.y !== c.y || m.w !== c.w || m.h !== c.h) {
    rectMoved++;
    failures.push(`${key} rectangle ${m.x},${m.y} ${m.w}x${m.h} -> ${c.x},${c.y} ${c.w}x${c.h}`);
    continue;
  }
  if (m.ax !== c.ax || m.ay !== c.ay) {
    failures.push(`${key} anchor ${m.ax},${m.ay} -> ${c.ax},${c.ay}`);
    continue;
  }
  if (meta(m, unit ? UNIT_FREE : new Set()) !== meta(c, unit ? UNIT_FREE : new Set())) {
    metaChanged.push(key);
    failures.push(`${key} metadata changed`);
    continue;
  }
  const px = changedPixels(main, cand, m, c);
  if (unit) unitPixels.push(`${key} ${px}`);
  else if (px) { pixelChanged.push(`${key} ${px}`); failures.push(`${key} has ${px} changed pixels`); }
}

console.log(`sheet ${main.png.width}x${main.png.height} on main, ${cand.png.width}x${cand.png.height} on candidate`);
console.log(`keys ${mainKeys.length} on main, ${candKeys.length} on candidate; rectangles or anchors changed ${rectMoved}`);
console.log(`cells outside the unit set with changed metadata: ${metaChanged.length}; with changed pixels: ${pixelChanged.length}`);
console.log(`unit cells, changed pixels (allowed): ${unitPixels.join(', ') || 'none compared'}`);
if (failures.length) {
  console.log(`FAIL (${failures.length}):`);
  for (const f of failures) console.log(`  ${f}`);
  process.exit(1);
}
console.log('PASS');
