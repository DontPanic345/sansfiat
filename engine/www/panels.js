// The selection: what is selected (a unit, a civ, a clan, a festival or a tile), what a click on a tile
// picks, and the panel's shape for each kind (spec items 15-17). `describe(ctx, sel)` gives the shape
// panel.js draws. A row of a shape that selects something carries the selection to `hooks.select`.
//
// A selection is {kind: 'unit', id}, {kind: 'civ', civ}, {kind: 'clan', id}, {kind: 'festival', id} or
// {kind: 'tile', tile}. `ctx` is what the page knows: {v (Sim.view), model (model.js), layout, terrain,
// goods, rules, sim, view (MapView), routing, outcome, painting}.

import { festivalShape, settlementShape, tileShape } from './panels-land.js';
import { wareRows } from './panels-goods.js';

export const f2 = (x) => (Math.round(x * 100) / 100).toString();
const ZONES = ['', 'valley', 'sealed valley', 'neck'];
const pct = (x) => `${(Math.round(x * 1000) / 10).toFixed(1)}%`;
const ORD = (n) => n + (n % 100 >= 11 && n % 100 <= 13 ? 'th' : ['th', 'st', 'nd', 'rd'][n % 10] ?? 'th');
const plural = (n, word) => `${n} ${word}${n === 1 ? '' : 's'}`;
const sum = (xs) => xs.reduce((a, b) => a + b, 0);
const f1 = (x) => x.toFixed(1);
const TENTHS = ['none', 'a tenth', 'a fifth', 'three tenths', 'two fifths', 'half', 'three fifths', 'seven tenths', 'four fifths', 'nine tenths', 'all'];
/** A share of days as words: 'a fifth' for 0.2, 'three tenths' for 0.3, 'all' for 1. */
export const shareWords = (x) => TENTHS[Math.round(Math.min(1, Math.max(0, x)) * 10)];

/** An order for unit `u` (its civ gives the order), in the wire form `Sim.act` takes. */
export const unitOrder = (u, order) => ({ type: 'order', civ: u.civ, order: { ...order, unit: u.id } });
/** A civ's order (raising warriors for its camp): `civ` is the civ's id. */
export const civOrder = (civ, order) => ({ type: 'order', civ, order });

/** The key `body.dataset.selected` and the cycle use: `unit:40`, `civ:3`, `clan:140`, `festival:12`, `tile:812`. */
export function keyOf(sel) {
  if (!sel) return '';
  switch (sel.kind) {
    case 'unit': return `unit:${sel.id}`;
    case 'civ': return `civ:${sel.civ}`;
    case 'clan': return `clan:${sel.id}`;
    case 'festival': return `festival:${sel.id}`;
    case 'settlement': return `settlement:${sel.id}`;
    default: return `tile:${sel.tile}`;
  }
}

/** The tile a selection stands on, or -1. */
export function tileOf(ctx, sel) {
  if (!sel) return -1;
  const { v } = ctx;
  switch (sel.kind) {
    case 'tile': return sel.tile;
    case 'civ': return v.civs[sel.civ]?.capital ?? -1;
    case 'clan': return v.clans[sel.id]?.home ?? -1;
    case 'festival': return v.markets[sel.id]?.tile ?? -1;
    case 'settlement': return v.settlements?.find((x) => x.id === sel.id)?.tile ?? -1;
    default: return v.units[sel.id]?.tile ?? -1;
  }
}

/** Whether the selection still exists (a disbanded unit or a gone festival does not). */
export function alive(ctx, sel) {
  if (!sel) return false;
  const { v } = ctx;
  switch (sel.kind) {
    case 'unit': return sel.id in v.units;
    case 'civ': return sel.civ in v.civs;
    case 'clan': return sel.id in v.clans;
    case 'festival': return sel.id in v.markets;
    case 'settlement': return !!v.settlements?.some((x) => x.id === sel.id);
    default: return true;
  }
}

export const marketOn = (ctx, i) => Object.values(ctx.v.markets).find((m) => m.tile === i);

/** Everything a left-click on tile `i` can pick, in cycle order: the player's units (by id), the capital,
 *  the clan whose home it is, the festival there, other civs' units, then the bare tile. */
