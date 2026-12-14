// Prints chosen ids' tile and civ/freed (units: tile and state)
import { request } from 'node:http';
import { readFileSync } from 'node:fs';
const port = readFileSync('D:/lab/grade-648/page/live/port', 'utf8').trim();
const call = (cmd, args) => new Promise((done) => {
  const req = request({ host: '127.0.0.1', port, method: 'POST' }, (res) => { let b = ''; res.on('data', (d) => (b += d)); res.on('end', () => done(b)); });
  req.end(JSON.stringify({ cmd, args }));
});
for (const id of process.argv.slice(2)) {
  const t = await call('inspect', ['#' + id]);
  let j; try { j = JSON.parse(t); } catch { console.log(`#${id}: ${t.slice(0, 120)}`); continue; }
  const s = j.state ?? {};
  console.log(`#${id} ${j.kind} turn ${j.turn} at (${j.at?.q},${j.at?.r}) civ=${s.civ ?? j.civ} freed=${s.freed} people=${Math.round((s.people ?? 0) * 100) / 100}${j.kind === 'camp' ? ` dest=${s.dest} territory=${JSON.stringify(s.territory)}` : ''}`);
}
