// Scans a saved all-AI game for units whose reason is the same for 50+ turns, and civs' people over turns.
// node stuck.mjs BINARY FILE FROM TO STEP
import { execFileSync } from 'node:child_process';
const [bin, file, from, to, step] = process.argv.slice(2);
const j = (args) => JSON.parse(execFileSync(bin, ['inspect', file, ...args], { maxBuffer: 1 << 28 }).toString());
const seen = new Map();
const civRows = [];
for (let t = +from; t <= +to; t += +step) {
  const units = j(['--turn', String(t), '--list', 'units']).rows;
  for (const u of units) {
    if (u.kind === 'scout') continue;
    const d = j([`#${u.id}`, '--turn', String(t)]);
    const r = JSON.stringify({ dest: d.state?.dest, blocked: d.state?.blocked, note: (d.notes ?? [])[0] ?? null }).slice(0, 160); if (d.state?.dest == null) { seen.delete(u.id); continue; }
    const at = u.at?.tile;
    const s = seen.get(u.id);
    if (s && s.r === r && s.at === at) s.until = t; else seen.set(u.id, { r, at, from: t, until: t, kind: u.kind, civ: u.civ, people: u.people });
    if (s && (s.r !== r || s.at !== at) && s.until - s.from >= 50) console.log('STUCK', u.id, s);
  }
  const civs = j(['--turn', String(t), '--list', 'civs']).rows;
  civRows.push([t, civs.map((c) => `${c.id}:${(c.people ?? c.standing ?? '?')}`).join(' ')]);
}
for (const [id, s] of seen) if (s.until - s.from >= 50) console.log('STUCK', id, JSON.stringify(s));
for (const r of civRows) console.log(r.join('\t'));
