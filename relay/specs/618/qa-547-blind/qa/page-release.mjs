// QA #547: the release on the page's engine. Loads the feature game at +68 (turn 349, Red's army 587 bound for
// Gold's clan 588 at 146) into the wasm Sim, ends turns as the page's End turn does, and prints at each turn the
// view's clan row, the inspect door and what the clan panel's `whose` line would say (copied rule from
// www/panels.js), beside nothing else: the CLI side is printed by the caller.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const pkg = '/home/user/blind/b547/engine/www/pkg';
const { initSync, Sim } = await import(pathToFileURL(`${pkg}/web.js`).href);
initSync({ module: readFileSync(`${pkg}/web_bg.wasm`) });
const sim = Sim.load(readFileSync(process.argv[2], 'utf8'));
const id = process.argv[3];
const n = Number(process.argv[4] || 3);
let cursor = JSON.parse(sim.events(0)).length;
for (let k = 0; k <= n; k++) {
  const v = JSON.parse(sim.view());
  const row = v.clans[id];
  const i = JSON.parse(sim.inspect('#' + id));
  const name = (c) => v.civs[c]?.name ?? c;
  const f = row?.freed;
  let whose = null;
  if (f && f.turn + 1 === v.turn) whose = f.by === v.player ? `Freed by ${name(f.by)}'s army from ${name(f.from)} this turn: one more turn here makes it yours` : 'freed (other side)';
  else if (row && row.civ == null) whose = 'Unaligned: no army of a civ has won it on its home, and no market has joined it';
  else if (row) whose = f ? `Won by ... on turn ${f.turn}` : `${name(row.civ)}'s: it joined the civ by an army or at its market`;
  const evs = JSON.parse(sim.events(cursor)); cursor += evs.length;
  console.log(JSON.stringify({ turn: v.turn, digest: sim.digest(), row: row && { civ: row.civ ?? null, freed: row.freed ?? null, land: row.land }, inspect: { civ: i.civ, freed: i.freed, freshRelease: i.freshRelease }, whose, events: evs.filter((e) => e.clan == id).map((e) => e.text) }));
  if (k < n) sim.act('{"type":"endTurn"}');
}