export function candidates(ctx, i) {
  const { v } = ctx;
  const here = Object.values(v.units).filter((u) => u.tile === i).sort((a, b) => a.id - b.id);
  const out = here.filter((u) => u.civ === v.player).map((u) => ({ kind: 'unit', id: u.id }));
  for (const c of Object.values(v.civs)) if (c.capital === i) out.push({ kind: 'civ', civ: c.id });
  for (const k of Object.values(v.clans)) if (k.home === i) out.push({ kind: 'clan', id: k.id });
  for (const s of v.settlements ?? []) if (s.tile === i) out.push({ kind: 'settlement', id: s.id });
  const m = marketOn(ctx, i);
  if (m) out.push({ kind: 'festival', id: m.id });
  for (const u of here) if (u.civ !== v.player) out.push({ kind: 'unit', id: u.id });
  out.push({ kind: 'tile', tile: i });
  return out;
}

/** The selection a feed item stands for: its unit, its civ (a founding), its clan, its festival, else its tile. */
export function subjectOf(ctx, item) {
  const { v } = ctx;
  if (item.unit != null && item.unit in v.units) return { kind: 'unit', id: item.unit };
  if ((item.kind === 'civFounded' || item.kind === 'capitalFell') && item.civ != null && item.civ in v.civs) return { kind: 'civ', civ: item.civ };
  if (item.clan != null && item.clan in v.clans) return { kind: 'clan', id: item.clan };
  const st = item.tile != null && v.settlements?.find((x) => x.tile === item.tile);
  if ((item.kind === 'settlementFounded' || item.kind === 'settlementTaken') && st) return { kind: 'settlement', id: st.id };
  if (item.market != null && item.market in v.markets) return { kind: 'festival', id: item.market };
  return { kind: 'tile', tile: item.tile };
}

export function terrainLabel(ctx, i) {
  const l = ctx.layout;
  const t = ctx.terrain[l.terrain[i]];
  if (l.terrain[i] === 0) return l.lake[i] ? 'lake' : 'ocean';
  if (t.name === 'marsh') return 'marsh (delta)';
  return t.name;
}

/** The terrain name and what's on it: river, floodplain, pass, zone. */
export function tileKind(ctx, i) {
  const l = ctx.layout;
  const bits = [terrainLabel(ctx, i)];
  if (l.river[i] > 0) bits.push(`river (${l.river[i]} upstream)`);
  if (l.flood[i]) bits.push('floodplain');
  if (l.ground?.[i] > 0) bits.push(`field ground ${f2(l.ground[i])} days`);
  const field = ctx.model?.fieldAt(i);
  if (field) bits.push(`fields ${f1(field.days)} days (clan ${field.clan})`);
  if (l.pass[i]) bits.push('pass');
  if (l.zone[i] && ctx.country) bits.push(ZONES[l.zone[i]]);
  return bits.join(', ');
}

/** What tile `i` is to a clan: its home, in its territory, or on its festival route (can be several). */
export function clanRole(c, i) {
  const bits = [];
  if (c.home === i) bits.push('home');
  if (c.territory.includes(i)) bits.push('territory');
  if (c.routes.length && c.routes[0].path.includes(i)) bits.push('route');
  return bits;
}

export const hex = (ctx, i) => `${ctx.layout.q[i]}, ${ctx.layout.r[i]}`;
export const civName = (ctx, id) => ctx.v.civs[id]?.name ?? '?';
const unitName = (u) => { const k = u.kind === 'camp' ? 'army' : u.kind; return `${k[0].toUpperCase()}${k.slice(1)} ${u.id}`; };
const pack = (u) => sum(u.store);

/** A store's food: its first `rules.foods` goods; salt and obsidian are not food. */
export const foodOf = (ctx, store) => sum(store.slice(0, ctx.rules.foods));

/** Every good a store holds, food first then salt and obsidian, as "name amount". */
export const heldGoods = (ctx, store) => ctx.goods.map((g, f) => (store[f] > 0.005 ? `${g} ${f2(store[f])}` : null)).filter(Boolean);

/** The latest reasons the subject has (`Sim.notes`), newest first, for the panel's Why list. */
export function reasonsOf(ctx, id) {
  if (id == null) return [];
  return JSON.parse(ctx.sim.notes(id))
    .slice(0, ctx.rules.notes_shown)
    .map((n) => ({ turn: n.turn, text: n.text }));
}

