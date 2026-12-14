// Prints each clan's tile, civ, freed, land, and hex distance from a given q,r.
import { request } from 'node:http';
import { readFileSync } from 'node:fs';
const port = readFileSync('D:/lab/grade-648/page/live/port', 'utf8').trim();
const call = (cmd, args) => new Promise((done) => {
  const req = request({ host: '127.0.0.1', port, method: 'POST' }, (res) => { let b = ''; res.on('data', (d) => (b += d)); res.on('end', () => done(b)); });
  req.end(JSON.stringify({ cmd, args }));
});
const [q0, r0] = (process.argv[2] ?? '-8,-6').split(',').map(Number);
const dist = (q, r) => (Math.abs(q - q0) + Math.abs(r - r0) + Math.abs(q + r - q0 - r0)) / 2;
const list = await call('list', ['clans']);
const rows = [];
for (const line of list.split('\n')) {
  const m = /^#(\d+) \((-?\d+), (-?\d+)\)/.exec(line);
  if (!m) continue;
  const j = JSON.parse(await call('inspect', ['#' + m[1]]));
  rows.push({ id: +m[1], q: +m[2], r: +m[3], d: dist(+m[2], +m[3]), civ: j.state.civ, freed: j.state.freed, land: j.land, people: Math.round(j.state.people * 10) / 10 });
}
rows.sort((a, b) => a.d - b.d);
const filt = process.argv[3];
for (const r of rows) if (!filt || String(r.civ) === filt || (filt === 'none' && r.civ == null)) console.log(`#${r.id} (${r.q},${r.r}) d=${r.d} civ=${r.civ} freed=${r.freed} land=${r.land} people=${r.people}`);
