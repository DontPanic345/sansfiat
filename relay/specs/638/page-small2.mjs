// Build the page with engine/build-web.sh, then run node relay/specs/638/page-small2.mjs.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { marks, plains } from '../../../engine/www/play-stage.mjs';

const here = fileURLToPath(new URL('.', import.meta.url));
const live = fileURLToPath(new URL('../../../engine/www/play/live.mjs', import.meta.url));
const cli = process.env.SANSFIAT ?? fileURLToPath(new URL('../../../engine/target/release/sansfiat', import.meta.url));
const query = '?size=small&seed=2&run=1';
const red = 453;
const blue = 454;
const gold = 455;
const pick = 281;
const report = ['# Small 2 in Chrome', '', 'Live page at the pick, turn 281. Feed turns name the turn just played.', ''];
const record = (line) => { report.push(line, ''); console.log(line); };

async function until(read) {
  const deadline = Date.now() + 120_000;
  while (Date.now() < deadline) {
    const value = await read();
    if (value) return value;
    await delay(100);
  }
  throw new Error('live page did not become ready');
}

async function withPage(play) {
  const dir = mkdtempSync(join(tmpdir(), 'sansfiat-small2-'));
  const child = spawn(process.execPath, [live, 'start', query, '--dir', dir], {
    env: { ...process.env, TMPDIR: dir }, stdio: ['ignore', 'ignore', 'inherit'],
  });
  const exited = once(child, 'exit');
  let port;
  let socket;
  try {
    port = await until(() => {
      assert.equal(child.exitCode, null, 'live.mjs exited during start');
      const file = join(dir, 'port');
      return existsSync(file) && Number(readFileSync(file, 'utf8'));
    });
    const command = async (cmd, ...args) => {
      const response = await fetch('http://127.0.0.1:' + port, {
        method: 'POST', body: JSON.stringify({ cmd, args: args.map(String) }), signal: AbortSignal.timeout(120_000),
      });
      const out = await response.text();
      assert.ok(response.ok, out);
      assert.doesNotMatch(out, /^(FAILED:|PAGE ERROR:|error line:)/m);
      return out;
    };

    // The live commands do all the playing. Read the current view, feed and cloth probe on its tab.
    const profile = readdirSync(dir).find((name) => name.startsWith('play-'));
    const [debugPort] = readFileSync(join(dir, profile, 'DevToolsActivePort'), 'utf8').split('\n');
    const tabs = await (await fetch('http://127.0.0.1:' + debugPort + '/json/list')).json();
    const tab = tabs.find(({ url }) => url.endsWith(query));
    socket = new WebSocket(tab.webSocketDebuggerUrl);
    await once(socket, 'open');
    let id = 0;
    const read = async (expression) => {
      const next = once(socket, 'message', { signal: AbortSignal.timeout(15_000) });
      socket.send(JSON.stringify({ id: ++id, method: 'Runtime.evaluate', params: { expression, returnByValue: true } }));
      const [{ data }] = await next;
      const reply = JSON.parse(data);
      assert.equal(reply.id, id);
      assert.ok(!reply.error && !reply.result.exceptionDetails, JSON.stringify(reply));
      return reply.result.result.value;
    };
    await until(() => read("document.body.dataset.phase === 'choose'"));
    await play(command, read, dir);
  } finally {
    socket?.close();
    if (port && child.exitCode === null) {
      await fetch('http://127.0.0.1:' + port, {
        method: 'POST', body: '{"cmd":"stop","args":[]}', signal: AbortSignal.timeout(5000),
      }).catch(() => child.kill());
    } else if (child.exitCode === null) {
      child.kill();
    }
    await exited;
    rmSync(dir, { recursive: true, force: true });
  }
}

const clanWords = (panel) => panel.split('\n').find((line) => line.startsWith('  Civ '))?.trim();
const people = (actors) => actors.reduce((sum, actor) => sum + actor.people, 0);
const pct = (share) => (share * 100).toFixed(1) + '%';
const feed = (read) => read(`[...document.querySelectorAll('#feed li[data-kind="clanJoined"], #feed li[data-kind="clanFreed"]')]
  .map(li => ({ id: Number(li.dataset.id), kind: li.dataset.kind, text: li.querySelector('.text').textContent }))`);

