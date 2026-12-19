import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const output = fileURLToPath(new URL('.', import.meta.url));
const live = fileURLToPath(new URL('../../../engine/www/play/live.mjs', import.meta.url));
const query = '?size=small&seed=2&run=1';
const report = ['# Small 2 in Chrome', '', `live.mjs start "${query}", lead Red from the pick.`, ''];

async function visit(play) {
  const dir = mkdtempSync(join(tmpdir(), 'sansfiat-small2-'));
  const server = spawn(process.execPath, [live, 'start', query, '--dir', dir], {
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  let port;
  async function command(cmd, ...args) {
    const result = await fetch(`http://127.0.0.1:${port}`, {
      method: 'POST', body: JSON.stringify({ cmd, args: args.map(String) }),
    });
    const text = await result.text();
    assert.doesNotMatch(text, /^(FAILED:|PAGE ERROR:|error line:)/m);
    return text;
  }
  try {
    await Promise.race([
      once(server.stdout, 'data'),
      once(server, 'exit').then(([code]) => { throw Error(`live start exited ${code}`); }),
    ]);
    port = readFileSync(join(dir, 'port'), 'utf8').trim();
    for (let n = 0; ; n++) {
      if (/^pick:/m.test(await command('look'))) break;
      assert.ok(n < 240, 'Small 2 never reached the pick');
      await new Promise((resolve) => setTimeout(resolve, 250));
    }
    await play(command, dir);
  } finally {
    if (port) await command('stop');
    else server.kill();
    rmSync(dir, { recursive: true, force: true });
  }
}

const ids = (list) => [...list.matchAll(/^#(\d+) /gm)].map((m) => Number(m[1]));
const record = (title, text) => report.push(`## ${title}`, '', '~~~text', text, '~~~', '');

async function led(cmd, dir) {
  const inspect = async (id) => JSON.parse(await cmd('inspect', `#${id}`));
  const select = (id) => cmd('select', `#${id}`);
  const end = () => cmd('end');
  const shot = async (name) => {
    await cmd('shot', name);
    copyFileSync(join(dir, `${name}.png`), join(output, `${name}.png`));
    report.push(`[${name}](${name}.png)`, '');
  };
  await cmd('lead', 'Red');
  const red = 453;
  const blue = 454;
  const reach = await cmd('button', 'Red');
  const target = Number(reach.match(/raise a warrior to win clan (\d+)/i)?.[1]);
  assert.ok(target);
  assert.equal((await inspect(429)).state.civ, null);
  await cmd('button', 'Claim (P)');
  await cmd('click', '-3,-5');
  await cmd('key', 'Escape');
  const claim = await end();
  assert.equal((await inspect(429)).state.civ, null);
  assert.doesNotMatch(claim, /Clan 429 joins/);
  assert.ok((await inspect(red)).state.claim.includes((await inspect(429)).at.tile));
  record('Claim and Reach', `Reach names clan ${target}. Red claims clan 429’s home. The clan stays unaligned.\n${await select(429)}`);

  async function raise(people) {
    await cmd('button', 'Red');
    const before = new Set(ids(await cmd('list', 'units')));
    await cmd('stepper', 'Raise…', people, 'warriors', 'go');
    const id = ids(await cmd('list', 'units')).find((unit) => !before.has(unit));
    return id;
  }
  const first = await raise(1);
  assert.equal((await inspect(first)).state.people, 1);
  async function march(army, id) {
    await select(army);
    await cmd('button', 'Move to…');
    const order = await cmd('click', `#${id}`);
    assert.match(order, /marching to/i);
  }
  await march(first, target);
  async function arrive(army, id) {
    for (let n = 0; n < 60; n++) {
      const text = await end();
      assert.ok(ids(await cmd('list', 'units')).includes(army), text);
      if ((await inspect(army)).at.tile === (await inspect(id)).at.tile) return text;
    }
    assert.fail(`Army ${army} did not reach clan ${id}`);
  }
  const joined = await arrive(first, target);
  assert.equal((await inspect(target)).state.civ, red);
  assert.match(joined, new RegExp(`Clan ${target} joins Red: won by Red's army`));
  const won = await select(target);
  assert.match(won, /Yours: won by your army/);
  record('First win', `${joined}\n${won}`);
  await shot('page-small2-won');

  await march(first, red);
  // The first warrior's pack cannot sustain the march from clan 2 to Blue.
  // Send it home, then raise a fresh party for the defended eastern crossing.
  await end();
  const second = await raise(4);
  const raised = (await inspect(second)).state.people;
  assert.ok(raised >= 1);
  const rival = 343;
  const blueClan = await inspect(rival);
  assert.equal(blueClan.state.civ, blue);
  assert.notEqual(blueClan.at.tile, (await inspect(blue)).at.tile);
  await march(second, rival);
  const freed = await arrive(second, rival);
  const state = (await inspect(rival)).state;
  assert.equal(state.civ, null);
  assert.equal(state.freed, red);
  assert.match(freed, new RegExp(`Clan ${rival} is freed from Blue by Red's army`));
  const panel = await select(rival);
  assert.match(panel, /Freed by you: one more turn with an army on its home makes it yours/);
  record('Freeing', `Army ${second} starts at the capital with ${raised} warriors.\n${freed}\n${panel}\ninspect gives civ ${state.civ}, freed ${state.freed}.`);
  await shot('page-small2-freed');
  const wonRival = await end();
  assert.equal((await inspect(rival)).state.civ, red);
  assert.match(wonRival, new RegExp(`Clan ${rival} joins Red: won by Red's army`));
  for (let n = 0; n < 10; n++) await end();
  assert.equal((await inspect(target)).state.civ, red);
  record('Second win and persistence', `${wonRival}\nArmy ${first} marched back toward the capital. Clan ${target} remains Red’s ten further turns later.`);

  const holdings = await Promise.all([
    ...ids(await cmd('list', 'clans')), ...ids(await cmd('list', 'units')),
  ].map(inspect));
  const total = holdings.reduce((sum, h) => sum + h.state.people, 0);
  const ours = holdings.filter((h) => h.state.civ === red).reduce((sum, h) => sum + h.state.people, 0);
  const tip = await cmd('tip', '.chip[data-civ="453"]');
  const pct = (100 * ours / total).toFixed(1);
  assert.match(tip, /clans and units/);
  assert.ok(tip.includes(`Standing ${pct}%`), tip);
  assert.ok((await cmd('look')).includes(`Red ${pct}%`));
  record('Standing', `${ours.toFixed(3)} / ${total.toFixed(3)} = ${pct}%\n${tip}`);
}

async function watched(cmd) {
  await cmd('lead', 'watch');
  const events = [];
  for (let n = 0; n < 60; n++) {
    const text = await cmd('end');
    assert.match(text, /ended 1 of 1/);
    events.push(...(text.match(/(?:Clan \d+ joins (?:Red|Blue|Gold): won by [^|\n]+ army[^|\n]*|Clan \d+ is freed from [^|\n]+)/g) ?? []).map((event) => event.trim()));
  }
  for (const name of ['Red', 'Blue', 'Gold']) {
    const wins = events.filter((event) => event.includes(`joins ${name}`)).length;
    const freeings = events.filter((event) => event.includes(`by ${name}'s army:`)).length;
    assert.ok(wins > 0, `${name} won no clans by army in the watched feed`);
    report.push(`${name} wins ${wins} clans by army and frees ${freeings} through turn 341.`, '');
  }
  const reasons = await cmd('select', '#585');
  assert.match(reasons, /because .*clan/);
  record('Watched for 60 turns', [...events, reasons].join('\n'));
}

try {
  await visit(led);
  await visit(watched);
} catch (error) {
  record('Failure', String(error));
  throw error;
} finally {
  writeFileSync(join(output, 'page.md'), report.join('\n'));
}
