import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const live = fileURLToPath(new URL('../../../engine/www/play/live.mjs', import.meta.url));
const output = fileURLToPath(new URL('.', import.meta.url));
const query = '?size=small&seed=2&run=1';
const red = 453;
const blue = 454;
const evidence = ['# Small 2, on the page', '', 'With the release CLI and web build in place, reproduce with `node relay/specs/638/page-small2.mjs`.'];
let call;
let stop;

async function open() {
  const dir = mkdtempSync(join(tmpdir(), 'small2-'));
  const child = spawn(process.execPath, [live, 'start', query, '--dir', dir]);
  child.stderr.pipe(process.stderr);
  let port;
  stop = async () => {
    if (child.exitCode === null && child.signalCode === null) {
      const closed = once(child, 'exit');
      if (port) await call('stop');
      else child.kill();
      await closed;
    }
    rmSync(dir, { recursive: true, force: true });
  };
  const [ready] = await Promise.race([
    once(child.stdout, 'data'),
    once(child, 'exit').then(([code]) => { throw Error(`live startup exited ${code}`); }),
  ]);
  assert.match(String(ready), /live page up/);
  port = readFileSync(join(dir, 'port'), 'utf8').trim();
  call = async (cmd, ...args) => {
    const response = await fetch(`http://127.0.0.1:${port}`, {
      method: 'POST', body: JSON.stringify({ cmd, args }), signal: AbortSignal.timeout(60_000),
    });
    assert.ok(response.ok);
    const text = await response.text();
    assert.doesNotMatch(text, /^FAILED:|^PAGE ERROR:|^error line:/m);
    return text;
  };
  for (let i = 0; ; i++) {
    if ((await call('look')).includes('pick:')) break;
    assert.ok(i < 300, 'the pre-game reaches the pick');
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  return async (name) => {
    await call('shot', name, '0.8');
    copyFileSync(join(dir, `${name}.png`), join(output, `${name}.png`));
    evidence.push('', `![${name}](${name}.png)`);
  };
}

const inspect = async (id) => JSON.parse(await call('inspect', `#${id}`));
const select = (id) => call('select', `#${id}`);
const end = async () => {
  const text = await call('end');
  assert.match(text, /^ended 1 of 1:/);
  assert.match(text, /^turn \d+ · Main game/m);
  return text;
};
const lines = (text, pattern) => text.split('\n').filter((line) => pattern.test(line));
function record(...items) {
  evidence.push('', ...items.map((item) => `> ${item}`));
}
function feed(text, pattern) {
  const event = lines(text, /^feed /).flatMap((line) => line.split(' | ')).find((item) => pattern.test(item));
  assert.ok(event, `feed lacks ${pattern} in:\n${text}`);
  record(event);
}
async function march(army, clan) {
  await select(army);
  await call('button', 'Move to…');
  await call('click', `#${clan}`);
  assert.equal((await inspect(army)).state.dest, (await inspect(clan)).at.tile);
}
async function standing() {
  const ids = async (kind) => [...(await call('list', kind)).matchAll(/^#(\d+) /gm)].map((m) => +m[1]);
  let total = 0;
  let clans = 0;
  let peopleInUnits = 0;
  let count = 0;
  for (const kind of ['clans', 'units']) {
    for (const id of await ids(kind)) {
      const { state } = await inspect(id);
      total += state.people;
      if (state.civ === red) {
        if (kind === 'clans') {
          clans += state.people;
          count++;
        } else peopleInUnits += state.people;
      }
    }
  }
  const bar = await call('button', 'Red');
  const share = (100 * (clans + peopleInUnits) / total).toFixed(1);
  assert.equal(bar.match(/^turn .*Standing: Red ([\d.]+)%/m)?.[1], share);
  const [tip] = lines(await call('tip', 'Standing'), /^tooltip:/);
  assert.match(tip, /aligned clans and units, as a share of everyone/);
  assert.doesNotMatch(tip, /\bland\b/);
  record(tip, `Red has ${clans.toFixed(3)} people in ${count} clans and ${peopleInUnits.toFixed(3)} in units. Their share of ${total.toFixed(3)} people is ${share}%, as on the bar.`);
}

try {
  const shot = await open();
  const pick = await call('lead', 'Red');
  assert.match(pick, /^turn 281 /);
  const reach = pick.match(/Reach .*raise a warrior to win clan (\d+) at \((-?\d+, -?\d+)\)/);
  assert.ok(reach);
  const target = +reach[1];
  record(reach[0]);
  assert.equal((await inspect(429)).civ, null);
  assert.equal((await inspect(429)).land, null);
  await call('button', 'Red');
  await call('button', 'Claim (P)');
  await call('click', '#429');
  await call('key', 'Escape');
  assert.equal((await inspect(429)).land, red);
  const before = await call('button', 'Red');
  const raised = await call('stepper', 'Raise…', '1', 'warriors', 'go');
  assert.equal(lines(before, /^turn/)[0], lines(raised, /^turn/)[0]);
  const army = +(await call('list', 'units')).match(/^#(\d+) .*civ 453, kind camp, people 1$/m)?.[1];
  assert.ok(army);
  assert.equal((await inspect(army)).state.stack[0], 1);
  assert.equal((await inspect(target)).civ, null);
  await march(army, target);
  const home = (await inspect(target)).at.tile;
  let win;
  for (let i = 0; i < 8; i++) {
    win = await end();
    if (i === 0) {
      assert.doesNotMatch(win, /Clan 429 joins/);
      const claim = await inspect(429);
      assert.equal(claim.land, red);
      assert.equal(claim.civ, null);
      assert.ok(!claim.events.some((event) => event.kind === 'clanJoined' && event.turn >= 281));
      assert.match(await select(429), /Civ None/);
      record(`Turn ${claim.turn}, clan 429 at (-3, -5) has land ${claim.land}, civ null and no join since the pick.`);
      await select(army);
    }
    const unit = await inspect(army);
    const clan = await inspect(target);
    if (unit.at.tile === home) {
      assert.equal(clan.civ, red);
      break;
    }
    assert.equal(clan.civ, null);
  }
  feed(win, new RegExp(`Clan ${target} joins Red: won by Red's army standing on its home`));
  const won = await inspect(target);
  assert.equal((await inspect(army)).at.tile, home);
  const panel = await select(target);
  assert.match(panel, /Yours: won by your army on turn \d+/);
  record(...lines(panel, /^panel:|Yours: won/));
  await shot('small2-won');

  // Refill at the capital before the longer march to Blue.
  await march(army, red);
  for (let i = 0; i < 3; i++) await end();
  assert.equal((await inspect(army)).at.tile, (await inspect(red)).at.tile);
  // Let the pack refill before leaving the capital again.
  await end();
  await end();
  const rival = 233;
  const prior = await inspect(rival);
  assert.equal(prior.civ, blue);
  assert.notEqual(prior.at.tile, (await inspect(blue)).at.tile);
  await march(army, rival);
  for (let i = 0; i < 12; i++) {
    const turn = await end();
    const clan = await inspect(rival);
    if (clan.civ === blue) continue;
    assert.equal(clan.civ, null);
    assert.equal(clan.freed, red);
    const unit = await inspect(army);
    assert.equal(unit.at.tile, clan.at.tile);
    feed(turn, /Clan 233 is freed from Blue by Red's army: one more turn makes it Red's/);
    if (unit.state.dest !== null) {
      await select(army);
      await call('button', 'Stop');
    }
    const detail = await select(rival);
    assert.match(detail, /Freed by you: one more turn with an army on its home makes it yours/);
    record(...lines(detail, /^panel:|Freed by you/), `inspect at ${clan.turn} gives civ null and freed ${clan.freed}.`);
    await shot('small2-freed');
    const folder = mkdtempSync(join(tmpdir(), 'small2-save-'));
    try {
      const save = join(folder, 'freed.json');
      await call('save', save);
      const cli = fileURLToPath(new URL('../../../engine/target/release/sansfiat', import.meta.url));
      const text = execFileSync(cli, ['play', '--game', save], { input: '', encoding: 'utf8' });
      const [freedEvent] = lines(text, /Clan 233 is freed from Blue by Red's army: one more turn/);
      const [freedClan] = lines(text, /^  clan 233 .*freed by you on turn .* on its home makes it yours/);
      assert.ok(freedEvent && freedClan, 'the CLI feed and unaligned list both show the freed clan');
      record(freedEvent.trim(), freedClan.trim());
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
    feed(await end(), /Clan 233 joins Red: won by Red's army standing on its home/);
    const next = await inspect(rival);
    assert.equal(next.turn, clan.turn + 1);
    assert.equal(next.civ, red);
    assert.equal(next.freed, null);
    record(`inspect at ${next.turn} gives civ ${next.civ} and freed null.`);
    break;
  }
  assert.equal((await inspect(rival)).civ, red);
  while ((await inspect(target)).turn < won.turn + 11) await end();
  const kept = await inspect(target);
  assert.equal(kept.civ, red);
  assert.notEqual((await inspect(army)).at.tile, home);
  record(`Clan ${target} still has civ ${kept.civ} at turn ${kept.turn}, at least ten turns after the warrior leaves.`);
  await standing();
  await stop();

  await open();
  assert.match(await call('lead', 'watch'), /^turn 281 /);
  const examples = new Map();
  for (let i = 0; i < 60; i++) {
    const turn = await end();
    const pattern = /Clan \d+ (?:joins (Red|Blue|Gold): won by \w+'s army standing on its home|is freed from \w+ by (Red|Blue|Gold)'s army[^|\n]*)/g;
    for (const match of lines(turn, /^feed /).join(' ').matchAll(pattern)) {
      const key = match[1] ? `join ${match[1]}` : `free ${match[2]}`;
      if (!examples.has(key)) examples.set(key, match[0].trim());
    }
  }
  evidence.push('', '## Watching all AI civs');
  for (const civ of ['Red', 'Blue', 'Gold']) assert.ok(examples.has(`join ${civ}`), civ);
  record(...examples.values());
  const why = await select(591);
  assert.match(why, /^turn 341 /);
  assert.match(why, /because .*frees and wins clan \d+/);
  record(...lines(why, /^panel:|because .*clan/));
  const freeing = [...examples.keys()].filter((k) => k.startsWith('free '));
  record(`By +60, the live feed shows freeing by ${freeing.map((k) => k.slice(5)).join(', ')}. See readings.md for the full event log counts and D6 verdict.`);
  console.log('Small 2 player march, claim, Standing and watched army joins pass.');
} catch (error) {
  evidence.push('', `Miss: ${error.message}`);
  throw error;
} finally {
  try { await stop?.(); } finally {
    writeFileSync(join(output, 'page.md'), evidence.join('\n') + '\n');
  }
}
