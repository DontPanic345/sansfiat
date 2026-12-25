// A civ in the page (touch point 20): the bar's chip selects it; its panel has Standing with its parts in the
// tooltip, its store and its claim's count; Raise… raises warriors and a scout; Gift + and −, and Keep, move
// their numbers; P paints the claim and U unpaints it, and the border and counts show; an unaligned clan
// leans to the civ within 30 turns of a raised gift. A staged game on a plains map: the led civ's store holds 50
// grain (its packs fill at once), and an unaligned clan lives out at K, at the civ's market.
//   node www/play/civ.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { marks, plains, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-civ-')));
mkdirSync(out, { recursive: true });

let failed = false;
const fail = (msg) => {
  console.error(`civ: ${msg}`);
  failed = true;
};
const need = (ok, msg) => {
  if (!ok) fail(msg);
  else console.log(`ok      ${msg}`);
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';

// Radius 8: the led civ's capital at A (-4, 0), the rival's at B (4, 0), and the unaligned clan's home at K (-2, 0).
const R = 8;
const SPEC = {
  map: plains(R),
  marks: marks(R, { A: [-4, 0], B: [4, 0], K: [-2, 0] }),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 12,
  lead: 0,
  stores: [{ civ: 0, food: 50 }],
  clans: [{ home: { mark: 'K' }, tiles: [], people: 4, market: 0 }],
};

const page = await open('');
try {
  await stage(page, SPEC);
  const civ = await page.eval('game.view().player');
  const cap = await page.eval(`game.view().civs[${civ}].capital`);
  const name = await page.eval(`game.view().civs[${civ}].name`);

  // The bar's chip selects the civ: its capital, the panel, and the chip marked.
  await page.click(cap); // a click on the capital first selects the camp (the player's unit comes first)
  await page.eval(`document.querySelector('button.chip[data-civ="${civ}"]').click()`);
  await page.eval(frames);
  need((await page.data()).selected === `civ:${civ}`, 'the bar chip selects the civ');
  need((await page.eval(`document.querySelector('button.chip[data-civ="${civ}"]').getAttribute('aria-pressed')`)) === 'true', 'the selected civ’s chip is pressed');
  let p = await page.panel();
  need(p?.name === name, `the civ's panel is named ${name}`);

  // Standing with who it counts in the tooltip, and the claim's counts.
  const standing = p.numbers.find((n) => n.label === 'Standing');
  need(standing && /aligned clans and units/i.test(standing.tip) && !/land/i.test(standing.tip), 'Standing says whose people it counts in its tooltip');
  const claimedRow = p.numbers.find((n) => n.label === 'Claimed');
  need(claimedRow && /nobody standing on it/.test(claimedRow.tip) && /rival army/.test(claimedRow.tip), 'the panel shows Claimed, and its tooltip says what a claim is');

  // Raise…: warriors need the store to fill their packs, so turns end until a warrior is allowed; a scout
  // is raised from the civ's clans.
  const peopleOf = (kind) => page.eval(`Object.values(game.view().units).filter((u) => u.civ === ${civ} && u.kind === '${kind}').reduce((a, u) => a + u.people, 0)`);
  const w0 = await peopleOf('camp');
  let raised = false;
  for (let turn = 0; turn < 12 && !raised; turn++) {
    const r = await page.stepper('Raise…', { n: 1, option: 'warriors', go: true });
    if (r.go) raised = true;
    else await page.button('End turn');
  }
  await page.eval(frames);
  need(raised && (await peopleOf('camp')) > w0, 'Raise… raises warriors for the camp');
  const g0 = await peopleOf('scout');
  const g = await page.stepper('Raise…', { n: 1, option: 'a scout', go: true });
  await page.eval(frames);
  need(g.go && (await peopleOf('scout')) > g0, `Raise… raises a scout (${g.go ? 'done' : g.title})`);

  // Gift and Keep.
  const gift0 = await page.eval(`game.view().civs[${civ}].gift`);
  await page.button('Gift +1');
  need((await page.eval(`game.view().civs[${civ}].gift`)) === gift0 + 1, 'Gift + raises the gift');
  await page.button('Gift −1');
  need((await page.eval(`game.view().civs[${civ}].gift`)) === gift0, 'Gift − lowers it back');
  const keep0 = await page.eval(`game.view().civs[${civ}].keep`);
  await page.button('Keep +1');
  need((await page.eval(`game.view().civs[${civ}].keep`)) > keep0, 'Keep + sets the keep');
  await page.button('Keep default');
  need((await page.eval(`game.view().civs[${civ}].keep_set`)) == null, 'Keep default clears the keep');

  // P paints the claim from the capital's neighbour; the border and the counts show it.
  const clan = await page.eval('Object.values(game.view().clans).find((k) => k.civ === null)');
  need(clan != null, 'an unaligned clan lives beside the claim');
  const inspect = () => page.eval(`game.inspect('#${clan.id}')`);
  const standings = () => page.eval(`game.view().civs[${civ}].standing`);
  const beforeClaim = await standings();
  const claimed = () => page.eval(`game.view().civs[${civ}].claim.length`);
  const c0 = await claimed();
  await page.key('p');
  need((await page.eval("document.body.dataset.painting")) === 'claim', 'P arms the claim while the civ is selected');
  await page.click(clan.home);
  await page.eval(frames);
  need((await claimed()) === c0 + 1, `a click paints the claim (${c0} → ${await claimed()})`);
  const claimedClan = await inspect();
  need(claimedClan.land === civ && claimedClan.civ === null && claimedClan.freed === null,
    'claiming the tile leaves its clan unaligned, with separate land and civ in inspect');
  need((await standings()) === beforeClaim, 'the claim leaves Standing unchanged');
  const border = await page.eval(`game.border(${civ})`);
  need(!!border, 'the civ’s border is drawn');
  p = await page.panel();
  need(p.numbers.find((n) => n.label === 'Claimed')?.value === String(c0 + 1), 'the panel counts the claim');
  await page.key('Escape');
  await page.key('u');
  need((await page.eval("document.body.dataset.painting")) === 'unclaim', 'U arms the unclaim while the civ is selected');
  await page.click(clan.home);
  await page.eval(frames);
  need((await claimed()) === c0, 'a click while unclaiming takes the tile out of the claim');
  await page.key('Escape');
  await page.shot(join(out, 'civ.png'), 1);

  // A raised gift draws an unaligned clan to lean to the civ: the leanings to it grow within 30 turns.
  const leaning = () => page.eval(`Object.values(game.view().clans).filter((k) => k.civ == null).reduce((a, k) => a + (k.leaning[${civ}] ?? 0), 0)`);
  const before = await leaning();
  for (let i = 0; i < 3; i++) await page.button('Gift +1');
  let turns = 0;
  while ((await leaning()) <= before && turns < 30) {
    await page.button('End turn');
    turns++;
  }
  need((await leaning()) > before, `a raised gift makes an unaligned clan lean to the civ within 30 turns (${turns} turns)`);
  // The leaning clans are rows in the civ's panel: a row selects its clan.
  await page.eval(`game.map.centreOn(${cap}, { minK: 14, smooth: false })`);
  await page.select(cap, 'civ');
  const row = await page.eval("[...document.querySelectorAll('#detail .listrow button')].length");
  if (row > 0) {
    await page.eval("[...document.querySelectorAll('#detail .listrow button')][0].click()");
    need(/^clan:\d+$/.test(await page.eval("document.body.dataset.selected")), `a leaning clan’s row selects the clan (${await page.eval("document.body.dataset.selected")}, ${row} rows)`);
  }
  await page.select(cap, 'civ');
  // Claim stays on across a turn: P after End turn still claims, and the selection stays the civ.
  await page.key('p');
  need((await page.eval("document.body.dataset.painting")) === 'claim', 'Claim is on before the turn ends');
  await page.button('End turn');
  await page.eval(frames);
  await page.key('p');
  const second = await page.eval(`(() => { const m = game.map, c = game.view().civs[${civ}];
    const out = new Set();
    for (const t of c.claim) for (let d = 0; d < 6; d++) { const j = m.nb[t * 6 + d]; if (j >= 0 && m.land[j] && !c.claim.includes(j)) out.add(j); }
    return [...out].sort((a, b) => a - b)[0]; })()`);
  need(second != null, 'the claim has a second free neighbour');
  const c1 = await claimed();
  await page.click(second);
  await page.eval(frames);
  need((await claimed()) === c1 + 1 && (await page.data()).selected === `civ:${civ}`, `P after a turn still claims, and the civ stays selected (${c1} → ${await claimed()}, selected=${(await page.data()).selected})`);

  // A click on a clan selects it; the civ's chip selects the civ again, and its title names the click.
  const home = await page.eval(`(Object.values(game.view().clans).find((k) => k.civ == null) ?? Object.values(game.view().clans)[0]).home`);
  await page.key('Escape'); // the claim stays armed until Escape, so a click on the clan would paint it
  for (let n = 0; n < 8 && !String((await page.data()).selected).startsWith('clan:'); n++) {
    await page.click(home);
    await page.eval(frames);
  }
  need(String((await page.data()).selected).startsWith('clan:'), `a click on a clan's home selects the clan (${(await page.data()).selected})`);
  await page.eval(`document.querySelector('button.chip[data-civ="${civ}"]').click()`);
  await page.eval(frames);
  need((await page.data()).selected === `civ:${civ}`, 'the chip selects the civ again');
  const chipTip = await page.eval(`document.querySelector('button.chip[data-civ="${civ}"]').title`);
  need(/click to select your civ/.test(chipTip), `the chip's title names the click (${chipTip})`);
  await page.shot(join(out, 'civ-leaning.png'), 1);
  for (const e of page.errors()) fail(`page error: ${e}`);
} catch (e) {
  fail(e.stack ?? String(e));
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
