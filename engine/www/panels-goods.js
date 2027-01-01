// The goods on the page (#356): a store's wares as rows that pick a good (the picked one marked), and the chains
// a picked good makes on the map, which the flow layer draws
// (map/layers/flow.js). Imported by panels.js and panels-land.js.
import { f2 } from './panels.js';

const cap = (g) => `${g[0].toUpperCase()}${g.slice(1)}`;

/** What each ware is for, as its row's tooltip says it. */
const WORDS = {
  salt: (what) => `Salt in ${what}: it keeps the food there from spoiling, and is used up doing it`,
  obsidian: (what, rules) => `Obsidian in ${what}: a warrior raised from the store takes ${rules.arms.each} of it for a blade`,
  beer: (what, rules) => `Beer in ${what}: a civ gives it at its market for a feast, which draws clans there. It isn’t food for hunger and spoils fast, ${Math.round(100 * rules.beer.spoil)}% a turn where grain spoils ${Math.round(100 * rules.beer.food_spoil)}%`,
};

/** A number row for each ware (salt, obsidian, beer) in a store: with `always` true, a row for each even at 0;
 *  else when held, or when `always(f)` says so. With `at` (the store's tile) each row picks its good: a click shows its chains on the map, and a
 *  second click clears them (`ctx.good`, marked). */
export function wareRows(ctx, store, always, what, at = null) {
  return ctx.goods
    .map((g, f) => ({ g, f }))
    .filter(({ f }) => f >= ctx.rules.foods && (always === true || store[f] > 0.005 || (!!always && always(f))))
    .map(({ g, f }) => {
      const tip = WORDS[g](what, ctx.rules);
      const row = { label: cap(g), value: f2(store[f]), tip };
      if (at == null) return row;
      const picked = ctx.good?.store === at && ctx.good.name === g;
      return {
        ...row,
        tip: `${tip}. ${picked ? 'Click to stop showing where it came from' : 'Click to show where it came from, on the map'}`,
        pick: { store: at, name: g },
        picked,
      };
    });
}

/** The chains the picked good makes on the map: `{good, store, chains}`, each chain a lot of it in the store
 *  with its share and the tiles it went through, from its source to the store (`model.chainsOf`). Null with no
 *  good picked. */
export function flowOf(ctx) {
  if (!ctx.good) return null;
  const { store, name } = ctx.good;
  return { good: name, store, chains: ctx.model.chainsOf(store, ctx.goods.indexOf(name)) };
}
