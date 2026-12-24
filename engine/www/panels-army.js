// An army's panel: its shape for panel.js. `panels.js` reads it through `describe`.

import {
  civName, civOrder, disband, f1, f2, hex, pack, plural, raiseOption, reasonsOf, routeWords, switchButtons, unitName, unitOrder, unitsHere,
} from './panels.js';

const pct = (x) => `${(Math.round(x * 1000) / 10).toFixed(1)}%`;
const COUNTS = { 2: 'two', 3: 'three' };

/** The camp's panel: the army's fighters, strength, entrenchment, pack animals and Raise…. */
export function campShape(ctx, u) {
  const { v, sim, rules, routing, painting } = ctx;
  const mine = u.civ === v.player;
  const unitRows = unitsHere(u, ctx);
  const owner = civName(ctx, u.civ);
  const deployed = u.kind === 'camp' && u.territory.length > 1;
  const capital = v.civs[u.civ]?.capital === u.tile;
  const marching = u.dest != null && u.dest !== u.tile;
  const r = marching ? JSON.parse(sim.route(u.id)) : null;
  const marchWords = marching ? `Marching to ${hex(ctx, u.dest)}${r ? `: ${routeWords(r)}` : ': no route'}` : '';
  let base;
  // A camp cut off by a rival's land, hungry `fight.surrender` turns and not marching, surrenders whole.
  const yields = u.cut_by != null && (u.dest == null || u.dest === u.tile) && rules.fight.surrender <= rules.hungry_turns;
  if (u.hungry > 0 && yields) base = `Hungry ${plural(u.hungry, 'turn')}, cut off by ${civName(ctx, u.cut_by)}’s land: surrenders to ${civName(ctx, u.cut_by)} at ${rules.fight.surrender}`;
  else if (u.hungry > 0) base = `Hungry ${plural(u.hungry, 'turn')}: loses a warrior at ${rules.hungry_turns}${marching && u.hungry >= rules.fight.surrender - 1 ? '; stopped where a rival’s land cuts its line, it surrenders' : ''}`;
  else if (yields) base = `Cut off by ${civName(ctx, u.cut_by)}’s land: hungry ${rules.fight.surrender} turns standing here, it surrenders`;
  else if (u.cut_at) base = `Cut off: ${civName(ctx, u.cut_at.by)}'s army holds its line at ${hex(ctx, u.cut_at.at)}: ${supplyWords(u)}`;
  else if (u.cut_off) base = `Cut off: ${supplyWords(u)}`;
  else if (marching) base = marchWords;
  else if (deployed) base = `Holding ${u.territory.length} tiles round ${hex(ctx, u.tile)}`;
  else if (capital) base = 'At the capital';
  else base = `At ${hex(ctx, u.tile)}`;
  const extra = [];
  if (v.contested?.includes(u.tile)) extra.push(`Fighting at (${hex(ctx, u.tile)})`);
  if (u.bows) extra.push('Making bows');
  if (marching && base !== marchWords) extra.push(marchWords);
  if (u.cut_off && !base.startsWith('Cut off')) extra.push(`Cut off: ${supplyWords(u)}`);
  const doing = [...extra, base].join(' · ');

  const line = u.cut_at
    ? 'cut'
    : u.line && u.line.path.length
      ? `${plural(u.line.path.length, 'step')}, line ${f2(u.line.cost)} days, carries ${u.line.carry == null ? 'without limit' : `${f2(u.line.carry)} food a turn`}`
      : u.line
        ? 'at the capital'
        : 'none';
  const hungry = u.hungry > 0 ? `, ×${rules.fight.hungry} while hungry` : '';
  const bonus = Math.min(u.still * rules.fight.entrench, rules.fight.entrench_cap);
  const numbers = [
    { label: 'Warriors', value: f2(u.stack?.[0] ?? u.people), tip: 'The warriors in this army' },
    { label: 'Archers', value: f2(u.stack?.[1] ?? 0), tip: 'The archers in this army: weaker taking a tile, stronger holding one' },
    { label: 'Horsemen', value: f2(u.stack?.[2] ?? 0), tip: 'The horsemen in this army: they eat more and ride a clan’s animals, stronger taking a tile, weaker holding one' },
    { label: 'Attack', value: f2(u.attack), tip: `Strength taking a tile it doesn't hold: each fighter's people times its attack, obsidian blades in${hungry}` },
    { label: 'Defence', value: f2(u.defence), tip: `Strength holding a tile: each fighter's people times its defence, obsidian blades in${hungry}; entrenchment apart` },
    {
      label: 'Entrenched',
      value: u.still > 0 ? `${plural(u.still, 'turn')}, +${Math.round(100 * bonus)}%` : 'no',
      tip: `Turns it has stood still; each turn adds ${Math.round(100 * rules.fight.entrench)}% to its defence, to ${Math.round(100 * rules.fight.entrench_cap)}%`,
    },
    ...(u.kind === 'camp'
      ? [{ label: 'Armed', value: pct(u.armed ?? 0), tip: `The share of its people with an obsidian blade, which fights ×${rules.arms.edge} (taken at the store when raised; none for archers)` }]
      : []),
    ...(u.kind === 'camp' ? [beastRow(u, rules), ...marchRow(u), payRow(ctx, u), ...cameRow(u)] : []),
    { label: 'Pack', value: `${f2(pack(u))} of ${f2(u.pack_cap)}, ${plural(Math.round(u.food_turns), 'turn')} of food`, tip: 'Food it carries, and the turns that lasts' },
    { label: 'Line', value: line, tip: 'Its line home: steps, the days it costs, and the food a turn it carries with all its labour' },
    { label: 'Draws on', value: u.draws_on ? (u.draws_on.label === 'capital' ? 'its capital' : `its settlement at (${hex(ctx, u.draws_on.tile)})`) : 'none', tip: 'The store its line home ends at: its pay comes from here, and its food when no market feeds it cheaper' },
    ...(u.buys_at ? [{ label: 'Buys at', value: `the festival at (${hex(ctx, u.buys_at.tile)}), ${f2(u.buys_at.food)} food waiting`, tip: 'Its line ends at this market: it buys food there with the wares its civ sends it' }] : []),
  ];
  if (u.kind === 'camp') {
    const guard = u.guard.length ? u.guard.reduce((a, b) => a + b, 0) / u.guard.length : 0;
    numbers.push({
      label: 'Zone',
      value: deployed ? `${u.territory.length} of ${u.zone_cap} tiles, holds ${u.held.length}, guard ${f2(guard)} a tile` : `not deployed (up to ${plural(u.zone_cap, 'tile')})`,
      tip: `Tiles of its zone, the most it may take, the tiles its warriors hold, and the guard on the least of them (${u.guard.length ? f2(Math.min(...u.guard)) : '0'})`,
    });
  }
  const buttons = [];
  if (mine) {
    buttons.push({ label: 'Move to…', arm: 'move' });
    if (marching) buttons.push({ label: 'Stop', action: unitOrder(u, { type: 'move', to: u.tile }) });
    if (u.kind === 'camp') {
      const full = u.territory.length >= u.zone_cap && painting !== 'paint'
        ? `${plural(u.zone_cap, 'warrior')} ${u.zone_cap === 1 ? 'holds' : 'hold'} at most ${plural(u.zone_cap, 'tile')}: raise more to hold more`
        : '';
      buttons.push({ label: 'Paint (P)', paint: 'paint', why: full }, { label: 'Unpaint (U)', paint: 'unpaint' });
    }
    const idle = marching ? '' : restWords(u);
    buttons.push({ label: 'Forage', action: unitOrder(u, { type: 'forage' }), idle });
    buttons.push({ label: 'Pillage', action: unitOrder(u, { type: 'pillage' }), idle });
    buttons.push({ label: 'Resupply', action: unitOrder(u, { type: 'resupply' }) });
    buttons.push(...switchButtons(u));
    if (u.kind === 'camp') buttons.push({ label: `Pack animals: ${u.packs ? 'on' : 'off'}`, action: unitOrder(u, { type: 'pack', on: !u.packs }) });
    if (deployed) buttons.push({ label: 'Undeploy', action: unitOrder(u, { type: 'zone', tiles: [] }) });
    if (u.kind === 'camp') buttons.push(raiseInto(ctx, u));
    buttons.push(...disband(u, rules));
  }
  let hint = null;
  if (routing.arm === 'move') hint = 'Click the map to move the army there; Esc cancels';
  else if (painting === 'paint' || painting === 'unpaint') hint = 'Click or drag on the map; Esc stops';
  else if (mine && !marching) hint = 'Right-click a tile to move the army there';
  return {
    name: `${owner}'s ${u.kind === 'camp' ? 'army' : u.kind} ${u.id}`,
    swatch: v.civs[u.civ]?.color,
    doing,
    numbers,
    list: unitRows.length ? [{ label: 'Units here', rows: unitRows }] : [],
    reasons: reasonsOf(ctx, u.id),
    buttons,
    hint,
  };
}

