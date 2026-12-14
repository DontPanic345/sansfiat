// Computes each civ's share of clans' and units' people from inspect, and the bar's text.
import { request } from 'node:http';
import { readFileSync } from 'node:fs';
const port = readFileSync(process.argv[2] ?? 'D:/lab/grade-648/page/live/port', 'utf8').trim();
const call = (cmd, args) => new Promise((done) => {
  const req = request({ host: '127.0.0.1', port, method: 'POST' }, (res) => { let b = ''; res.on('data', (d) => (b += d)); res.on('end', () => done(b)); });
  req.end(JSON.stringify({ cmd, args }));
});
const sum = {}; let total = 0; const clanSum = {}; let unaligned = 0;
for (const kind of ['clans', 'units']) {
  const list = await call('list', [kind]);
  for (const line of list.split('\n')) {
    const m = /^#(\d+) /.exec(line); if (!m) continue;
    const j = JSON.parse(await call('inspect', ['#' + m[1]]));
    const p = j.state.people ?? 0; const c = j.state.civ ?? 'none';
    total += p; sum[c] = (sum[c] ?? 0) + p;
    if (kind === 'clans') clanSum[c] = (clanSum[c] ?? 0) + p;
  }
}
const look = await call('look', []);
console.log(look.split('\n')[0]);
for (const [c, p] of Object.entries(sum)) console.log(`civ ${c}: people ${p.toFixed(2)} (clans ${(clanSum[c] ?? 0).toFixed(2)}) share ${(100 * p / total).toFixed(2)}%`);
console.log(`total ${total.toFixed(2)}`);
