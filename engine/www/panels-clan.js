import { civName, f2, foodOf, heldGoods, hex, reasonsOf, shareWords } from './panels.js';
import { wareRows } from './panels-goods.js';

const f1 = (x) => x.toFixed(1);
const sum = (xs) => xs.reduce((a, b) => a + b, 0);
const plural = (n, word) => `${n} ${word}${n === 1 ? '' : 's'}`;

/** A clan's panel (spec item 16, Clan): nothing to order, so no buttons. */
export function clanShape(ctx, k) {
  const { v, rules } = ctx;
  const civ = k.civ != null ? v.civs[k.civ] : null;
  const cost = k.routes.reduce((a, r) => a + r.cost, 0);
  const now = k.starving
    ? 'Starving'
    : k.market != null
      ? `Walks to festival ${k.market}`
      : 'No festival in reach';
  const farmer = k.fields >= rules.field.farmer - 1e-9;
  const doing = farmer ? `Farms ${shareWords(k.fields)} of its days; ${now.charAt(0).toLowerCase()}${now.slice(1)}` : now;
  const leans = Object.entries(k.leaning)
    .sort(([, a], [, b]) => b - a)
    .map(([civ, x]) => `${civName(ctx, +civ)} ${Math.round((100 * x) / rules.join)}%`);
  const freed = k.freedBy;
  const release = freed == null ? null : `Freed by ${civName(ctx, freed)}’s army. If that civ’s army stays alone on its home another turn, the clan becomes ${freed === v.player ? "yours" : civName(ctx, freed) + "’s"}.`;
  const numbers = [
    { label: 'Civ', value: civ ? civ.name : 'Unaligned', tip: civ ? 'Its allegiance follows the clan wherever it lives' : 'An unaligned clan can join through market leaning or an army alone on its home' },
    { label: 'People', value: f2(k.people), tip: 'The people in the clan' },
    { label: 'Fed', value: `${Math.round(100 * k.fed_ratio)}%`, tip: 'The share of its food need the clan met last turn' },
    { label: 'Territory', value: `${k.territory.length} tiles`, tip: 'Tiles of the clan’s territory' },
    {
      label: 'Lives by',
      value: k.settled ? 'farming: settled' : 'gathering',
      tip: k.settled
        ? `Settled: it goes back to gathering once under ${Math.round(100 * rules.settling.gathers)}% of its days go to fields for a while`
        : `Gathering: it settles once ${Math.round(100 * rules.settling.farms)}% or more of its days go to fields for a while`,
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
  const held = heldGoods(ctx, k.store ?? []);
  if (held.length) numbers.push({ label: 'Store', value: `${f2(foodOf(ctx, k.store))} food`, tip: `What the clan holds: ${held.join(', ')}` });
  numbers.push(...wareRows(ctx, k.store ?? [], false, 'its store'));
  if (k.market != null) numbers.push({ label: 'Route', value: `${f2(cost)} days a turn`, tip: `Days a turn to walk to festival ${k.market}` });
  numbers.push({ label: 'Leanings', value: leans.length ? leans.join(', ') : 'none', tip: `Shares of the joining line (${rules.join}) for each civ` });
  return {
    name: `Clan ${k.id}`,
    swatch: civ?.color,
    doing: release ? `${doing} · ${release}` : doing,
    numbers,
    reasons: reasonsOf(ctx, k.id),
    buttons: [],
  };
}

