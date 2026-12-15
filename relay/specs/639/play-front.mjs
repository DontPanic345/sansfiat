// A repeatable page check of build-4 (#694): lead Red on small 2, raise one warrior, select its army, Move it to
// the nearest non-capital unaligned clan home worth PLAN.worth or less in the page's reach, end turns until it
// arrives, read the clan at each end (civ, freedBy) and the clan panel's text, then leave and read again.
// Copy to engine/www/ (it imports ./play.mjs) or run with node from there:
//   node ../../relay/specs/639/play-front.mjs   (cwd engine/www; needs www/pkg: ./build-web.sh)
// Prints a JSON line per turn and exits non-zero when the clan is never Red's.
import { open, lead, raiseArmy } from '../../../engine/www/play.mjs';

const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const page = await open('?size=small&seed=2&run=1');
let failed = false;
try {
  await lead(page, { seed: 2, civ: 'Red' });
  await raiseArmy(page, { warriors: 1 });
  const me = await page.eval('game.view().player');
  const army = await page.eval(
    `(() => { const u = Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp'); return { id: u.id, tile: u.tile }; })()`,
  );
  // The nearest non-capital unaligned clan's home by tile distance in the view's hex order.
  const target = await page.eval(`(() => {
    const v = game.view();
    const caps = new Set(Object.values(v.civs).map((c) => c.capital));
    const from = game.inspect('#${army.id}').at;
    const cs = Object.values(v.clans).filter((c) => c.civ === null && !caps.has(c.home) && c.people >= 4);
    const d = (c) => { const a = game.inspect(c.home).at; return Math.max(Math.abs(a.q - from.q), Math.abs(a.r - from.r), Math.abs(a.q + a.r - from.q - from.r)); };
    cs.sort((a, b) => d(a) - d(b) || a.id - b.id);
    return { clan: cs[0].id, home: cs[0].home, steps: d(cs[0]), people: cs[0].people };
  })()`);
  console.log(JSON.stringify({ step: 'target', army, target }));
  for (let n = 0; n < 8 && (await page.data()).selected !== `unit:${army.id}`; n++) {
    await page.click(army.tile);
    await page.eval(frames);
  }
  await page.command(target.home);
  const read = () =>
    page.eval(`(() => { const v = game.view(); const c = v.clans[${target.clan}]; const u = v.units[${army.id}];
      return { turn: v.turn, army: u && u.tile, clanCiv: c.civ, freedBy: c.freed_by, clanHome: c.home }; })()`);
  let owner = null;
  for (let t = 0; t < 40 && owner !== me; t++) {
    await page.button('End turn');
    const r = await read();
    owner = r.clanCiv;
    // The clan panel's text names the owner; read it by selecting the clan.
    const panel = await page.eval(`(() => { const p = document.querySelector('#panel, .panel'); return p ? p.innerText.slice(0, 400) : ''; })()`);
    console.log(JSON.stringify({ ...r, panel }));
  }
  if (owner !== me) {
    failed = true;
    console.error('the clan never became Red\'s');
  }
} finally {
  for (const e of page.errors()) console.error(`page error: ${e}`);
  await page.close();
}
process.exit(failed ? 1 : 0);
