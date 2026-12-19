// The clan panel, feed and inspect follow a warrior's march and the turn between freeing and winning.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { lead, open } from '../play.mjs';
import { stage, WON } from '../play-stage.mjs';

const fixture = (name) => JSON.parse(readFileSync(new URL(`../../core/stage/${name}.json`, import.meta.url)));
const page = await open('');
const view = () => page.eval('game.view()');
const tile = (q, r) => page.eval(`game.map.at(${q}, ${r})`);
const clansAt = async (q, r) => {
  const home = await tile(q, r);
  return Object.values((await view()).clans).filter((c) => c.home === home);
};
const inspect = async (clan) => (await page.eval(`game.inspect('#${clan.id}')`)).state;
const end = () => page.button('End turn');
const feed = () => page.eval("document.querySelector('#feed').textContent");

async function select(key, home) {
  for (let n = 0; n < 8; n++) {
    if ((await page.data()).selected === key) return;
    await page.click(home);
  }
  assert.fail(`could not select ${key} at tile ${home}`);
}

async function alignment(clan) {
  await select(`clan:${clan.id}`, clan.home);
  return (await page.panel()).numbers.find((row) => row.label === 'Civ').value;
}

async function move(army, clan) {
  await select(`unit:${army.id}`, (await view()).units[army.id].tile);
  await page.button('Move to…');
  await page.click(clan.home);
  assert.equal((await view()).units[army.id].dest, clan.home);
}

try {
  await stage(page, WON(fixture('army-wins-a-clan')));
  const start = await view();
  const red = start.player;
  const army = Object.values(start.units).find((u) => u.civ === red && u.kind === 'camp');
  const [loose] = await clansAt(1, 0);
  const [blue, shared] = await clansAt(2, 0);
  assert.equal(await alignment(loose), 'Unaligned');
  assert.equal(await alignment(blue), "Blue's since founding");
  await move(army, loose);
  for (let n = 0; n < 4; n++) {
    await end();
    if ((await inspect(loose)).civ === red) break;
  }
  assert.equal((await inspect(loose)).civ, red);
  assert.match(await alignment(loose), /^Yours: won by your army on turn \d+$/);
  assert.ok((await feed()).includes(`Clan ${loose.id} joins Red: won by Red's army standing on its home`));

  await move(army, blue);
  await end();
  const freed = await inspect(blue);
  assert.equal(freed.civ, null);
  assert.equal(freed.freed, red);
  assert.equal((await inspect(shared)).civ, red);
  assert.equal(await alignment(blue), 'Freed by you: one more turn with an army on its home makes it yours');
  assert.ok((await feed()).includes(`Clan ${blue.id} is freed from Blue by Red's army: one more turn makes it Red's`));
  const pale = await page.eval(`(() => {
    const m = game.map, t = ${blue.home};
    m.cx = m.px[t]; m.cy = m.py[t]; m.k = 32; m.viewChanged(); m.drawNow();
    return m.clanProbe().find((p) => p.clan === ${blue.id})?.nearest;
  })()`);
  assert.equal(pale, 'none', 'the freed clan draws pale cloth');
  const [zone] = await clansAt(3, -1);
  await select(`unit:${army.id}`, blue.home);
  await page.button('Paint (P)');
  await page.click(zone.home);
  await page.key('Escape');
  assert.ok((await view()).units[army.id].territory.includes(zone.home));
  await end();
  assert.equal((await inspect(zone)).civ, null);
  assert.equal((await inspect(blue)).civ, red);
  assert.equal((await inspect(blue)).freed, null);
  assert.match(await alignment(blue), /^Yours: won by your army on turn \d+$/);
  console.log('The march wins an unaligned clan and frees, then wins, a Blue clan. The panel, feed, inspect and cloth agree.');

  await stage(page, { ...fixture('nobody-wins-a-shared-home'), ai: false });
  const [contested] = await clansAt(1, 0);
  const [scouted] = await clansAt(0, 0);
  await end();
  for (const clan of [contested, scouted]) assert.equal((await inspect(clan)).civ, null);
  assert.equal(Object.values((await view()).units).filter((u) => u.tile === contested.home && u.kind === 'camp').length, 2);
  console.log('A scout and a pair of rival armies leave their clans unaligned.');

  const loss = WON(fixture('army-wins-a-clan'));
  loss.armies = [{ civ: 1, at: { mark: '2' }, people: 4 }];
  loss.people = 5;
  loss.food = loss.food.filter((food) => food.at.mark !== '2');
  loss.stores[0].food = 160;
  loss.clans = [{ ...loss.clans[1], civ: 0, market: 0, people: 2.4 }];
  await stage(page, loss);
  const [lost] = await clansAt(2, 0);
  await end();
  assert.ok((await page.eval("document.querySelector('#alerts').textContent")).includes(`Clan ${lost.id} is freed from Red by Blue's army`));
  assert.equal(await alignment(lost), "Freed by Blue: one more turn with an army on its home makes it Blue's");
  console.log('Losing a Red clan to Blue raises an alert and shows Blue’s freed line.');

  const led = (await view()).player;
  await page.press(`button.chip[data-civ="${led}"]`);
  await page.eval(`(() => {
    for (let n = 0; n < 58; n++) {
      [...document.querySelectorAll('button')].find((button) => button.textContent.trim() === 'Gift +1').click();
    }
  })()`);
  await end();
  assert.ok((await feed()).includes(`Clan ${lost.id} joins Red: won by Red's gifts`));
  assert.equal((await inspect(lost)).civ, null, 'the Blue army can free the clan again after it joins by gift');
  console.log('Red’s gift wins the freed clan before the Blue army frees it again.');

  await lead(page, { civ: 'Red' });
  const pick = await view();
  const civ = pick.civs[pick.player];
  const nearest = await page.eval(`(() => {
    const v = game.view(), map = game.map.l, cap = v.civs[v.player].capital;
    const key = (clan) => {
      const q = map.q[clan.home] - map.q[cap], r = map.r[clan.home] - map.r[cap];
      return Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) + Number(clan.civ != null);
    };
    return Object.values(v.clans).filter((k) => k.civ !== v.player)
      .sort((a, b) => key(a) - key(b) || a.home - b.home || a.id - b.id)[0].id;
  })()`);
  assert.ok(civ.reach_line.includes(`raise a warrior to win clan ${nearest} at`));
  const claimed = pick.clans[429];
  await page.press(`button.chip[data-civ="${civ.id}"]`);
  await page.button('Claim (P)');
  await page.click(claimed.home);
  await page.key('Escape');
  assert.ok((await view()).civs[civ.id].claim.includes(claimed.home));
  await end();
  assert.equal((await inspect(claimed)).civ, null);
  assert.ok(!(await feed()).includes('Clan 429 joins Red'));
  console.log(`Small 2 points to a raise for clan ${nearest}. Painting clan 429’s home leaves it unaligned.`);
} finally {
  await page.close();
}
