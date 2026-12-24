// The selection: what is selected (a unit, a civ, a clan, a festival or a tile), what a click on a tile
// picks, and the panel's shape for each kind (spec items 15-17). `describe(ctx, sel)` gives the shape
// panel.js draws. A row of a shape that selects something carries the selection to `hooks.select`.
//
// A selection is {kind: 'unit', id}, {kind: 'civ', civ}, {kind: 'clan', id}, {kind: 'festival', id} or
// {kind: 'tile', tile}. `ctx` is what the page knows: {v (Sim.view), model (model.js), layout, terrain,
// goods, rules, sim, view (MapView), routing, outcome, painting}.

import { campShape } from './panels-army.js';
import { clanShape } from './panels-clan.js';
import { festivalShape, settlementShape, tileShape } from './panels-land.js';
import { feastRow, giftRow, storeRows } from './panels-store.js';

export const f2 = (x) => (Math.round(x * 100) / 100).toString();
const ZONES = ['', 'valley', 'sealed valley', 'neck'];
const pct = (x) => `${(Math.round(x * 1000) / 10).toFixed(1)}%`;
const ORD = (n) => n + (n % 100 >= 11 && n % 100 <= 13 ? 'th' : ['th', 'st', 'nd', 'rd'][n % 10] ?? 'th');
export const plural = (n, word) => `${n} ${word}${n === 1 ? '' : 's'}`;
export const sum = (xs) => xs.reduce((a, b) => a + b, 0);
export const f1 = (x) => x.toFixed(1);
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
  if (l.graze?.[i] > 0) bits.push(`room for ${f1(l.graze[i])} animals`);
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
/** Hex steps between two tiles. */
const hexSteps = (ctx, a, b) => {
  const [dq, dr] = [ctx.layout.q[a] - ctx.layout.q[b], ctx.layout.r[a] - ctx.layout.r[b]];
  return (Math.abs(dq) + Math.abs(dr) + Math.abs(dq + dr)) / 2;
};
export const civName = (ctx, id) => ctx.v.civs[id]?.name ?? '?';
export const unitName = (u) => { const k = u.kind === 'camp' ? 'army' : u.kind; return `${k[0].toUpperCase()}${k.slice(1)} ${u.id}`; };
export const pack = (u) => sum(u.store);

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
export function unitsHere(u, ctx) {
  return Object.values(ctx.v.units)
    .filter((o) => o.tile === u.tile && o.id !== u.id)
    .sort((a, b) => a.id - b.id)
    .map((o) => ({ select: { kind: 'unit', id: o.id }, label: unitName(o), text: '' }));
}

/** A way of a route, or a march: its days and the turns a walker takes. */
export const routeWords = (r) => `${f2(r.cost)} days, ${plural(r.turns, 'turn')}`;

/** What a scout's route gains by its trails: those to lay, those that lie on it, or none. */
function trailWords({ to_lay, laid }) {
  if (to_lay > 0) return `${plural(to_lay, 'trail')} to lay${laid > 0 ? `, ${laid} on it` : ''}`;
  return laid > 0 ? `${plural(laid, 'trail')} on it, none to lay` : 'open ground: no trail to lay, so it makes nothing nearer';
}

/** What an errand takes from the store: a scout at a store fills its pack before it sets out. */
function fillWords(ctx, u) {
  if (u.store_walk?.turns !== 0) return '';
  const civ = ctx.v.civs[u.civ];
  const st = ctx.v.settlements?.find((s) => s.tile === u.tile);
  const takes = Math.min(u.pack_cap - pack(u), foodOf(ctx, (st ?? civ).store));
  return takes >= 1 ? ` · it fills its pack first: ${f1(takes)} food from the store` : '';
}

/** What a raise order would add to an army's strength, in words (`Sim.raiseAdds`), or '' where it can't be made. */
export function raisePreview(ctx, action) {
  const a = JSON.parse(ctx.sim.raiseAdds(JSON.stringify(action)));
  if (a.error) return '';
  const of = a.obsidian_attack.toFixed(2) === a.obsidian_defence.toFixed(2)
    ? `${f2(a.obsidian_attack)} of it`
    : `${f2(a.obsidian_attack)} of the attack, ${f2(a.obsidian_defence)} of the defence`;
  const arms = a.armed > 0.005 ? `; obsidian arms ${f2(a.armed)}: ${of}` : '';
  return `adds ${f1(a.attack)} attack, ${f1(a.defence)} defence${arms}`;
}

