// A store's rows, for a civ's panel (its capital's store) and a settlement's: the store and its change, what
// came in and what was spent last turn (the view's ledger), its salt and obsidian, and the civ's gift.
import { f1, f2, foodOf, heldGoods, hex, plural, sum } from './panels.js';
import { wareRows } from './panels-goods.js';

/** The ledger's causes as the rows name them. */
const CAUSES = {
  levy: 'levy', market: 'market', gift: 'gift', armies: 'army', scouts: 'scout', pay: 'pay',
  raises: 'raise', animals: 'animals', spoiled: 'spoiled', over: 'over the cap',
};
/** What used a good, as a ware's tooltip says it. */
const USED = { ...CAUSES, spoiled: 'keeping food', pay: 'army pay', raises: 'blades for a raise' };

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

/** What a store's salt or obsidian `g` went to last turn. */
function usedTip(ledger, g) {
  const used = Object.entries(ledger)
    .filter(([, b]) => b[g] < -0.005)
    .map(([cause, b]) => `${USED[cause] ?? cause} ${f2(-b[g])}`);
  return used.length ? `Used last turn: ${used.join(', ')}` : 'Nothing used it last turn';
}

/** The Store, Came in, Spent, Salt and Obsidian rows of a store on `tile`: `cap` its cap, `ledger` what each
 *  cause moved last turn, `lost` the food lost to spoiling and the cap, and `always` a ware row even at 0. */
export function storeRows(ctx, { store, cap, ledger, tile, always, tip }) {
  const moves = foodMoves(ctx, ledger);
  const change = sum(Object.values(ledger).map((b) => foodOf(ctx, b)));
  const delta = Math.abs(change) >= 0.05 ? ` · ${change > 0 ? '+' : '−'}${f1(Math.abs(change))} last turn` : '';
  const held = heldGoods(ctx, store).join(', ') || 'Empty';
  const wares = wareRows(ctx, store, always, 'its store', tile).map((row) => ({
    ...row,
    tip: `${row.tip}. ${usedTip(ledger, ctx.goods.indexOf(row.pick.name))}`,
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
