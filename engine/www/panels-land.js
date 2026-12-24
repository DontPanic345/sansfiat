// The land's panels: a festival's and a bare tile's shape (spec items 16, Festival and Tile). `panels.js`
// reads these through `describe`.

import { civName, civOrder, f1, f2, hex, raiseOption, reasonsOf, scoutOption, tileKind } from './panels.js';
import { feastRow, storeRows } from './panels-store.js';

/** A festival's panel (spec item 16, Festival): its age, traders and activity, its prices in the tooltip, the
 *  clans going, and its walkers drawn on the map (by the view's focus). */
export function festivalShape(ctx, m) {
  const { v, goods } = ctx;
  const going = m.clans.map((id) => ({ select: { kind: 'clan', id }, label: `Clan ${id}`, text: `${f2(v.clans[id]?.people ?? 0)} people` }));
  const prices = goods.map((g, f) => `${g} ${f2(m.prices[f])}`);
  const lo = Math.min(...m.prices), hi = Math.max(...m.prices);
  const centre = v.end && v.end.centres.includes(m.id);
  const town = v.towns?.find((t) => t.market === m.id);
  const doing = town
    ? `Town: ${town.clans.length} clans at the festival`
    : going.length ? `${going.length} clan${going.length === 1 ? '' : 's'} come` : 'No clan goes here';
  return {
    name: `Festival ${m.id}${centre ? ' (centre)' : ''}`,
    doing,
    numbers: [
      { label: 'Age', value: v.turn - m.founded, tip: 'Turns since it formed' },
      { label: 'Traders', value: m.traders, tip: 'Traders at the festival' },
      { label: 'Activity', value: f2(m.activity), tip: 'How busy the festival is' },
      ...festivalFeast(ctx, m),
      { label: 'Prices', value: `${f2(lo)}–${f2(hi)}`, tip: `Prices: ${prices.join(', ')}` },
    ],
    list: going.length ? [{ label: 'Clans going', rows: going }] : [],
    reasons: reasonsOf(ctx, m.id),
    buttons: [],
  };
}

/** A festival's Feast row, while its feast lasts or is missed: whose, the beer, how full the cups, and what it
 *  adds to the festival's worth or takes from it. */
function festivalFeast(ctx, m) {
  const days = m.feast_days;
  if (!(m.feast >= 0.005 || days <= -ctx.rules.beer.felt)) return [];
  const who = m.feast_by != null ? civName(ctx, m.feast_by) : 'No civ now';
  const beer = m.feast_given >= ctx.rules.beer.least ? `${f1(m.feast_given)} beer` : 'no beer last turn';
  return [{
    label: 'Feast',
    value: `${who} · ${beer} · cups ${Math.round(100 * m.feast)}% full · ${days < 0 ? `−${f1(-days)} days: less than its clans are used to` : `+${f1(days)} days`}`,
    tip: `How full the cups have been over the last turns, and the days that adds to what this festival is worth to a clan beside it. It adds less the longer the walk, and nothing at ${f1(ctx.rules.beer.far)} days there and back. Clans get used to a feast: one that runs short takes days off instead`,
  }];
}

/** Raise at a settlement: the people come from the clans that go to its market, the pack from its store. */
function raiseAt(ctx, s) {
  const order = (extra) => (n) => civOrder(s.civ, { type: 'raise', n, at: s.tile, ...extra });
  return {
    label: 'Raise…',
    stepper: {
      options: [
        ...['warriors', 'horsemen'].map((fighter) => raiseOption(ctx, fighter, order({ kind: 'camp', fighter }))),
        scoutOption(ctx, order({ kind: 'scout' })),
      ],
    },
  };
}