/** The other units on a unit's tile, as list rows that select them. */
function unitsHere(u, ctx) {
  return Object.values(ctx.v.units)
    .filter((o) => o.tile === u.tile && o.id !== u.id)
    .sort((a, b) => a.id - b.id)
    .map((o) => ({ select: { kind: 'unit', id: o.id }, label: unitName(o), text: '' }));
}

/** The claim's count, from the model: every claimed tile is the civ's land. */
function claimNumbers(ctx, civ) {
  const c = ctx.model.claims.get(civ);
  if (!c) return [];
  return [
    {
      label: 'Claimed',
      value: c.claimed,
      tip: 'Tiles the civ claims, joined to its capital: its land, held with nobody standing on it, and lost to a rival army that ends its turn on one',
    },
  ];
}

/** The army's people by kind and their strength, attacking and defending (hunger in, entrenchment apart), from
 *  the engine's rules (`Sim.rules`): each fighter's people times its attack or defence. */
function strengthOf(ctx, u) {
  const { rules } = ctx;
  const hungry = u.hungry > 0 ? rules.fight.hungry : 1;
  const stack = u.stack ?? [];
  const attack = rules.fighters.reduce((a, f, k) => a + (stack[k] ?? 0) * f.attack * hungry, 0);
  const defence = rules.fighters.reduce((a, f, k) => a + (stack[k] ?? 0) * f.defence * hungry, 0);
  const bonus = Math.min(u.still * rules.fight.entrench, rules.fight.entrench_cap);
  return { attack, defence, bonus, hungry };
}