/** How many of `n` people a raise order brings: the engine raises as many as the clans there can spare. */
const comes = (ctx, make) => (n) => JSON.parse(ctx.sim.raiseAdds(JSON.stringify(make(n)))).people ?? 0;

/** A Raise… stepper's option for a fighter: its order, how many come, and what `n` of them would add (`beside`
 *  says what they join or stand beside). */
export const raiseOption = (ctx, fighter, make, beside = '') => ({
  label: fighter, cap: 10, make, comes: comes(ctx, make), short: SHORT, preview: (n) => `${raisePreview(ctx, make(n))}${beside}`,
});

/** A Raise… stepper's option for a scout. */
export const scoutOption = (ctx, make) => ({ label: 'a scout', cap: 10, make, comes: comes(ctx, make), short: SHORT });

/** Why no more than `max` can be raised, when the clans are what is short. */
const SHORT = (max) => `${max} at most: no other clan at this market has a person to spare`;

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

/** The two switches as the buttons show them (the camp and the scout share them). */
export function switchButtons(u) {
  return [
    { label: `Auto-forage: ${u.auto_forage ? 'on' : 'off'}`, action: unitOrder(u, { type: 'switches', forage: !u.auto_forage, supply: u.auto_supply }) },
    { label: `Auto-supply: ${u.auto_supply ? 'on' : 'off'}`, action: unitOrder(u, { type: 'switches', forage: u.auto_forage, supply: !u.auto_supply }) },
  ];
}

/** Disband…: a count of one kind the army has (an option per kind present), or of the people of a scout
 *  (`people`, shown from two people). Disband all is its own button and sends the whole unit, with no count. */
