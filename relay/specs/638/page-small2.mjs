// #638 build-5: small 2 as Red on the page. Raise one warrior, send it to the clan the Reach line names, read the panel,
// the feed and inspect; claim a tile over clan 429's home and see it stay unaligned; march to a Blue clan off Blue's
// capital and read the freed line, then the win; sum Red's clans and units against its Standing. Then watch small 2 with
// no civ led for 60 turns from the pick. Exits non-zero on a miss; writes page.md and two shots beside this file.
//   node relay/specs/638/page-small2.mjs [--out DIR]
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { lead, open } from '../../../engine/www/play.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : here);
mkdirSync(out, { recursive: true });

const lines = [];
let failed = false;
const say = (s) => {
  console.log(s);
  lines.push(s);
};
const need = (ok, msg) => {
  if (!ok) failed = true;
  say(`- ${ok ? 'ok' : 'MISS'}: ${msg}`);
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';

const page = await open('');
try {
  await lead(page, { seed: 2, size: 'small', civ: 'Red' });
  const q = (e) => page.eval(e);
  const me = await q('game.view().player');
  const turn = () => q('game.view().turn');
  const pick = await turn();
  say('# #638 build-5: small 2 as Red on the page\n');
  say('Written by `relay/specs/638/page-small2.mjs` (the same page `www/play/live.mjs` drives: `start "?size=small&seed=2&run=1"`, `lead Red`).\n');
  say(`Led civ ${me} (Red) from turn ${pick}.\n`);
  say('## AC6, D5: Standing is the people of aligned clans and units over everyone\n');

  const sums = () =>
    q(`(() => { const v = game.view(); const tot = {};
      let all = 0;
      for (const k of Object.values(v.clans)) { all += k.people; if (k.civ != null) tot[k.civ] = (tot[k.civ] ?? 0) + k.people; }
      for (const u of Object.values(v.units)) { all += u.people; tot[u.civ] = (tot[u.civ] ?? 0) + u.people; }
      return { mine: tot[${me}] ?? 0, all, share: (tot[${me}] ?? 0) / all, standing: v.civs[${me}].standing,
        clans: Object.values(v.clans).filter((k) => k.civ === ${me}).length }; })()`);
  const s0 = await sums();
  need(Math.abs(s0.share - s0.standing) < 1e-6, `at the pick Red's clans (${s0.clans}) and units sum to ${s0.mine.toFixed(2)} of ${s0.all.toFixed(2)}: ${(100 * s0.share).toFixed(2)}% = Standing ${(100 * s0.standing).toFixed(2)}%`);
  const selectKey = async (key, tile) => {
    for (let n = 0; n < 14 && (await page.data()).selected !== key; n++) {
      await page.click(tile);
      await q(frames);
    }
    return (await page.data()).selected === key;
  };
  const cap = await q(`game.view().civs[${me}].capital`);
  await selectKey(`civ:${me}`, cap);
  const civPanel = await page.panel();
  const standRow = civPanel.numbers.find((n) => n.label === 'Standing');
  need(!civPanel.numbers.some((n) => /^land/i.test(n.label)) && !/land part|land counts|its land/i.test(standRow?.tip ?? ''), `the Standing tooltip has no land part: "${standRow?.tip}"`);

  // AC4: claim a tile over clan 429's home (-3, -5).
  say('\n## AC4: a claim over unaligned clan 429\'s home\n');
  const home429 = await q('game.inspect("#429").state.home');
  need((await q('game.inspect("#429").state.civ')) == null, `clan 429 starts unaligned, home tile ${home429}`);
  const path = await q(`(() => { const m = game.map, c = new Set(game.view().civs[${me}].claim);
    const prev = new Map(); const queue = [...c]; for (const t of c) prev.set(t, null);
    while (queue.length && !prev.has(${home429})) { const t = queue.shift();
      for (let d = 0; d < 6; d++) { const j = m.nb[t * 6 + d]; if (j >= 0 && m.land[j] && !prev.has(j)) { prev.set(j, t); queue.push(j); } } }
    const p = []; for (let t = ${home429}; t != null && !c.has(t); t = prev.get(t)) p.unshift(t); return p; })()`);
  await selectKey(`civ:${me}`, cap);
  await page.key('p');
  for (const t of path) {
    await page.click(t);
    await q(frames);
  }
  await page.key('Escape');
  const claimed = await q(`game.view().civs[${me}].claim.includes(${home429})`);
  need(claimed, `painting ${path.length} tile(s) puts clan 429's home (tile ${home429}) in Red's claim`);

  // Raise one warrior.
  await selectKey(`civ:${me}`, cap);
  const r = await page.stepper('Raise…', { n: 1, option: 'warriors', go: true });
  await q(frames);
  const armyOf = () => q(`Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp')?.id ?? null`);
  let army = await armyOf();
  need(army != null, `Raise… 1 warrior (${JSON.stringify(r)}) gives army ${army}`);
  const reach1 = await q(`game.view().civs[${me}].reach_line`);
  say(`Reach line with the army raised: "${reach1}"`);
  // The first turn with the claim over 429 and the army on the capital.
  await page.button('End turn');
  need((await q('game.inspect("#429").state.civ')) == null, `after one turn clan 429 is still unaligned under Red's claim (turn ${await turn()})`);
  need(!(await q(`game.feed.items.some((i) => i.kind === 'clanJoined' && i.clan === 429)`)), 'no feed line says clan 429 joined');
  need(!/claim/i.test(reach1), 'the Reach line names an army, not a claim');

  // AC1: march to the clan the Reach line names.
  say('\n## Goal, AC1, AC3: the army wins the clan the Reach line names\n');
  const reach2 = await q(`game.view().civs[${me}].reach_line`);
  say(`Reach line before the march: "${reach2}"`);
  const m = /clan (\d+)/.exec(reach2) ?? /clan (\d+)/.exec(reach1);
  need(m != null, `the Reach line names a clan (${m?.[1]})`);
  const k1 = Number(m[1]);
  const t1 = await q(`game.inspect('#${k1}').state.home`);
  need((await q(`game.inspect('#${k1}').state.civ`)) == null, `clan ${k1} starts unaligned`);
  const armyTile = () => q(`game.view().units[${army}]?.tile ?? null`);
  const sendTo = async (t) => {
    await selectKey(`unit:${army}`, await armyTile());
    await page.button('Move to…');
    await page.click(t);
    await q(frames);
    return q(`game.view().units[${army}].dest === ${t}`);
  };
  need(await sendTo(t1), `Move to… sends army ${army} to clan ${k1}'s home (tile ${t1})`);
  let n = 0;
  while ((await armyTile()) !== t1 && n++ < 80 && (await q(`!!game.view().units[${army}]`))) await page.button('End turn');
  need((await armyTile()) === t1, `the army stands on clan ${k1}'s home at turn ${await turn()} (${n} turns after the raise)`);
  const st1 = await q(`game.inspect('#${k1}').state`);
  need(st1.civ === me, `the clan turns Red's the turn the army ends there: inspect civ ${st1.civ}`);
  const joinedItem = await q(`game.feed.items.find((i) => i.kind === 'clanJoined' && i.clan === ${k1})?.text ?? ''`);
  need(/army/.test(joinedItem), `the feed says: "${joinedItem}"`);
  await selectKey(`clan:${k1}`, t1);
  const p1 = await page.panel();
  const civRow = p1?.numbers.find((x) => x.label === 'Civ');
  need(/won by your army/.test(civRow?.tip ?? '') || /army/.test(civRow?.tip ?? ''), `the clan panel's Civ row: "${civRow?.value}", tip "${civRow?.tip}"`);
  await page.shot(join(out, 'page-won.png'), 1);
  const won1 = await turn();

  // AC2, D7: the nearest Blue clan off Blue's capital.
  say('\n## AC2, D7: a Blue clan off Blue\'s capital\n');
  // One warrior starves a long way from home: a second army of ten is raised on the capital for this march.
  const first = army;
  await selectKey(`civ:${me}`, cap);
  // A thin store starves the march: the gift is lowered to 0 and the store fills first.
  for (let k = 0; k < 12 && (await q(`game.view().civs[${me}].gift`)) > 0; k++) await page.button('Gift −1');
  const storeOf = async () => Number(/^([\d.]+)/.exec((await page.panel()).numbers.find((x) => x.label === 'Store')?.value ?? '0')[1]);
  await selectKey(`civ:${me}`, cap);
  for (let k = 0; k < 30 && (await storeOf()) < 55; k++) {
    await page.button('End turn');
    await selectKey(`civ:${me}`, cap);
  }
  for (let k = 0; k < 40 && (await q(`game.view().civs[${me}].keep`)) < 45; k++) {
    await selectKey(`civ:${me}`, cap);
    await page.button('Keep +1');
  }
  say(`Keep raised to ${await q(`game.view().civs[${me}].keep`)}.`);
  say(`Gift lowered to ${await q(`game.view().civs[${me}].gift`)}; the store holds ${await storeOf()} at turn ${await turn()}.`);
  const r2 = await page.stepper('Raise…', { n: 10, option: 'warriors', go: true });
  await q(frames);
  army = await q(`Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp' && u.id !== ${first})?.id ?? null`);
  need(army != null, `Raise… 10 warriors (${JSON.stringify(r2.go)}) gives army ${army} on the capital`);
  const target = await q(`(() => { const v = game.view(), L = game.layout(); const me = ${me};
    const blue = Object.values(v.civs).find((c) => c.id !== me && c.name === 'Blue');
    const from = v.civs[me].capital;
    const d = (a, b) => Math.max(Math.abs(L.q[a] - L.q[b]), Math.abs(L.r[a] - L.r[b]), Math.abs(L.q[a] + L.r[a] - L.q[b] - L.r[b]));
    const ks = Object.values(v.clans).filter((k) => k.civ === blue.id && k.home !== blue.capital).sort((a, b) => d(from, a.home) - d(from, b.home) || a.id - b.id);
    return { id: ks[0].id, home: ks[0].home, blue: blue.id, bcap: blue.capital, dist: d(from, ks[0].home) }; })()`);
  say(`Nearest Blue clan: ${target.id} at tile ${target.home}, ${target.dist} steps from Red's capital (Blue ${target.blue}, capital tile ${target.bcap}).`);
  need(await sendTo(target.home), `Move to… sends army ${army} to Blue's clan ${target.id}`);
  const turnsFirst = await turn();
  // Any Blue clan the army frees on the way counts. Blue's AI answers with its own army, which can beat the freeing army off
  // the home before the second turn: each such try is told, and the army goes on to the next nearest Blue clan.
  const freedNow = (tried) => q(`Object.values(game.view().clans).find((k) => k.civ == null && k.freed === ${me} && !${JSON.stringify(tried)}.includes(k.id))?.id ?? null`);
  const gone = async () => !(await q(`!!game.view().units[${army}]`));
  const tried = [];
  let fk = null;
  for (let attempt = 1; attempt <= 4 && fk == null; attempt++) {
    let f = null;
    for (n = 0; n < 60 && f == null && !(await gone()); n++) {
      await page.button('End turn');
      f = await freedNow(tried);
    }
    if (f == null) {
      say(`Attempt ${attempt}: ${(await gone()) ? `army ${army} is gone` : 'no clan freed in 60 turns'} at turn ${await turn()}.`);
      break;
    }
    tried.push(f);
    const fr = await q(`game.inspect('#${f}').state`);
    const frTile = fr.home;
    say(`Attempt ${attempt}: clan ${f} freed at turn ${await turn()}: civ ${fr.civ}, freed ${fr.freed}, home tile ${frTile}; army on tile ${await armyTile()} (${await q(`game.view().units[${army}].people.toFixed(1)`)} people), ${(await turn()) - turnsFirst} turns after leaving.`);
    need(fr.civ == null && fr.freed === me, `the freeing turn: inspect gives civ ${fr.civ}, freed ${fr.freed}`);
    const freedText = await q(`game.feed.items.find((i) => i.kind === 'clanFreed' && i.clan === ${f})?.text ?? ''`);
    need(freedText !== '', `the feed has the clanFreed line: "${freedText}"`);
    await sendTo(frTile);
    await selectKey(`clan:${f}`, frTile);
    const row = (await page.panel())?.numbers.find((x) => x.label === 'Freed');
    need(/by you/.test(row?.value ?? '') && /one more turn/.test(row?.value ?? ''), `the panel's Freed row: "${row?.value}"`);
    if (attempt === 1) await page.shot(join(out, 'page-freed.png'), 1);
    await page.button('End turn');
    const fin = await q(`game.inspect('#${f}').state`);
    const finJoin = await q(`game.feed.items.filter((i) => i.kind === 'clanJoined' && i.clan === ${f}).map((i) => i.turn + ' ' + i.text).at(-1) ?? ''`);
    say(`  one turn on: civ ${fin.civ}, freed ${fin.freed}; feed "${finJoin}"; camps on the home: ${JSON.stringify(await q(`Object.values(game.view().units).filter((u) => u.kind === 'camp' && u.tile === ${frTile}).map((u) => ({ civ: u.civ, people: +u.people.toFixed(1) }))`))}`);
    if (fin.civ === me && fin.freed == null) fk = f;
    else {
      // The nearest Blue clan to the army, not tried.
      const next = await q(`(() => { const v = game.view(), L = game.layout(); const from = v.units[${army}]?.tile; if (from == null) return null;
        const d = (a, b) => Math.max(Math.abs(L.q[a] - L.q[b]), Math.abs(L.r[a] - L.r[b]), Math.abs(L.q[a] + L.r[a] - L.q[b] - L.r[b]));
        const ks = Object.values(v.clans).filter((k) => k.civ === ${target.blue} && k.home !== ${target.bcap} && !${JSON.stringify(tried)}.includes(k.id)).sort((x, y) => d(from, x.home) - d(from, y.home) || x.id - y.id);
        return ks[0]?.home ?? null; })()`);
      if (next != null && !(await gone())) await sendTo(next);
    }
  }
  need(fk != null, `a freed Blue clan turns Red's one turn on (${fk == null ? `none of ${JSON.stringify(tried)}` : `clan ${fk}, after ${tried.length} freed`})`);
  fk ??= tried[0];
  target.id = fk;

  // AC3: the first clan is still Red's, many turns on, with the army away.
  say('\n## AC3, D2: the first clan stays Red\'s with the army away\n');
  const c1 = await q(`game.inspect('#${k1}').state.civ`);
  need(c1 === me, `clan ${k1}: civ ${c1} at turn ${await turn()}, the army away on Blue's clan for ${(await turn()) - won1} turns`);
  const t2 = await turn();
  const civs0 = [await q(`game.inspect('#${k1}').state.civ`), await q(`game.inspect('#${target.id}').state.civ`)];
  for (let k = 0; k < 10; k++) await page.button('End turn');
  const civs1 = [await q(`game.inspect('#${k1}').state.civ`), await q(`game.inspect('#${target.id}').state.civ`)];
  const rivalOn = (k) => q(`(() => { const h = game.inspect('#${k}').state.home; return Object.values(game.view().units).some((u) => u.kind === 'camp' && u.civ !== ${me} && u.tile === h && u.people > 0); })()`);
  const feedFor = (k) => q(`game.feed.items.filter((i) => i.clan === ${k} && /Clan/.test(i.text)).map((i) => i.turn + ' ' + i.text).slice(-3)`);
  need(civs1[0] === me, `clan ${k1}, won at turn ${won1}, is civ ${civs1[0]} ten turns later (turn ${await turn()}), with no army of Red's near it`);
  say(`Clan ${target.id} (won at the second turn above): civ ${civs0[1]} then, ${civs1[1]} ten turns on; feed ${JSON.stringify(await feedFor(target.id))}; rival army on its home now: ${await rivalOn(target.id)}.`);
  need(civs1[1] === me || (await feedFor(target.id)).some((t) => /freed|joins/.test(t) && !/joins Red/.test(t)), `clan ${target.id} stays Red's unless a rival's army freed it (civ ${civs1[1]})`);

  // AC6 again, after the wins.
  say('\n## AC6, D5 after the wins\n');
  const s1 = await sums();
  need(Math.abs(s1.share - s1.standing) < 1e-6, `Red's ${s1.clans} clans and units: ${(100 * s1.share).toFixed(2)}% = Standing ${(100 * s1.standing).toFixed(2)}% (turn ${await turn()})`);
} catch (e) {
  failed = true;
  say(`- MISS: ${e.stack ?? e}`);
} finally {
  await page.close();
}

// D6: small 2 watched, no civ led, 60 turns from the pick.
say('\n## D6: small 2 watched (no civ led), 60 turns from the pick\n');
const watch = await open('');
try {
  await watch.goto('?size=small&seed=2&run=1');
  await watch.until("document.body.dataset.phase === 'choose'");
  await watch.button('Watch');
  await watch.until("document.body.dataset.phase === 'main'");
  const w0 = await watch.eval('game.view().turn');
  const f0 = await watch.eval('game.feed.items.length');
  say(`Watching from turn ${w0}.`);
  const seen = new Set();
  const armiesSeen = [];
  for (let k = 0; k < 60; k++) {
    await watch.button('End turn');
    if (k % 5 === 4) {
      const info = await watch.eval(`(() => { const v = game.view();
        return Object.values(v.units).filter((u) => u.kind === 'camp').map((u) => game.inspect('#' + u.id)).map((d) => ({ id: d.id, civ: d.state.civ, tile: d.at.tile, why: d.notes?.[0]?.text ?? null, all: (d.notes ?? []).map((x) => x.turn + ' ' + x.text) })); })()`);
      armiesSeen.push({ turn: await watch.eval('game.view().turn'), armies: info });
      for (const a of info) for (const t of a.all) seen.add(t.replace(/^\d+ /, ''));
    }
  }
  const items = await watch.eval(`game.feed.items.filter((i) => i.kind === 'clanJoined' || i.kind === 'clanFreed').map((i) => ({ turn: i.turn, kind: i.kind, text: i.text }))`);
  const byArmy = items.filter((i) => i.kind === 'clanJoined' && /army/.test(i.text));
  const freed = items.filter((i) => i.kind === 'clanFreed');
  say(`After 60 turns (turn ${await watch.eval('game.view().turn')}): the feed has ${byArmy.length} clanJoined by army and ${freed.length} clanFreed.`);
  for (const i of items.slice(0, 14)) say(`  - turn ${i.turn} ${i.kind}: ${i.text}`);
  for (const a of armiesSeen) {
    if (a.turn % 20 !== 1 && a.turn !== 341) continue;
    say(`  Armies at turn ${a.turn}: ${a.armies.length}`);
    for (const x of a.armies.slice(0, 6)) say(`    - army ${x.id} (civ ${x.civ}): latest "${x.why}"; goal: ${x.all.find((t) => /goes to (win|free) clan|defends clan|keeps its capital/.test(t)) ?? 'none in its notes'}`);
  }
  // Select one AI army as a player does and read the reasons its panel lists.
  const camp = await watch.eval(`(() => { const u = Object.values(game.view().units).find((x) => x.kind === 'camp'); return u ? { id: u.id, tile: u.tile, civ: u.civ } : null; })()`);
  if (camp) {
    for (let k = 0; k < 14 && (await watch.data()).selected !== `unit:${camp.id}`; k++) {
      await watch.click(camp.tile);
      await watch.eval(frames);
    }
    const pr = await watch.panel();
    say(`Selected AI army ${camp.id} (civ ${camp.civ}): panel "${pr?.name}", doing "${pr?.doing}", reasons ${JSON.stringify((pr?.reasons ?? []).slice(0, 4))}`);
  }
  need(byArmy.length > 0, 'AI armies win clans on the watched game (clanJoined by army in the feed)');
  need(freed.length > 0, 'the feed shows ClanFreed lines');
  const named = [...seen].filter((s) => /(goes to (win|free) clan|defends clan|keeps its capital)/i.test(s));
  say(`- ${named.length > 0 ? 'seen' : 'NOT SEEN'} (a note, not a check): an AI army's reasons name the clan it goes to win or defend: ${named.length} of ${seen.size} distinct reasons${named[0] ? `, e.g. "${named[0]}"` : ''}. Reasons seen instead: ${JSON.stringify([...seen].filter((t) => /marches on|marching to|stands|rival army/.test(t)).slice(0, 4))}.`);
  void f0;
} catch (e) {
  failed = true;
  say(`- MISS: ${e.stack ?? e}`);
} finally {
  await watch.close();
}

say('\n## Shots\n');
say('- `page-won.png`: the first clan won by the army, its panel open.');
say('- `page-freed.png`: Blue\'s clan the turn it is freed, the panel\'s Freed row.');
say(`\n${failed ? 'RESULT: MISS' : 'RESULT: all checks pass'}`);
writeFileSync(join(out, 'page.md'), lines.join('\n') + '\n');
process.exit(failed ? 1 : 0);
