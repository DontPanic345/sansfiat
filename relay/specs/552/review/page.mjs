// Regression on QA's real save. Read the Gift row, then send the scout from the
// capital to that market with a right click. All orders go through the page.
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { open } from '../../../../engine/www/play.mjs';

const local = (name) => fileURLToPath(new URL(name, import.meta.url));
const page = await open('');
try {
  await page.file('#start-load', local('../qa/medium8-t321.json'));
  await page.until("document.body.dataset.screen === 'play' && !game.map.anim", 120000);
  const chip = (await page.eval('game.ui()')).find((b) => b.civ === '744');
  await page.press(chip.selector);
  const gift = (await page.panel()).numbers.find((row) => row.label === 'Gift').value;
  console.log(gift);
  assert.match(gift, /\(-8, 20\), 22 steps from your capital: 1 clan/);
  await page.eval(`document.querySelector('[data-role="number"][data-label="Gift"]').scrollIntoView({ block: 'center' })`);
  await page.shot(local('medium8-gift.png'), 1);
  const scout = (await page.eval('game.ui()')).find((b) => /scout/i.test(b.name) && b.role === 'list-row');
  await page.press(scout.selector);
  const tile = await page.eval('game.map.at(-8, 20)');
  await page.command(tile);
  const panel = await page.panel();
  console.log(panel.name, panel.doing, panel.reasons.slice(0, 2));
  assert.match([panel.doing, ...panel.reasons].join(' '), /\(-8, 20\)/);
  assert.deepEqual(page.errors(), []);
} finally {
  await page.close();
}