export function disband(u, rules = null) {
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
    { label: 'Known route', value: plan?.known ? `${routeWords(plan.known)} · ${trailWords(plan.known)}` : 'none', tip: 'The days of the route over the tiles the player has seen, and the trails the scout lays on it: on forest, hills and mountain passes, never on open ground' },
    { label: 'Possible route', value: plan?.possible ? routeWords(plan.possible) : 'none', tip: 'The days of the cheapest route if the unrevealed tiles are as they could be' },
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
  if (routing.arm === 'move') hint = `Click the map for where the scout goes; Esc cancels${fillWords(ctx, u)}`;
  else if (routing.arm === 'start') hint = "Click the map for the route's start; Esc cancels" + fillWords(ctx, u);
  else if (routing.arm === 'to') hint = `Click the map for the route's end (from (${hex(ctx, routing.start ?? u.tile)})); Esc cancels${fillWords(ctx, u)}`;
  else if (routing.start != null) hint = `Route from (${hex(ctx, routing.start)}): now Route to…`;
  else if (outcome === 'found' && u.route) hint = 'Last route: found.';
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

/** Keep…'s count: any keep up to the store's cap in one order, and what it would leave to give and post now. */
function keepOption(ctx, c) {
  const held = foodOf(ctx, c.store);
  return {
    label: 'food', cap: ctx.rules.store_cap, min: 0, start: Math.round(c.keep), make: (food) => ({ type: 'setKeep', food }),
    preview: (n) => `the store holds ${f1(held)}: ${f1(Math.max(0, held - n))} past it to give and post`,
  };
}

/** The lit tiles the panel lists while Signpost… is armed. */
const SITES_SHOWN = 5;

/** A civ's panel (spec item 16, Civ): its Standing with the parts in the tooltip, its store, its gifts and
 *  keep, its claim, the leaning clans and its units. Only the player's civ has buttons. Raise… makes a new army
 *  at the capital (warriors, archers or horsemen) or a scout. A fallen civ has no buttons. */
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
  const numbers = [
    { label: 'Standing', value: pct(s.total), tip: 'The people of its clans and units, as a share of everyone. Unaligned clans count toward everyone and to no civ' },
    { label: 'People', value: f2(c.people), tip: 'The people in its clans' },
    {
      label: 'Living',
      value: `gathering ${Math.round(c.living.gathering)} · farming ${Math.round(c.living.farming)} · herding ${Math.round(c.living.herding)} · in the army ${Math.round(c.living.army)}`,
      tip: 'Its people by how they live: in clans that gather, in settled clans that farm, in clans that herd, or in its units. A clan settles once its fields have taken a share of its days for a while',
    },
    { label: 'Settled', value: `${c.living.settled} of ${c.clans} clans`, tip: 'Its clans that have settled to farm; each still gathers some of its days' },
    { label: 'Clans', value: c.clans, tip: 'Clans it holds' },
    ...storeRows(ctx, { store: c.store, cap: rules.store_cap, ledger: c.ledger, tile: c.capital, always: true, tip: c.lost > 0.005 ? `lost ${f2(c.lost)} last turn` : '' }),
    { label: 'Joined', value: c.joined, tip: 'Clans joined since founding' },
    ...claimNumbers(ctx, c.id),
    giftRow(ctx, c),
    feastRow(ctx, c),
  ];
  // What there is to do and to fear, said before the counts: beside them, at the top of the panel.
  const next = [
    ...(c.reach_line ? [{ label: 'Reach', value: c.reach_line, tip: 'What you can order now that brings a clan or a rival’s land: an army that wins a clan on its home, the gift, an army that ends its turn on a rival’s tile' }] : []),
    ...(c.capital_line ? [{ label: 'Capital', value: c.capital_line, tip: 'A rival army that ends its turn on your capital with no army of yours there takes it, and you lose' }] : []),
  ];
  numbers.push(
    {
      label: 'Keep',
      value: `${f2(c.keep)}${c.keep_set == null ? ' (not set: a full pack for its camps)' : ''}: gifts and the market take only what the store holds past it`,
      tip: 'The food the civ keeps in its store out of posting and gifts; unset, it is a full pack for its camps and moves as they do',
    },
  );
  const buttons = [];
  if (mine) {
    const scouts = (n) => civOrder(c.id, { type: 'raise', n, kind: 'scout' });
    // An army already home: its own Raise… adds to it, this one stands a second beside it.
    const home = Object.values(v.units).find((u) => u.civ === c.id && u.kind === 'camp' && u.tile === c.capital);
    const beside = home ? `; a new army beside army ${home.id}: to add to that one, press its own Raise…` : '; a new army';
    buttons.push({
      label: 'Raise…',
      stepper: {
        options: [
          ...['warriors', 'archers', 'horsemen'].map((fighter) => raiseOption(ctx, fighter, (n) => civOrder(c.id, { type: 'raise', kind: 'camp', fighter, n }), beside)),
          scoutOption(ctx, scouts),
        ],
      },
    });
    buttons.push({ label: 'Gift −1', why: c.gift <= 0 ? 'the gift is already zero' : null, action: { type: 'setGift', food: Math.max(0, c.gift - 1) } });
    buttons.push({ label: 'Gift +1', why: c.gift >= rules.gift_max ? 'the gift is already at its limit' : null, action: { type: 'setGift', food: Math.min(rules.gift_max, c.gift + 1) } });
    buttons.push({ label: 'Beer −1', why: c.beer <= 0 ? 'the beer gift is already zero' : null, action: { type: 'setFeast', beer: Math.max(0, c.beer - 1) } });
    buttons.push({ label: 'Beer +1', why: c.beer >= rules.beer.cap ? 'the beer gift is already at its limit' : null, action: { type: 'setFeast', beer: Math.min(rules.beer.cap, c.beer + 1) } });
    buttons.push({ label: 'Keep…', stepper: { options: [keepOption(ctx, c)] } });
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
  else if (ctx.routing.arm === 'signpost') {
    const sites = ctx.view?.sites ?? [];
    const lit = sites.length
      ? `${plural(sites.length, 'lit tile')} would draw a daughter`
      : 'no tile your clans can walk to would feed a daughter now: other clans gather them';
    hint = `Click the map where the signpost stands: ${lit}; Esc cancels${ctx.routing.refusal ? ` · Not there: ${ctx.routing.refusal}` : ''}`;
  }
  // Choosing a signpost's tile, the panel is the choice: the lit tiles, each a link that centres the map on it.
  const siting = mine && ctx.routing.arm === 'signpost';
  const siteRows = (ctx.view?.sites ?? []).slice(0, SITES_SHOWN).map(([tile, worth]) => ({
    centre: tile, label: `(${hex(ctx, tile)})`, text: `feeds her ${Math.round(100 * Math.min(worth, 1))}%, ${plural(hexSteps(ctx, c.capital, tile), 'step')} from your capital`,
  }));
  return {
    name: c.name,
    swatch: c.color,
    doing,
    numbers: siting ? [] : numbers,
    next: siting ? [] : next,
    list: siting ? [{ label: 'Lit tiles', rows: siteRows, empty: 'None now.' }] : [
      { label: 'Leaning clans', rows: leaningRows(ctx, c.id), empty: `No clan leans towards ${c.name} yet.` },
      { label: `Units (${units.length})`, rows: unitRows, empty: 'No units.' },
    ],
    reasons: reasonsOf(ctx, c.id),
    buttons,
    hint,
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
