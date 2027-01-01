// A store's rows, for a civ's panel (its capital's store) and a settlement's: the store and its change, what
// came in and what was spent last turn (the view's ledger), its salt, obsidian and beer, and the civ's gift and feast.
import { f1, f2, foodOf, heldGoods, hex, plural, sum } from './panels.js';
import { wareRows } from './panels-goods.js';

/** The ledger's causes as the rows name them. */
const CAUSES = {
  levy: 'levy', market: 'market', gift: 'gift', feast: 'feast', armies: 'army', scouts: 'scout', pay: 'pay',
  raises: 'raise', animals: 'animals', spoiled: 'spoiled', over: 'over the cap',
};
/** What used a good, as a ware's tooltip says it. A store's spoiled salt is what kept its food. */
const USED = { ...CAUSES, pay: 'army pay', raises: 'blades for a raise' };
const usedWords = (cause, good) => (cause === 'spoiled' && good === 'salt' ? 'keeping food' : (USED[cause] ?? cause));

/** The food each cause moved last turn, amounts under 0.05 left out: `[label, amount]`, + in and − out. */
function foodMoves(ctx, ledger) {
  return Object.entries(ledger)
    .map(([cause, basket]) => [CAUSES[cause] ?? cause, foodOf(ctx, basket)])
    .filter(([, x]) => Math.abs(x) >= 0.05);
}

function movesRow(label, moves, tip) {
  const value = moves
    .sort((a, b) => Math.abs(b[1]) - Math.abs(a[1]))
    .map(([cause, x]) => `${cause} ${f1(Math.abs(x))}`)
    .join(' · ');
  return { label, value: value || 'nothing', tip };
}

/** What a store's ware `g`, named `good`, went to last turn. */
function usedTip(ledger, g, good) {
  const used = Object.entries(ledger)
    .filter(([, b]) => b[g] < -0.005)
    .map(([cause, b]) => `${usedWords(cause, good)} ${f2(-b[g])}`);
  return used.length ? `Used last turn: ${used.join(', ')}` : 'Nothing used it last turn';
}

/** The Store, Came in, Spent, Salt, Obsidian and Beer rows of a store on `tile`: `cap` its cap, `ledger` what each
 *  cause moved last turn, `lost` the food lost to spoiling and the cap, and `always` a ware row even at 0 (else
 *  one for each ware held, and for beer that moved). */
export function storeRows(ctx, { store, cap, ledger, tile, always, tip }) {
  const moves = foodMoves(ctx, ledger);
  const change = sum(Object.values(ledger).map((b) => foodOf(ctx, b)));
  const delta = Math.abs(change) >= 0.05 ? ` · ${change > 0 ? '+' : '−'}${f1(Math.abs(change))} last turn` : '';
  const held = heldGoods(ctx, store).join(', ') || 'Empty';
  const drunk = (f) => ctx.goods[f] === 'beer' && Object.values(ledger).some((b) => Math.abs(b[f]) > 0.005);
  const wares = wareRows(ctx, store, always || drunk, 'its store', tile).map((row) => ({
    ...row,
    tip: `${row.tip}. ${usedTip(ledger, ctx.goods.indexOf(row.pick.name), row.pick.name)}`,
  }));
  return [
    { label: 'Store', value: `${f2(foodOf(ctx, store))} of ${f2(cap)}${delta}`, tip: `${held}${tip ? `; ${tip}` : ''}` },
    movesRow('Came in', moves.filter(([, x]) => x > 0), 'Food that came into the store last turn'),
    movesRow('Spent', moves.filter(([, x]) => x < 0), 'Food that left the store last turn: its units eat before anything is given'),
    ...wares,
  ];
}

/** The Gift row: the gift, what last turn gave at each place, and what it reaches now; with nobody to reach,
 *  the nearest market where clans of others trade (the engine's words, for the led civ). */
export function giftRow(ctx, c) {
  const place = (p) => (p.tile === c.capital ? 'the capital' : `(${hex(ctx, p.tile)})`);
  const places = c.gift_places.filter((p) => p.given >= 0.05).map((p) => `${f1(p.given)} at ${place(p)}`);
  const last = `last turn gave ${f1(c.given)}${places.length ? `: ${places.join(', ')}` : ''}`;
  const n = c.gift_reach;
  const mine = c.id === ctx.v.player;
  // A gift with someone to reach and nothing to give: the capital's store holds no more than Keep.
  const held = foodOf(ctx, c.store);
  const short = mine && c.gift > 0 && c.gift_places.some((p) => p.tile === c.capital && p.clans > 0) && held <= c.keep;
  const why = !short ? '' : c.keep < 0.05 || held < 0.5 ? ', but the store is empty once its units have eaten' : `, but the store’s ${f1(held)} is under Keep’s ${f1(c.keep)}, so the capital gives nothing: lower Keep to give`;
  const reach = n > 0 ? `now reaches ${plural(n, 'clan')}${why}` : (mine && c.gift_words) || 'reaches no clan';
  return {
    label: 'Gift',
    value: `${f1(c.gift)} a turn, ${last} · ${reach}`,
    tip: 'Food a turn given to clans not its own at the markets of its capital and settlements, from the store there, which draws them to lean to the civ. A store feeds its units before it gives',
  };
}

/** The Feast row of civ `c` at `places` (its `feasts`, or a settlement's one): what each gave last turn and
 *  how many drank; with nothing given, why. */
export function feastRow(ctx, c, places = c.feasts) {
  const { v, rules } = ctx;
  const beer = ctx.goods.indexOf('beer');
  const where = (p) => (p.tile === c.capital ? 'the capital' : `(${hex(ctx, p.tile)})`);
  const poured = places.filter((p) => p.given >= rules.beer.least);
  const held = (p) => (p.tile === c.capital ? c.store : v.settlements.find((s) => s.tile === p.tile)?.store)?.[beer] ?? 0;
  let last;
  if (poured.length) {
    const n = poured.reduce((a, p) => a + p.clans, 0);
    last = `last turn gave ${poured.map((p) => `${f1(p.given)} at ${where(p)}`).join(', ')} · ${plural(n, 'clan')} drank`;
  } else if (c.beer <= 0) last = 'no feast, as the beer gift is 0';
  else if (!places.some((p) => p.clans > 0)) last = 'no feast: no clan goes to its market';
  else if (!places.some((p) => p.clans > 0 && held(p) >= rules.beer.least)) last = 'no feast: no beer in the store';
  else last = 'no feast last turn: the store gives its beer next turn';
  // Clans that miss the beer weigh its market under one that never had any.
  if (places.some((p) => p.clans > 0 && p.days <= -rules.beer.felt)) last += ' · its clans miss the beer and may leave';
  return {
    label: 'Feast',
    value: `${f1(c.beer)} beer a turn, ${last}`,
    tip: `Beer a turn each store gives at its own market. Everyone there drinks; clans not its own lean to the civ, a beer counting as ${rules.beer.worth} food; and a fuller feast draws more clans. They get used to it: give less, or run out, and some leave`,
  };
}
