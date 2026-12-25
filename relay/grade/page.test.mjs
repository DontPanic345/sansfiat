// The page and CLI readers' parsing, with no browser: panels, the bar, the feed and the text view, by value.
import test from 'node:test';
import assert from 'node:assert/strict';
import { panelCiv, turnBeside, barShares, feedNames, groupVerdicts } from './page.mjs';
import { viewLines, listedClans, namesCiv, lastView, reachOk, reachRows } from './cli.mjs';

const NAMES = ['Red', 'Blue', 'Gold'];

test('a panel names its civ from the Civ row, however it words it', () => {
  const p = (value, text = '') => ({ numbers: [{ label: 'Civ', value }], text });
  assert.deepEqual(panelCiv(p('Red (yours)'), NAMES).named, ['Red']);
  assert.equal(panelCiv(p('None (unaligned)', 'freed from Blue by Red'), NAMES).unaligned, true);
  assert.deepEqual(panelCiv(p('None (unaligned)', 'freed from Blue by Red'), NAMES).named, []);
  assert.deepEqual(panelCiv({ numbers: [], text: 'Clan 3 — Civ Blue' }, NAMES).named, ['Blue']);
});

test('turn beside the civ, or a synonym of the bench', () => {
  assert.ok(turnBeside('Freed: one more turn with an army makes it Red\u2019s', 'Red'));
  assert.ok(turnBeside('another go and it is yours', 'Red', ['it is yours']));
  assert.ok(!turnBeside('a turn passes. '.padEnd(300, '.') + 'Red', 'Red'));
});

test('the bar reads shares', () => {
  assert.deepEqual(barShares(['Red 21.8%you▲', 'Blue 20.8%']), { Red: 0.218, Blue: 0.208 });
});

test('a feed item names the clan by id and the civ', () => {
  const items = [{ id: 1, text: '0 ·✚Clan 17 joins Red' }, { id: 2, text: '0 ·Clan 170 joins Red' }];
  assert.equal(feedNames(items, 17, 'Red').length, 1);
  assert.equal(feedNames(items, 17, 'Blue').length, 0);
});

test('groups join a rubric item\'s checks', () => {
  const g = groupVerdicts([{ id: 'P7', met: true }, { id: 'P7t', group: 'P7', met: false }, { id: 'P1', met: true }]);
  assert.equal(g.P7.met, false);
  assert.equal(g.P1.met, true);
});

const VIEW = `turn 5, x\nclans: 27 on your land\n  clan 55 at 166 (-8, -6): yours since founding\n  clan 9 at 5 (0, 0): held by Blue\nunaligned clans freed by you\n  clan 490 at 109, 4.1: civ 453 0.00, civ 454 0.00\n  {"type":"move","unit":459,"to":109}  frees Gold's clan 490, 4.1 people: one more turn\n`;

test('the text view lists clans and names their civs by value', () => {
  assert.deepEqual(listedClans(VIEW), [55, 9, 490]);
  const civs = { Red: 453, Blue: 454, Gold: 455 };
  const rows = viewLines(VIEW);
  const ctx = (id) => rows.filter((r) => new RegExp(`clan ${id} at`).test(r.line)).map((r) => `${r.header} ${r.line}`)[0];
  assert.ok(namesCiv(ctx(55), 453, civs, 453));
  assert.ok(namesCiv(ctx(9), 454, civs, 453));
  assert.ok(namesCiv(ctx(490), null, civs, 453));
  assert.ok(!namesCiv(ctx(9), 455, civs, 453));
  assert.equal(lastView('turn 1\nold\nturn 2\nnew'), 'turn 2\nnew');
});

test('a reach row needs a Standing and a rank', () => {
  assert.deepEqual(reachOk({ standing: 0.21, rank: 2 }), { standing: true, rank: true });
  assert.deepEqual(reachOk({ standing: 0.21 }), { standing: true, rank: false });
  const rows = reachRows({ maps: [{ led: [{ civ: 1, ai: {}, reach: { standing: 0.2, rank: 1 } }, { civ: 2, ai: {} }] }] });
  assert.deepEqual(rows.map((r) => r.path), ['maps[0].led[0].reach', 'maps[0].led[1]']);
  assert.equal(rows[1].row, null);
});