/** The army's pack animals: how many of the most it leads, the days a turn they save its line and the days
 *  their keeping takes. */
function beastRow(u, rules) {
  const n = u.beasts ?? 0;
  return {
    label: 'Pack animals',
    value: n >= 0.05 ? `${f1(n)} of ${f2(u.beasts_max)}, save ${f1(u.saves)} days a turn, take ${f1(u.keeping)}` : u.no_beasts ? `none: ${u.no_beasts}` : 'none',
    tip: `Animals its people lead, taken from the store its line ends at; each carries ${COUNTS[rules.pack_loads] ?? rules.pack_loads} loads. Keeping them takes days of its labour`,
  };
}

/** The march of an army with horsemen: at their pace where all ride, else at the slowest's. */
function marchRow(u) {
  if (!((u.stack?.[2] ?? 0) >= 0.05)) return [];
  const value = u.march > 1 ? `${COUNTS[u.march] ?? u.march} days’ walk a turn` : 'at a walk: its horsemen keep pace with the rest';
  return [{ label: 'March', value, tip: 'How far it goes in a turn: an army marches together, at its slowest' }];
}

/** What a cut-off army's line brings of what it eats, how long its pack lasts and the march to its
 *  nearest store. */
function supplyWords(u) {
  const brings = u.line ? Math.min(u.line.carry ?? u.eats, u.eats) : 0;
  const near = u.near_store ? `its nearest store is ${plural(u.near_store.turns, 'turn')}${u.near_store.turns === 1 ? "'s" : "'"} march` : 'it can walk to no store';
  return `its line brings ${f1(brings)} of the ${f1(u.eats)} it eats; its pack lasts ${plural(Math.round(u.food_turns), 'turn')}, and ${near}`;
}