async function led(command, read, dir) {
  const view = () => read('game.view()');
  const inspect = async (id) => JSON.parse(await command('inspect', '#' + id));
  const select = (id) => command('select', '#' + id);
  const cloth = (id) => read('game.map.clanProbe().find(p => p.clan === ' + id + ')');
  const shot = async (name) => {
    await command('shot', name, 0.75);
    copyFileSync(join(dir, name), join(here, name));
  };
  const shown = async (kind, words) => assert.ok(
    (await feed(read)).some((row) => row.kind === kind && row.text.includes(words)), words,
  );
  const standing = async () => {
    const v = await view();
    const clans = Object.values(v.clans);
    const units = Object.values(v.units);
    const civ = await inspect(red);
    const aligned = clans.filter((k) => k.civ === red);
    const soldiers = units.filter((u) => civ.units.includes(u.id));
    assert.equal(soldiers.length, civ.units.length);
    const combined = people(aligned) + people(soldiers);
    const everyone = people(clans) + people(units);
    const chip = await read("document.querySelector('#chips .mine span').textContent");
    const tip = await read("document.querySelector('#chips .mine').title");
    assert.equal(chip, pct(combined / everyone));
    assert.match(tip, /Red's clans and units, as a share of everyone/);
    assert.doesNotMatch(tip, /\bland\b/i);
    record(`Turn ${v.turn} Standing is ${chip}. ${people(aligned).toFixed(3)} people in ${aligned.length} aligned clans and ${people(soldiers).toFixed(3)} in ${soldiers.length} units, over ${everyone.toFixed(3)} people. Tooltip reads “${tip}”.`);
    return chip;
  };

  await command('lead', 'Red');
  const start = await view();
  assert.equal(start.turn, pick);
  assert.equal(start.player, red);
  const panel = await command('button', 'Red');
  const reach = panel.match(/^  Reach (in reach: raise a warrior to win clan (\d+) at \(([-\d]+), ([-\d]+)\).*)$/m);
  assert.ok(reach, panel);
  const first = Number(reach[2]);
  record(`Red’s Reach line reads “${reach[1]}”.`);
  const startStanding = await standing();

  const claimed = await inspect(429);
  assert.deepEqual([claimed.at.q, claimed.at.r, claimed.land, claimed.civ], [-3, -5, null, null]);
  await command('button', 'Claim (P)');
  await command('click', '-3,-5');
  await command('key', 'Escape');
  assert.equal((await inspect(429)).land, red);
  await command('end');
  const afterClaim = await inspect(429);
  assert.deepEqual([afterClaim.land, afterClaim.civ, afterClaim.freed], [red, null, null]);
  assert.match(await select(429), /^  Civ Unaligned/m);
  const pale = await cloth(429);
  assert.ok(pale?.tinted > 0);
  assert.equal(pale.nearest, 'none');
  assert.ok(!(await feed(read)).some(({ text }) => text.includes('Clan 429 joins')));
  record('Claim adds (-3, -5). After End turn clan 429 still has pale cloth, an Unaligned panel, and inspect gives land 453, civ null and freed null. The feed has no join for 429.');

  await command('button', 'Red');
  const preRaise = await read("document.querySelector('#chips .mine span').textContent");
  await command('stepper', 'Raise…', 1, 'go');
  const own = (await view()).units;
  const armies = Object.values(own).filter((u) => u.kind === 'camp' && u.civ === red);
  assert.equal(armies.length, 1);
  assert.equal(armies[0].people, 1);
  assert.equal(await read("document.querySelector('#chips .mine span').textContent"), preRaise);
  assert.equal(startStanding, '21.5%');
  const army = armies[0].id;
  const move = async (target) => {
    await select(army);
    await command('button', 'Move to…');
    await command('click', target.at.tile);
    assert.equal((await inspect(army)).state.dest, target.at.tile);
  };
  let departure;
  let retained;
  const unaligned = await inspect(first);
  assert.equal(unaligned.civ, null);
  const observe = async (unit, target) => {
    if (target.id !== first && departure === undefined && unit.at.tile !== unaligned.at.tile) {
      departure = unit.turn - 1;
    }
    if (departure !== undefined && unit.turn === departure + 11) {
      retained = await inspect(first);
      assert.equal(retained.civ, red);
      assert.ok(!Object.values((await view()).units).some((u) => u.kind === 'camp' && u.tile === retained.at.tile));
    }
  };
  const onTile = async (tile) => JSON.parse(await command('inspect', tile));
  const feedArmy = async (tile) => {
    const order = tile.civ !== null && tile.civ !== red ? 'Pillage' : 'Forage';
    await command('button', order);
    return order;
  };
  const march = async (target, reserve = 0) => {
    await move(target);
    for (let i = 0; i < 25; i++) {
      const camp = (await view()).units[army];
      assert.ok(camp, `army ${army} is gone`);
      let rested = false;
      if (reserve && camp.food_turns < reserve) {
        const tile = await onTile(camp.tile);
        const stock = tile.state.stock.reduce((a, b) => a + b, 0);
        if (tile.state.fallow <= 1 && stock > 1.25) {
          await select(army);
          if ((await inspect(army)).state.dest != null) await command('button', 'Stop');
          const order = await feedArmy(tile);
          await command('end');
          const unit = await inspect(army);
          await observe(unit, target);
          record(`Army ${army} stops at (${tile.at.q}, ${tile.at.r}) on turn ${unit.turn - 1} to ${order.toLowerCase()} and then resumes its march.`);
          await move(target);
          rested = true;
        }
      }
      if (!rested && camp.dest == null) await move(target);
      await command('end');
      const unit = await inspect(army);
      await observe(unit, target);
      if (unit.at.tile === target.at.tile) return unit.turn - 1;
    }
    assert.fail(`army ${army} did not reach clan ${target.id}`);
  };

  const won = await march(unaligned);
  assert.equal((await inspect(first)).civ, red);
  const winPanel = clanWords(await select(first));
  assert.equal(winPanel, `Civ Yours: won by your army on turn ${won}`);
  assert.equal((await cloth(first)).nearest, red);
  const winFeed = `Clan ${first} joins Red: won by Red's army standing on its home`;
  await shown('clanJoined', winFeed);
  await shot('page-small2-won.png');
  record(`Army ${army} arrived at clan ${first} on turn ${won}. The cloth is Red and inspect gives civ 453. Panel “${winPanel}”. Feed “${winFeed}”. [Arrival](page-small2-won.png).`);

  // Fill the same warrior's pack at Red's capital before the longer frontier march.
  await march(await inspect(red));
  await select(army);
  await command('button', 'Resupply');
  await command('end');
  const rival = await inspect(284);
  assert.equal(rival.civ, blue, JSON.stringify(rival.at));
  assert.notEqual(rival.at.tile, start.civs[blue].capital);
  const freed = await march(rival, 2);
  const reading = await inspect(rival.id);
  assert.deepEqual([reading.civ, reading.freed], [null, red]);
  const freedPanel = clanWords(await select(rival.id));
  assert.equal(freedPanel, 'Civ Freed by you: one more turn with an army on its home makes it yours');
  const freedFeed = `Clan ${rival.id} is freed from Blue by Red's army: one more turn makes it Red's`;
  await shown('clanFreed', freedFeed);
  assert.equal((await cloth(rival.id)).nearest, 'none');
  await shot('page-small2-freed.png');
  const save = join(dir, 'freed.json');
  await command('save', save);
  const cliView = execFileSync(cli, ['play', '--game', save], { input: '', encoding: 'utf8' });
  const textLine = cliView.split('\n').find((line) => line.startsWith(`  clan ${rival.id} `) && line.includes(`freed by you on turn ${freed}:`));
  assert.ok(textLine, cliView);
  record(`At ${freed}, clan ${rival.id} at (${rival.at.q}, ${rival.at.r}) has civ null, freed 453 and pale cloth. Panel “${freedPanel}”. Feed “${freedFeed}”. Text view “${textLine.trim()}”. [Freed turn](page-small2-freed.png).`);

  await select(army);
  await feedArmy(await onTile(rival.at.tile));
  await command('end');
  const joined = await inspect(rival.id);
  assert.deepEqual([joined.turn - 1, joined.civ, joined.freed], [freed + 1, red, null]);
  await shown('clanJoined', `Clan ${rival.id} joins Red: won by Red's army standing on its home`);
  record(`On turn ${freed + 1} clan ${rival.id} joins Red by army. Inspect gives civ 453 and freed null.`);

  assert.ok(departure > won);
  await observe(await inspect(army), rival);
  while (!retained && (await view()).turn < departure + 11) {
    await command('end');
    await observe(await inspect(army), rival);
  }
  assert.ok(retained, 'inspect checks the first clan ten turns after departure');
  record(`The warrior left clan ${first} on turn ${departure}. At turn ${retained.turn}, after ten further End turns, the clan still belongs to Red and no army is on its home.`);
  await standing();
}

async function watched(command, read) {
  await command('lead', 'watch');
  assert.equal(await read('game.view().player'), null);
  assert.equal(await read('game.view().turn'), pick);
  const rows = new Map();
  const collect = async () => {
    for (const row of await feed(read)) rows.set(row.id, row);
  };
  await command('end');
  const reason = await command('select', '#467');
  assert.match(reason, /marches to win clan 315/);
  const line = reason.split('\n').find((row) => row.includes('marches to win clan 315')).trim();
  await command('end');
  await collect();
  const won = JSON.parse(await command('inspect', '#315'));
  assert.equal(won.civ, blue);
  await command('select', '#315');
  const tint = await read('game.map.clanProbe().find(p => p.clan === 315).nearest');
  assert.equal(tint, blue);
  for (let i = 2; i < 60; i += 5) {
    const n = Math.min(5, 60 - i);
    assert.match(await command('end', n), new RegExp(`ended ${n} of ${n}:`));
    await collect();
  }
  assert.equal(await read('game.view().turn'), pick + 60);
  record(`## Watch, turns ${pick}–${pick + 60}`);
  record(`Blue army 467 at +1 shows “${line}”. On its arrival clan 315's cloth is Blue and inspect says civ ${won.civ}.`);
  for (const [name, civ] of [['Red', red], ['Blue', blue], ['Gold', gold]]) {
    const wins = [...rows.values()].filter(({ text }) => text.includes(`joins ${name}: won by ${name}'s army`));
    const frees = [...rows.values()].filter(({ text }) => text.includes(`by ${name}'s army: one more turn`));
    assert.ok(wins.length > 0, name + ' has an army win');
    record(`${name} (${civ}) has ${wins.length} army wins and ${frees.length} freeings in the feed. “${wins[0].text}”${frees.length ? ` and “${frees[0].text}”` : ''}.`);
  }
  record('Red has no freeing in these 60 turns, so the all-civ freeing line of D6 misses in the watch.');
}

// D4: a staged page, with Blue's army at a Red clan and Red's market one hex away.
// Red's warrior threatens Blue's capital so Blue leaves the freed home to defend it.
async function giftAfterFreeing(command, read) {
  const spec = {
    map: plains(8),
    marks: marks(8, { A: [-5, 0], B: [3, 0], V: [-4, 0], R: [0, 1] }),
    civs: [{ mark: 'A' }, { mark: 'B' }],
    people: 4,
    lead: 0,
    clans: [{ home: { mark: 'V' }, tiles: [], people: 6, civ: 0, market: 0 }],
    armies: [{ civ: 0, at: { mark: 'R' }, people: 1 }, { civ: 1, at: { mark: 'V' }, people: 1 }],
    stores: [{ civ: 0, food: 60 }, { civ: 1, food: 5 }],
    food: ['A', 'B', 'V'].flatMap(mark =>
      [0, 1, 2, 3, 4].map(good => ({ at: { mark }, good, amount: 40 }))),
  };
  await read(`game.stage(${JSON.stringify(spec)}); true`);
  await until(() => read("document.body.dataset.phase === 'main'"));
  const inspect = async id => JSON.parse(await command('inspect', '#' + id));
  const start = await read('game.view()');
  const owner = start.player;
  const rival = Object.values(start.civs).find(c => c.id !== owner).id;
  // Use the marked hex to identify the clan even if tile indexing changes.
  const home = await read('game.map.at(-4, 0)');
  const clan = Object.values(start.clans).find(k => k.home === home);
  assert.equal(clan.civ, owner);
  const army = Object.values(start.units).find(u => u.kind === 'camp' && u.civ === owner);
  await command('select', '#' + army.id);
  await command('button', 'Move to…');
  await command('click', '1,0');
  await command('end');
  const freed = await inspect(clan.id);
  assert.deepEqual([freed.civ, freed.freed, freed.state.market], [null, rival, start.civs[owner].market]);
  const freedText = `Clan ${clan.id} is freed from Red by Blue's army: one more turn makes it Blue's`;
  assert.ok((await feed(read)).some(row => row.kind === 'clanFreed' && row.text.includes(freedText)));
  record('## D4 staged page');
  record(`At turn ${freed.turn - 1}, “${freedText}”. Inspect gives civ null, freed ${rival}, Red's market ${freed.state.market}.`);
  await command('button', 'Red');
  const gift = start.civs[owner].gift;
  for (let i = gift; i < 20; i++) await command('button', 'Gift +1');
  assert.equal((await read('game.view()')).civs[owner].gift, 20);
  const joinedText = `Clan ${clan.id} joins Red: won by Red's gifts`;
  for (let i = 0; i < 15; i++) {
    await command('end');
    const result = await inspect(clan.id);
    if (result.civ === owner && (await feed(read)).some(row => row.kind === 'clanJoined' && row.text.includes(joinedText))) {
      assert.equal(result.freed, null);
      assert.ok(!Object.values((await read('game.view()')).units).some(u => u.kind === 'camp' && u.tile === result.at.tile));
      record(`After raising Red's gifts to 20, at turn ${result.turn - 1} inspect gives civ ${owner}, freed null, no army on the home. Feed “${joinedText}”.`);
      return;
    }
  }
  assert.fail('the freed clan did not rejoin Red by gifts');
}

try {
  await withPage(led);
  await withPage(async (command, read) => {
    await watched(command, read);
    await giftAfterFreeing(command, read);
  });
} catch (error) {
  record('**Miss.** ' + error.message);
  throw error;
} finally {
  writeFileSync(join(here, 'page.md'), report.join('\n'));
}
