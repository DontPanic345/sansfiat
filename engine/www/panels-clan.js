// A clan's panel: its shape for panel.js, and whose it is. `panels.js` reads it through `describe`.

import { civName, f1, f2, foodOf, heldGoods, hex, plural, reasonsOf, shareWords, sum } from './panels.js';
import { wareRows } from './panels-goods.js';
import { clanTrade } from './panels-trade.js';

/** Why clan `k` is `civ`'s, or of no civ, from its own record: its founding, its freed provenance, or
 *  nothing known. Allegiance is never read off the tile: the tile only says where the clan's home is. */
function whose(ctx, k, civ) {
  const { turn, player } = ctx.v;
  const f = k.freed;
  const name = (id) => civName(ctx, id);
  if (f && f.turn + 1 === turn) {
    if (f.by === player) return `Freed by ${name(f.by)}’s army from ${name(f.from)} this turn: one more turn here makes it yours`;
    if (f.from === player) return `Freed from you by ${name(f.by)}’s army this turn: it is unaligned now`;
    return `Freed by ${name(f.by)}’s army from ${name(f.from)} this turn; it is unaligned now`;
  }
  if (!civ) return 'Unaligned: no army of a civ has won it on its home, and no market has joined it';
  if (civ.clan === k.id) return `${civ.name}’s own clan, founded with it`;
  if (f) return `Won by ${name(f.by)}’s army from ${name(f.from)} on turn ${f.turn}`;
  return `${civ.name}’s: it joined the civ by an army or at its market`;
}

/** A clan's panel (spec item 16, Clan): nothing to order, so no buttons. */
export function clanShape(ctx, k) {
  const { v, rules } = ctx;
  const civ = k.civ != null ? v.civs[k.civ] : null;
  const cost = k.routes.reduce((a, r) => a + r.cost, 0);
  const feast = k.market != null && v.markets[k.market]?.feast_days >= rules.beer.felt;
  const now = k.starving
    ? 'Starving'
    : k.market != null
      ? `Walks to ${feast ? 'the feast at ' : ''}festival ${k.market}`
      : 'No festival in reach';
  const farmer = k.fields >= rules.field.farmer - 1e-9;
  const herder = !!k.herd && k.herds >= rules.herd.herder - 1e-9;
  const then = `${now.charAt(0).toLowerCase()}${now.slice(1)}`;
  const doing = farmer ? `Farms ${shareWords(k.fields)} of its days; ${then}` : herder ? `Keeps a herd; ${then}` : now;
  const leans = Object.entries(k.leaning)
    .sort(([, a], [, b]) => b - a)
    .map(([civ, x]) => `${civName(ctx, +civ)} ${Math.round((100 * x) / rules.join)}%`);
  const numbers = [
    { label: 'Civ', value: civ ? civ.name : 'None (unaligned)', tip: whose(ctx, k, civ) },
    { label: 'People', value: f2(k.people), tip: 'The people in the clan' },
    { label: 'Fed', value: `${Math.round(100 * k.fed_ratio)}%`, tip: 'The share of its food need the clan met last turn' },
    { label: 'Territory', value: `${k.territory.length} tiles`, tip: 'Tiles of the clan’s territory' },
    {
      label: 'Lives by',
      value: k.settled ? 'farming: settled' : herder ? 'herding' : 'gathering',
      tip: k.settled
        ? `Settled: it goes back to gathering once under ${Math.round(100 * rules.settling.gathers)}% of its days go to fields for a while`
        : `${herder ? 'Herding' : 'Gathering'}: it settles once ${Math.round(100 * rules.settling.farms)}% or more of its days go to fields for a while`,
    },
  ];
  if (k.fields > 0) {
    const days = sum(k.plots.map((p) => p[1]));
    const grain = sum(k.plots.map((p) => p[2]));
    const each = k.plots.map(([t, d, g]) => `(${hex(ctx, t).replace('-', '−')}): ${f1(d)} days, ${f1(g)} grain`);
    numbers.push({
      label: 'Fields',
      value: `${plural(k.plots.length, 'tile')} · ${f1(days)} days · ${f1(grain)} grain`,
      tip: `Days a turn on fields, and the grain they yielded${each.length ? `: ${each.join('; ')}` : ''}`,
    });
  }
  if (k.brew) {
    const { beer, grain, days } = k.brew;
    numbers.push({ label: 'Brews', value: `${f1(beer)} beer from ${f1(grain)} grain · ${f1(days)} days`, tip: 'Beer it brewed last turn, from grain past what it eats in full, and the days that took from its other work' });
  }
  if (k.herd) {
    const { animals, carries, took, festival } = k.herd;
    const borne = festival ? ` · its animals carry ${f1(festival[0])} of the ${f1(festival[1])} food it takes to its festival` : '';
    numbers.push({
      label: 'Herd',
      value: `${f1(animals)} animals · land carries ${f1(carries)}${borne}`,
      tip: `${f1(took)} animals taken into the harvest last turn. A herd breeds toward what its days and grass carry; the clan keeps half of that and eats what grows past it`,
    });
  }
  if (civ) {
    const share = `${Math.round(100 * rules.levy)}%`;
    const atCapital = k.market != null && k.market === civ.market;
    numbers.push({
      label: 'Levy',
      value: k.levied != null ? `${f2(k.levied)} food a turn` : 'none',
      tip: atCapital
        ? `It pays ${civ.name} ${share} of what it brings to the capital’s festival, less when ${civ.name}’s store is full`
        : `It pays ${civ.name} no levy: it doesn’t walk to the capital’s festival`,
    });
  }
  // Its larder: the store without its breeding stock, which the Herd row counts.
  const larder = (k.store ?? []).map((x, g) => (k.herd && ctx.goods[g] === 'animals' ? 0 : x));
  const held = heldGoods(ctx, larder);
  if (held.length) {
    const beer = ctx.goods.indexOf('beer');
    const food = heldGoods(ctx, larder.map((x, g) => (g === beer ? 0 : x)));
    const apart = larder[beer] > 0.005 ? `; and beer ${f2(larder[beer])}, which isn’t food` : '';
    numbers.push({ label: 'Store', value: `${f2(foodOf(ctx, larder))} food`, tip: `What the clan holds: ${food.join(', ') || 'no food'}${apart}` });
  }
  numbers.push(...wareRows(ctx, larder, false, 'its store'));
  if (k.market != null) numbers.push({ label: 'Route', value: `${f2(cost)} days a turn`, tip: `Days a turn to walk to festival ${k.market}` });
  numbers.push({ label: 'Leanings', value: leans.length ? leans.join(', ') : 'none', tip: `Shares of the joining line (${rules.join}) for each civ` });
  const trade = clanTrade(ctx, k);
  numbers.push(...trade.numbers);
  if (trade.trader) numbers.find((n) => n.label === 'Lives by').value = 'trading';
  return {
    list: trade.list,
    name: `Clan ${k.id}`,
    swatch: civ?.color,
    doing: trade.trader ? `${trade.doing}; ${then}` : trade.doing ? `${doing}; ${trade.doing}` : doing,
    numbers,
    reasons: reasonsOf(ctx, k.id),
    buttons: [],
  };
}
