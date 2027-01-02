// Run after engine/build-web.sh. Optionally pass a second engine checkout as the argument.
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const driver = process.argv[2]
  ? pathToFileURL(resolve(process.argv[2], 'www/play.mjs'))
  : new URL('../../../engine/www/play.mjs', import.meta.url);
const { open } = await import(driver);

async function play(seed, choice, read) {
  const page = await open(`?size=medium&seed=${seed}&run=1`);
  try {
    await page.until("document.body.dataset.phase === 'choose'");
    await page.button(choice);
    await page.until("document.body.dataset.phase === 'main'");
    await read(page);
    if (page.errors().length) throw new Error(page.errors().join('\n'));
  } finally {
    await page.close();
  }
}

await play(8, 'Lead Red', async (page) => {
  await page.select(1184, 'civ');
  console.log('Gift', (await page.panel()).numbers.find((r) => r.label === 'Gift')?.value);
  await page.select(1184, 'unit');
  await page.button('Route to…');
  await page.click(212);
  for (const row of (await page.panel()).numbers.filter((r) => /route/i.test(r.label))) {
    console.log(row.label, row.value);
  }
});

await play(9, 'Watch', async (page) => {
  for (;;) {
    const turn = await page.eval('game.view().turn');
    if (turn >= 295 && turn <= 298) {
      const reading = await page.eval(`(() => {
        const m = game.inspect('#350');
        const c = game.inspect('#557');
        const t = c.state.trading;
        return {
          salt: m.state.prices[6], obsidian: m.state.prices[7],
          visitors: m.cleared.flatMap(x => x.rows).filter(x => x.from != null)
            .map(x => ({ owner: x.owner, broughtObsidian: x.brought[7], netObsidian: x.net[7] })),
          pair: t ? [t.home, t.market] : null, days: c.worked.trade, offer: t?.offer,
        };
      })()`);
      console.log(turn, JSON.stringify(reading));
    }
    if (turn === 311 || turn === 312) {
      console.log(turn, 'clan 75', await page.eval(`(() => {
        const c = game.inspect('#75');
        return { herdDays: c.worked.herd, animals: c.state.store[5] };
      })()`));
    }
    if (turn >= 312) break;
    await page.key('Space');
    await page.until(`game.view().turn > ${turn}`);
  }
});