/** A bare tile's panel (spec item 16, Tile): the terrain, whose it is, and its foods. No buttons. */
export function tileShape(ctx, sel) {
  const { v, terrain, goods, rules, sim, model } = ctx;
  const i = sel.tile;
  const t = JSON.parse(sim.tile(i));
  const land = terrain[t.terrain].land;
  const civ = sim.tile_civ(i);
  const clan = model.clanAt(i);
  let doing;
  if (civ >= 0 && v.civs[civ]) doing = `${civName(ctx, civ)}'s ${v.civs[civ].capital === i ? 'capital' : 'land'}`;
  else if (clan) doing = `Clan ${clan}'s territory`;
  else doing = "Nobody's";
  const numbers = [];
  if (land) {
    numbers.push({ label: 'Fertility', value: f2(t.fertility), tip: 'How much food the land grows' });
    goods.forEach((g, f) => {
      if (t.cap[f] > 0) numbers.push({ label: g, value: `${f2(t.stock[f])} of ${f2(t.cap[f])}`, tip: `${g} in the tile's stock, of its cap` });
    });
    const source = ctx.layout.source?.[i];
    if (source) {
      numbers.push({ label: 'Source', value: source, tip: `A source of ${source}: the clan that holds this tile gives a share of its days to digging it` });
    }
    numbers.push({ label: 'Trail', value: t.trail ? 'yes' : 'no', tip: 'A trail, worn by the walks over the tile or built by a scout' });
    if (t.wild_grain > 0) {
      numbers.push({ label: 'Tame', value: `${Math.round((100 * t.tame) / rules.tame_turns)}%`, tip: 'Share of the way to a hearth: the wild grain tamed here' });
    }
  }
  for (const u of model.holders(i)) numbers.push({ label: 'Held by', value: `${civName(ctx, u.civ)}'s army`, tip: 'An army whose zone holds the tile' });
  const living = Object.values(v.clans).filter((k) => k.home === i).sort((a, b) => a.id - b.id);
  const list = living.length
    ? [{ label: 'Clans living here', rows: living.map((k) => ({ select: { kind: 'clan', id: k.id }, label: `Clan ${k.id}`, text: `${f2(k.people)} people` })) }]
    : [];
  const buttons = [];
  const post = (v.signposts ?? []).find((p) => p.tile === i);
  let reasons = [];
  if (post) {
    const ago = v.turn - post.turn;
    numbers.push({ label: 'Signpost', value: `${civName(ctx, post.civ)}'s, posted ${ago} turn${ago === 1 ? '' : 's'} ago`, tip: 'A place named for a clan to live' });
    numbers.push({
      label: 'Worth',
      value: `${Math.round(100 * Math.min(post.worth, 1))}%`,
      tip: "The share of a daughter's need the tile feeds: 100% feeds her in full",
    });
    if (post.idle) reasons = [{ turn: v.turn, text: `It draws nobody: ${post.idle}` }];
    if (post.civ === v.player) buttons.push({ label: 'Remove signpost', action: civOrder(post.civ, { type: 'unpost', tile: i }) });
  }
  return { name: tileKind(ctx, i), doing, numbers, list, reasons, buttons };
}

/** A settlement's panel: its store against the cap and this turn's levy, the clans living on it, the clans that
 *  come to its market, its land (drawn on the map while it is selected), and its reasons. */
export function settlementShape(ctx, s) {
  const { v } = ctx;
  const clanRows = (ids) => ids.map((id) => ({ select: { kind: 'clan', id }, label: `Clan ${id}`, text: `${f2(v.clans[id]?.people ?? 0)} people` }));
  const people = s.clans.reduce((a, id) => a + (v.clans[id]?.people ?? 0), 0);
  const name = civName(ctx, s.civ);
  return {
    name: `${name}'s settlement at (${hex(ctx, s.tile)})`,
    swatch: v.civs[s.civ]?.color,
    doing: `Founded turn ${s.founded}: ${s.clans.length} clan${s.clans.length === 1 ? '' : 's'}, ${f2(people)} people live here`,
    numbers: [
      ...storeRows(ctx, { store: s.store, cap: s.cap, ledger: s.ledger, tile: s.tile, always: false, tip: 'filled only by the levy at its market' }),
      ...(v.civs[s.civ]?.feasts ?? []).filter((p) => p.tile === s.tile).map((p) => feastRow(ctx, v.civs[s.civ], [p])),
      { label: 'Levy', value: `${f2(s.levied)} this turn`, tip: `Food the civ's clans paid into this store at its market this turn` },
      { label: 'Land', value: `${s.land.length} tiles`, tip: "The part of the civ's claim nearer this settlement than the capital or another settlement; lit on the map" },
      { label: 'Founded', value: s.founded, tip: 'The turn a clan came to live here' },
    ],
    list: [
      { label: 'Clans living here', rows: clanRows(s.clans), empty: 'No clan lives here.' },
      { label: 'Clans coming to its market', rows: clanRows(s.traders), empty: 'No clan comes to its market.' },
    ],
    reasons: reasonsOf(ctx, s.id),
    buttons: s.civ === v.player ? [raiseAt(ctx, s)] : [],
  };
}