/** What its civ pays it at a market (`pays`), or greyed why nothing. */
function payRow(ctx, u) {
  const tip = 'Salt and obsidian its civ sends it to buy food with at a market, when its line cannot feed it';
  if (u.pays.none) return { label: 'Pay', value: `none: ${u.pays.none}`, tip, grey: true };
  const wares = ctx.goods.map((g, f) => (u.pays.wares[f] > 0.005 ? `${g} ${f2(u.pays.wares[f])}` : null)).filter(Boolean);
  const market = ctx.v.markets[u.pays.market];
  return { label: 'Pay', value: `${wares.join(', ')} at the festival at (${hex(ctx, market.tile)})`, tip };
}

/** Why its tile gives no food: an army stripped it and it still rests; empty when it doesn't. */
function restWords(u) {
  return u.rests > 0 ? `this ground is stripped: nothing to take for ${plural(u.rests, 'more turn')}` : '';
}

/** What last turn put in its pack: from forage, pillage and its line. None before a turn has ended. */
function cameRow(u) {
  if (!u.came) return [];
  const bits = [
    [u.came.foraged, 'foraged'],
    [u.came.pillaged, 'pillaged'],
    [u.came.brought, 'its line brought'],
  ].filter(([x]) => x >= 0.05).map(([x, what]) => `${what} ${f1(x)}`);
  return [{ label: 'Food in', value: `last turn: ${bits.join(', ') || 'nothing'}${u.rests > 0 ? `; ${restWords(u)}` : ''}`, tip: 'What came into its pack: what it took from its tile and what its line carried' }];
}

/** Raise…: a count of one kind into this army, each refused with the engine's reason (greyed). */
function raiseInto(ctx, u) {
  const into = (fighter) => (n) => civOrder(u.civ, { type: 'raise', kind: 'camp', fighter, into: u.id, n });
  return {
    label: 'Raise…',
    stepper: { options: ['warriors', 'archers', 'horsemen'].map((f) => raiseOption(ctx, f, into(f))) },
  };
}