/** The camp's panel (spec item 16, Camp; build-4: the army's fighters, strength, entrenchment and Raise…). */
function campShape(ctx, u) {
  const { v, sim, rules, routing, painting } = ctx;
  const mine = u.civ === v.player;
  const unitRows = unitsHere(u, ctx);
  const owner = civName(ctx, u.civ);
  const deployed = u.kind === 'camp' && u.territory.length > 1;
  const capital = v.civs[u.civ]?.capital === u.tile;
  const marching = u.dest != null;
  const r = marching ? JSON.parse(sim.route(u.id)) : null;
  let base;
  // A camp cut off by a rival's land, hungry `fight.surrender` turns and not marching, surrenders whole.
  const yields = u.cut_by != null && (u.dest == null || u.dest === u.tile) && rules.fight.surrender <= rules.hungry_turns;
  if (u.hungry > 0 && yields) base = `Hungry ${plural(u.hungry, 'turn')}, cut off by ${civName(ctx, u.cut_by)}’s land: surrenders to ${civName(ctx, u.cut_by)} at ${rules.fight.surrender}`;
  else if (u.hungry > 0) base = `Hungry ${plural(u.hungry, 'turn')}: loses a warrior at ${rules.hungry_turns}`;
  else if (yields) base = `Cut off by ${civName(ctx, u.cut_by)}’s land: hungry ${rules.fight.surrender} turns standing here, it surrenders`;
  else if (u.cut_at) base = `Cut off: ${civName(ctx, u.cut_at.by)}'s army holds its line at ${hex(ctx, u.cut_at.at)}`;
  else if (u.cut_off) base = "Cut off: its line can't feed it";
  else if (marching) base = `Marching to ${hex(ctx, u.dest)}${r ? `: ${plural(r.turns, 'turn')}` : ': no route'}`;
  else if (deployed) base = `Holding ${u.territory.length} tiles round ${hex(ctx, u.tile)}`;
  else if (capital) base = 'At the capital';
  else base = `At ${hex(ctx, u.tile)}`;
  const extra = [];
  if (v.contested?.includes(u.tile)) extra.push(`Fighting at (${hex(ctx, u.tile)})`);
  if (u.bows) extra.push('Making bows');
  const doing = [...extra, base].join(' · ');

  const line = u.cut_at
    ? 'cut'
    : u.line && u.line.path.length
      ? `${plural(u.line.path.length, 'step')}, line ${f2(u.line.cost)} days, carries ${u.line.carry == null ? 'without limit' : `${f2(u.line.carry)} food a turn`}`
      : u.line
        ? 'at the capital'
        : 'none';
  const st = strengthOf(ctx, u);
  const numbers = [
    { label: 'Warriors', value: f2(u.stack?.[0] ?? u.people), tip: 'The warriors in this army' },
    { label: 'Archers', value: f2(u.stack?.[1] ?? 0), tip: 'The archers in this army: weaker taking a tile, stronger holding one' },
    { label: 'Attack', value: f2(st.attack), tip: `Strength taking a tile it doesn't hold: each fighter's people times its attack${st.hungry < 1 ? `, ×${rules.fight.hungry} while hungry` : ''}` },
    { label: 'Defence', value: f2(st.defence), tip: `Strength holding a tile: each fighter's people times its defence${st.hungry < 1 ? `, ×${rules.fight.hungry} while hungry` : ''}` },
    {
      label: 'Entrenched',
      value: u.still > 0 ? `${plural(u.still, 'turn')}, +${Math.round(100 * st.bonus)}%` : 'no',
      tip: `Turns it has stood still; each turn adds ${Math.round(100 * rules.fight.entrench)}% to its defence, to ${Math.round(100 * rules.fight.entrench_cap)}%`,
    },
    ...(u.kind === 'camp'
      ? [{ label: 'Armed', value: pct(u.armed ?? 0), tip: `The share of its people with an obsidian blade, which fights ×${rules.arms.edge} (taken at the store when raised; none for archers)` }]
      : []),
    { label: 'Pack', value: `${f2(pack(u))} of ${f2(u.pack_cap)}, ${plural(Math.round(u.food_turns), 'turn')} of food`, tip: 'Food it carries, and the turns that lasts' },
    { label: 'Line', value: line, tip: 'Its line home: steps, the days it costs, and the food a turn it carries with all its labour' },
    { label: 'Draws on', value: u.draws_on ? (u.draws_on.label === 'capital' ? 'its capital' : `its settlement at (${hex(ctx, u.draws_on.tile)})`) : 'none', tip: 'The store its line home ends at: its pay comes from here, and its food when no market feeds it cheaper' },
    ...(u.buys_at ? [{ label: 'Buys at', value: `the festival at (${hex(ctx, u.buys_at.tile)}), ${f2(u.buys_at.food)} food waiting`, tip: 'Its line ends at this market: it buys food there with the wares its civ sends it' }] : []),
  ];
  if (u.kind === 'camp') {
    const guard = u.guard.length ? u.guard.reduce((a, b) => a + b, 0) / u.guard.length : 0;
    numbers.push({
      label: 'Zone',
      value: deployed ? `${u.territory.length} of ${u.zone_cap} tiles, holds ${u.held.length}, guard ${f2(guard)} a tile` : `not deployed (up to ${u.zone_cap} tiles)`,
      tip: `Tiles of its zone, the most it may take, the tiles its warriors hold, and the guard on the least of them (${u.guard.length ? f2(Math.min(...u.guard)) : '0'})`,
    });
  }
  const buttons = [];
  if (mine) {
    buttons.push({ label: 'Move to…', arm: 'move' });
    if (marching) buttons.push({ label: 'Stop', action: unitOrder(u, { type: 'move', to: u.tile }) });
    if (u.kind === 'camp') {
      buttons.push({ label: 'Paint (P)', paint: 'paint' }, { label: 'Unpaint (U)', paint: 'unpaint' });
    }
    buttons.push({ label: 'Forage', action: unitOrder(u, { type: 'forage' }) });
    buttons.push({ label: 'Pillage', action: unitOrder(u, { type: 'pillage' }) });
    buttons.push({ label: 'Resupply', action: unitOrder(u, { type: 'resupply' }) });
    buttons.push(...switchButtons(u));
    if (deployed) buttons.push({ label: 'Undeploy', action: unitOrder(u, { type: 'zone', tiles: [] }) });
    if (u.kind === 'camp') buttons.push(raiseInto(u, rules));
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

/** The two switches as the buttons show them (the camp and the scout share them). */
function switchButtons(u) {
  return [
    { label: `Auto-forage: ${u.auto_forage ? 'on' : 'off'}`, action: unitOrder(u, { type: 'switches', forage: !u.auto_forage, supply: u.auto_supply }) },
    { label: `Auto-supply: ${u.auto_supply ? 'on' : 'off'}`, action: unitOrder(u, { type: 'switches', forage: u.auto_forage, supply: !u.auto_supply }) },
  ];
}

/** Raise…: a count of warriors or archers into this army, each refused with the engine's reason (greyed). */
function raiseInto(u) {
  const into = (fighter) => (n) => civOrder(u.civ, { type: 'raise', kind: 'camp', fighter, into: u.id, n });
  return {
    label: 'Raise…',
    stepper: { options: [{ label: 'warriors', cap: 10, make: into('warriors') }, { label: 'archers', cap: 10, make: into('archers') }] },
  };
}

/** Disband…: a count of one kind the army has (an option per kind present), or of the people of a scout
 *  (`people`, shown from two people). Disband all is its own button and sends the whole unit, with no count. */
function disband(u, rules = null) {
  const options = [];
  if (rules) {
    rules.fighters.forEach((f, k) => {
      const people = u.stack?.[k] ?? 0;
      if (people >= 1) options.push({ label: f.name, cap: Math.floor(people), make: (n) => unitOrder(u, { type: 'disband', n, fighter: f.name }) });
    });
  } else if (Math.floor(u.people) >= 2) {
    options.push({ label: 'people', cap: Math.floor(u.people), make: (n) => unitOrder(u, { type: 'disband', n }) });
  }
  const all = { label: 'Disband all', action: unitOrder(u, { type: 'disband' }) };
  return options.length ? [{ label: 'Disband…', stepper: { options } }, all] : [all];
}

/** A scout's panel (spec items 23-26): what it does (the engine's words), its pack and store, its route's known
 *  and possible costs, the search's mountains to check and left, and the buttons. */
function scoutShape(ctx, u) {
  const { v, routing, outcome, rules, sim } = ctx;
  const mine = u.civ === v.player;
  const plan = u.plan;
  const search = u.search;
  const left = search?.left ?? [];
  const base = u.doing ? u.doing.charAt(0).toUpperCase() + u.doing.slice(1) : `At ${hex(ctx, u.tile)}`;
  const doing = [...(u.hungry > 0 ? [`Hungry ${plural(u.hungry, 'turn')}: loses a person at ${rules.hungry_turns}`] : []), base].join(' · ');
  const numbers = [
    { label: 'People', value: f2(u.people), tip: 'The people in the scout' },
    { label: 'Pack', value: `${f2(pack(u))} of ${f2(u.pack_cap)}, ${plural(Math.round(u.food_turns), 'turn')} of food`, tip: 'Food it carries, and the turns that lasts: it eats from its pack and fills it at a store' },
    {
      label: 'Store',
      value: u.store_walk ? `${hex(ctx, u.store_walk.tile)}, ${plural(u.store_walk.turns, 'turn')} away` : 'none within reach',
      tip: 'The nearest store of its civ and the walk there; it walks there when its pack holds no more than the walk and two turns over',
    },
    { label: 'Known route', value: plan?.known ? `${f2(plan.known.cost)} days` : 'none', tip: 'The days of the route over the tiles the player has seen' },
    { label: 'Possible route', value: plan?.possible ? `${f2(plan.possible.cost)} days` : 'none', tip: 'The days of the cheapest route if the unrevealed tiles are as they could be' },
    {
      label: 'Unrevealed',
      value: search ? `${search.next.length} to check${left.length ? `; ${left.length} left` : ''}` : 'none',
      tip: "Mountains the search won't reveal: the cheapest route through each costs at least the route it knows",
    },
  ];
  const buttons = [];
  if (mine) {
    buttons.push({ label: 'Move to…', arm: 'move' }, { label: 'Route from…', arm: 'start' }, { label: 'Route to…', arm: 'to' });
    if (u.route) buttons.push({ label: 'Clear route', action: unitOrder(u, { type: 'clearRoute' }) });
    if (u.dest != null) buttons.push({ label: 'Stop', action: unitOrder(u, { type: 'move', to: u.tile }) });
    buttons.push(...disband(u));
  }
  let hint = null;
  if (routing.arm === 'move') hint = 'Click the map for where the scout goes; Esc cancels';
  else if (routing.arm === 'start') hint = "Click the map for the route's start; Esc cancels";
  else if (routing.arm === 'to') hint = `Click the map for the route's end (from (${hex(ctx, routing.start ?? u.tile)})); Esc cancels`;
  else if (routing.start != null) hint = `Route from (${hex(ctx, routing.start)}): now Route to…`;
  else if (outcome === 'found') hint = 'Last route: found.';
  else if (outcome === 'nopath') hint = 'Last route: no route can exist.';
  const list = [];
  const unitRows = unitsHere(u, ctx);
  if (unitRows.length) list.push({ label: 'Units here', rows: unitRows });
  if (left.length) {
    list.push({
      label: 'Left unrevealed',
      rows: left.map((m) => ({
        centre: m.tile,
        label: `(${hex(ctx, m.tile)}):`,
        text: `${f2(m.through)} through it${search.known != null ? `, can't beat the known ${f2(search.known)}` : ''}`,
      })),
    });
  }
  return {
    name: `${civName(ctx, u.civ)}'s scout ${u.id}`,
    swatch: v.civs[u.civ]?.color,
    doing,
    numbers,
    list,
    reasons: reasonsOf(ctx, u.id),
    buttons,
    hint,
  };
}

/** Why clan `k` is `civ`'s, or of no civ, and what one more turn does: an army alone on its home wins it. */
function whose(ctx, k, civ) {
  const me = ctx.v.player;
  const own = (c) => (c.id === me ? 'your' : `${c.name}’s`);
  const rule = 'A civ’s army ending a turn alone on a clan’s home wins it: an unaligned clan at once, a rival’s in two turns (freed, then won)';
  if (!civ) return `Unaligned: it joins the civ whose army ends a turn alone on its home, or the civ it leans to most. ${rule}`;
  const since = k.joined_on != null ? ` on turn ${k.joined_on}` : '';
  switch (k.reason) {
    case 'army': return `Won by ${own(civ)} army standing on its home${since}. It stays ${civ.name}’s until a rival’s army stands on its home, it leans away, or ${civ.name} falls`;
    case 'gift': return `Won by ${civ.name}’s gifts${since}. It stays ${civ.name}’s until a rival’s army stands on its home, it leans away, or ${civ.name} falls`;
    case 'trade': return `Won by trade at ${civ.name}’s market${since}. It stays ${civ.name}’s until a rival’s army stands on its home, it leans away, or ${civ.name} falls`;
    default: return civ.clan === k.id
      ? `${civ.name}’s own clan`
      : `${civ.name}’s since founding. It stays ${civ.name}’s until a rival’s army stands on its home, it leans away, or ${civ.name} falls`;
  }
}

/** The freed line of an unaligned clan an army freed: who freed it, and who one more turn makes its owner. */
function freedLine(ctx, k) {
  if (k.civ != null || k.freed == null) return null;
  const by = ctx.v.civs[k.freed];
  if (!by) return null;
  const turn = k.freed_on != null ? ` on turn ${k.freed_on}` : '';
  const text = by.id === ctx.v.player
    ? 'Freed by you: one more turn with an army on its home makes it yours'
    : `Freed by ${by.name}: one more turn with an army on its home makes it ${by.name}’s`;
  return { label: 'Freed', value: `${text}${turn}`, tip: 'A rival’s clan an army stood on is unaligned for a turn; if that army (or any one civ’s army alone) ends another turn on its home, it joins that civ' };
}

/** The unaligned clans leaning towards civ `id`, strongest first, up to ten: rows that select their clan. */
function leaningRows(ctx, id) {
  const { v, rules } = ctx;
  return Object.values(v.clans)
    .filter((k) => k.civ == null && (k.leaning[id] ?? 0) > 0)
    .sort((a, b) => b.leaning[id] - a.leaning[id] || a.id - b.id)
    .slice(0, 10)
    .map((k) => {
      const [top, lean] = Object.entries(k.leaning).sort(([, a], [, b]) => b - a)[0];
      const leads = lean > k.leaning[id] ? ` · ${civName(ctx, +top)} leads` : '';
      const starving = k.starving ? ' · starving' : '';
      const share = Math.round((100 * k.leaning[id]) / rules.join);
      return { select: { kind: 'clan', id: k.id }, label: `Clan ${k.id}`, text: `${f2(k.people)} people${starving} · leaning ${share}%${leads}` };
    });
}

/** A civ's panel (spec item 16, Civ): its Standing with the parts in the tooltip, its store, its gifts and
 *  keep, its claim, the leaning clans and its units. Only the player's civ has buttons. Raise… makes a new army
 *  at the capital (warriors or archers) or a scout (build-4). A fallen civ has no buttons. */
function civShape(ctx, c) {
  const { v, rules, painting } = ctx;
  const mine = c.id === v.player;
  if (c.fallen) {
    const [turn, by] = c.fallen;
    return {
      name: c.name,
      swatch: c.color,
      doing: `Fallen to ${civName(ctx, by)} on turn ${turn}`,
      numbers: [],
      list: [],
      reasons: reasonsOf(ctx, c.id),
      buttons: [],
    };
  }
  const s = ctx.model.standing.get(c.id);
  const civs = Object.values(v.civs).length;
  const posture = c.besieged ? '; besieged' : c.pressed ? '; its capital is pressed' : '';
  const doing = `${mine ? `You lead ${c.name}: ` : ''}Standing ${pct(s.total)}, ${ORD(s.rank)} of ${civs}${posture}`;
  const stored = heldGoods(ctx, c.store);
  const numbers = [
    { label: 'Standing', value: pct(s.total), tip: 'The people of its aligned clans and units, as a share of everyone.' },
    { label: 'People', value: f2(c.people), tip: 'The people in its clans' },
    {
      label: 'Living',
      value: `gathering ${Math.round(c.living.gathering)} · farming ${Math.round(c.living.farming)} · in the army ${Math.round(c.living.army)}`,
      tip: 'Its people by how they live: in clans that gather, in settled clans that farm, or in its units. A clan settles once its fields have taken a share of its days for a while',
    },
    { label: 'Settled', value: `${c.living.settled} of ${c.clans} clans`, tip: 'Its clans that have settled to farm; each still gathers some of its days' },
    { label: 'Clans', value: c.clans, tip: 'Clans it holds' },
    {
      label: 'Store',
      value: `${f2(foodOf(ctx, c.store))} of ${rules.store_cap}`,
      tip: `${stored.join(', ') || 'Empty'}${c.lost > 0.005 ? `; lost ${f2(c.lost)} last turn` : ''}`,
    },
    ...wareRows(ctx, c.store, true, 'its store', c.capital),
    {
      label: 'Last turn',
      value: `kept ${f2(c.keep)} · posted ${f2(c.posted)}`,
      tip: 'Food kept in its store and posted to festivals last turn; the gift row says what was given',
    },
    { label: 'Joined', value: c.joined, tip: 'Clans joined since founding' },
    ...claimNumbers(ctx, c.id),
    giftRow(c),
    ...(c.reach_line ? [{ label: 'Reach', value: c.reach_line, tip: 'What you can order now that brings a clan or a rival’s land: an army that ends its turn on a clan’s home, the gift, an army that ends its turn on a rival’s tile' }] : []),
    ...(c.capital_line ? [{ label: 'Capital', value: c.capital_line, tip: 'A rival army that ends its turn on your capital with no army of yours there takes it, and you lose' }] : []),
    {
      label: 'Keep',
      value: `${f2(c.keep)}${c.keep_set == null ? ` (not set: the default, a full pack for its camps, ${f2(c.keep)} now)` : ''}`,
      tip: 'The food the civ keeps in its store out of posting and gifts; unset, it is a full pack for its camps and moves as they do',
    },
  ];
  const buttons = [];
  if (mine) {
    buttons.push({
      label: 'Raise…',
      stepper: {
        options: [
          { label: 'warriors', cap: 10, make: (n) => civOrder(c.id, { type: 'raise', kind: 'camp', fighter: 'warriors', n }) },
          { label: 'archers', cap: 10, make: (n) => civOrder(c.id, { type: 'raise', kind: 'camp', fighter: 'archers', n }) },
          { label: 'a scout', cap: 10, make: (n) => civOrder(c.id, { type: 'raise', n, kind: 'scout' }) },
        ],
      },
    });
    buttons.push({ label: 'Gift −1', action: { type: 'setGift', food: Math.max(0, c.gift - 1) } });
    buttons.push({ label: 'Gift +1', action: { type: 'setGift', food: Math.min(rules.gift_max, c.gift + 1) } });
    const base = c.keep;
    buttons.push({ label: 'Keep −1', action: { type: 'setKeep', food: Math.max(0, base - 1) } });
    buttons.push({ label: 'Keep +1', action: { type: 'setKeep', food: base + 1 } });
    if (c.keep_set != null) buttons.push({ label: 'Keep default', action: { type: 'setKeep', food: null } });
    buttons.push({ label: 'Claim (P)', paint: 'claim' }, { label: 'Unclaim (U)', paint: 'unclaim' });
    const posts = (v.signposts ?? []).filter((s) => s.civ === c.id).length;
    const full = posts >= rules.signposts ? `A civ keeps ${rules.signposts} signposts at a time: remove one first` : '';
    buttons.push({ label: 'Signpost…', arm: 'signpost', why: full });
  }
  const units = Object.values(v.units).filter((u) => u.civ === c.id).sort((a, b) => a.id - b.id);
  const unitRows = units.map((u) => ({ select: { kind: 'unit', id: u.id }, label: unitName(u), text: `(${hex(ctx, u.tile)})` }));
  let hint = null;
  if (painting === 'claim' || painting === 'unclaim') hint = 'Click or drag on the map; Esc stops';
  else if (ctx.routing.arm === 'signpost') hint = 'Click the map where the signpost stands; Esc cancels';
  return {
    name: c.name,
    swatch: c.color,
    doing,
    numbers,
    list: [
      { label: 'Leaning clans', rows: leaningRows(ctx, c.id), empty: `No clan leans towards ${c.name} yet.` },
      { label: `Units (${units.length})`, rows: unitRows, empty: 'No units.' },
    ],
    reasons: reasonsOf(ctx, c.id),
    buttons,
    hint,
  };
}

/** The Gift row: the gift, the clans it reaches now, what it gave and what was left unspent. */
function giftRow(c) {
  const left = Math.max(0, c.gift - c.given);
  const n = c.gift_reach;
  const reach = n === 0 ? 'reaches no clan' : `reaches ${n} clan${n === 1 ? '' : 's'}`;
  let tip = 'Food a turn given to clans not its own at its market, which draws them to lean to the civ. ';
  if (n === 0) tip += 'It reaches no clan: no clan at your market is not already yours, and a gift reaches only clans that trade there.';
  else if (left > 0.005) tip += `It left ${f1(left)} unspent: the store held less than keep plus gift.`;
  else tip += 'The whole gift was given.';
  return { label: 'Gift', value: `${f1(c.gift)} a turn · ${reach} · gave ${f1(c.given)} · left ${f1(left)}`, tip };
}

/** A clan's panel (spec item 16, Clan): nothing to order, so no buttons. */
function clanShape(ctx, k) {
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
  const numbers = [
    { label: 'Civ', value: civ ? civ.name : 'None', tip: whose(ctx, k, civ) },
    ...[freedLine(ctx, k)].filter(Boolean),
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
    doing,
    numbers,
    reasons: reasonsOf(ctx, k.id),
    buttons: [],
  };
}

/** The panel's shape for a selection, or null if it is gone. */
export function describe(ctx, sel) {
  if (!sel || !alive(ctx, sel)) return null;
  const { v } = ctx;
  const key = keyOf(sel);
  let shape;
  switch (sel.kind) {
    case 'unit': {
      const u = v.units[sel.id];
      shape = u.kind === 'scout' ? scoutShape(ctx, u) : campShape(ctx, u);
      break;
    }
    case 'civ': shape = civShape(ctx, v.civs[sel.civ]); break;
    case 'clan': shape = clanShape(ctx, v.clans[sel.id]); break;
    case 'festival': shape = festivalShape(ctx, v.markets[sel.id]); break;
    case 'settlement': shape = settlementShape(ctx, v.settlements.find((x) => x.id === sel.id)); break;
    default: shape = tileShape(ctx, sel);
  }
  return { ...shape, key };
}
