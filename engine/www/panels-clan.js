// A clan's panel (spec item 16, Clan): whose it is (its own civ, wherever its home is, or unaligned), which
// army stands on its home and what one more end does, and the clans that share the home. Nothing to order, so
// no buttons. `panels.js` reads it through `describe`.

import { civName, f1, f2, foodOf, heldGoods, hex, plural, reasonsOf, shareWords, sum } from './panels.js';
import { wareRows } from './panels-goods.js';

/** Whose a clan is, in a row: `yours` (only the led civ's), `Blue’s`, `unaligned`, or `unaligned, freed by Red`. */
export function clanOwner(ctx, k) {
  if (k.civ != null) return k.civ === ctx.v.player ? 'yours' : `${civName(ctx, k.civ)}’s`;
  return k.freedBy != null ? `unaligned, freed by ${civName(ctx, k.freedBy)}` : 'unaligned';
}

/** A clan as a list row that selects it: its people and whose it is. */
export const clanRow = (ctx, k) => ({ select: { kind: 'clan', id: k.id }, label: `Clan ${k.id}`, text: `${f2(k.people)} people · ${clanOwner(ctx, k)}` });

/** The Civ row: the clan's civ (`Yours` only for the led civ) or `Unaligned`, with who freed it. */
function civName_(ctx, k, civ) {
  if (civ) return civ.id === ctx.v.player ? `${civ.name} (yours)` : civ.name;
  return 'Unaligned';
}

/** What a freed clan's next end does, for the Next end row: the freeing civ wins it by staying alone on its home. */
function nextEnd(ctx, k) {
  if (k.civ != null || k.freedBy == null) return null;
  const you = k.freedBy === ctx.v.player;
  const by = civName(ctx, k.freedBy);
  return { value: `${you ? 'You win' : `${by} wins`} it if ${you ? 'your' : 'its'} army stays alone on its home another turn`, tip: `Freed by ${by}’s army, alone on its home this turn. One more end with that army alone there makes the clan ${you ? 'yours' : `${by}’s`}; if it leaves, the clan stays unaligned and may lean or be won by any civ later` };
}

/** The armies standing on tile `home` now, a camp with people, of a civ still standing. */
function armiesOn(ctx, home) {
  return Object.values(ctx.v.units)
    .filter((u) => u.kind === 'camp' && u.tile === home && u.people > 1e-9 && !ctx.v.civs[u.civ]?.fallen)
    .sort((a, b) => a.id - b.id);
}

/** The clans that share this clan's home, as rows that select them: each one's civ or unaligned beside its people. */
function coResidents(ctx, k) {
  return Object.values(ctx.v.clans)
    .filter((o) => o.home === k.home && o.id !== k.id)
    .sort((a, b) => a.id - b.id)
    .map((o) => clanRow(ctx, o));
}

/** What the armies on a clan's home do to it at the end of the turn: `short` for the row, `tip` in full. One civ
 *  alone acts (a free clan joins it, a rival’s is freed, its own stays); none, or two civs, change nothing. */
function occupation(ctx, k, armies) {
  const civs = [...new Set(armies.map((u) => u.civ))];
  if (civs.length === 0) return { short: 'No army', tip: 'No army stands on its home: nothing changes it at the end of the turn (its leaning still can)' };
  if (civs.length > 1) {
    const who = civs.map((c) => civName(ctx, c)).join(' and ');
    return { short: 'Contested', tip: `Armies of ${who} stand on its home: while both stay, neither wins it` };
  }
  const [a] = civs;
  const you = a === ctx.v.player;
  const name = you ? 'Your' : `${civName(ctx, a)}’s`;
  if (k.civ === a) return { short: `${name} army`, tip: `${name} army stands alone on its home; the clan is already ${you ? 'yours' : `${civName(ctx, a)}’s`}` };
  if (k.civ == null && k.freedBy === a) {
    return { short: `${name} army, alone`, tip: `${name} army freed it and stands alone on its home: if it stays alone through the next end, the clan is ${you ? 'yours' : `${civName(ctx, a)}’s`}` };
  }
  if (k.civ == null) return { short: `${name} army, alone`, tip: `${name} army stands alone on its home: at the end of the turn the clan joins ${you ? 'you' : civName(ctx, a)}` };
  return { short: `${name} army, alone`, tip: `${name} army stands alone on the home of ${civName(ctx, k.civ)}’s clan: at the end of the turn it is freed, and one more end alone wins it` };
}

/** Why clan `k` is `civ`'s, or of no civ: an army alone on its home, or its leaning; its land does not decide it. */
function whose(ctx, k, civ) {
  if (!civ) {
    const by = k.freedBy != null ? ctx.v.civs[k.freedBy] : null;
    if (by) return `Freed by ${by.name}’s army, alone on its home this turn: it is ${by.name}’s if that army stays alone on its home another turn. Until then it can still lean to the civ it favours most`;
    return 'Unaligned: it joins the civ it leans to most, or the civ whose army stands alone on its home at the end of a turn';
  }
  if (civ.clan === k.id) return `${civ.name}’s own clan`;
  return `${civ.name}’s: it stays so until it leans to a rival, a rival’s army stands alone on its home (that frees it; one more end wins it), or ${civ.name} falls; its land does not decide it`;
}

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
  const works = farmer ? `Farms ${shareWords(k.fields)} of its days; ${now.charAt(0).toLowerCase()}${now.slice(1)}` : now;
  const doing = works;
  const armies = armiesOn(ctx, k.home);
  const here = coResidents(ctx, k);
  const leans = Object.entries(k.leaning)
    .sort(([, a], [, b]) => b - a)
    .map(([civ, x]) => `${civName(ctx, +civ)} ${Math.round((100 * x) / rules.join)}%`);
  const numbers = [
    { label: 'Civ', value: civName_(ctx, k, civ), tip: whose(ctx, k, civ) },
    ...(nextEnd(ctx, k) ? [{ label: 'Next end', ...nextEnd(ctx, k) }] : []),
    { label: 'On its home', value: occupation(ctx, k, armies).short, tip: occupation(ctx, k, armies).tip },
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
    list: [
      ...(armies.length ? [{ label: 'Armies on its home', rows: armies.map((u) => ({ select: { kind: 'unit', id: u.id }, label: `Army ${u.id}`, text: `${civName(ctx, u.civ)} · ${f2(u.people)} people` })) }] : []),
      ...(here.length ? [{ label: 'Also lives here', rows: here }] : []),
    ],
    reasons: reasonsOf(ctx, k.id),
    buttons: [],
  };
}


/** What stands and lives on tile `i`, as lines of words for a screen with no panel (the Tests screen): each army
 *  on it with its civ and people, and each clan living there with whose it is and what one more end does. */
export function homeReading(ctx, i) {
  const { v } = ctx;
  const lines = armiesOn(ctx, i).map((u) => `Army ${u.id}: ${civName(ctx, u.civ)}, ${f2(u.people)} people`);
  const scouts = Object.values(v.units).filter((u) => u.kind === 'scout' && u.tile === i);
  for (const u of scouts) lines.push(`Scout ${u.id}: ${civName(ctx, u.civ)}`);
  const armies = armiesOn(ctx, i);
  for (const k of Object.values(v.clans).filter((c) => c.home === i).sort((a, b) => a.id - b.id)) {
    const next = nextEnd(ctx, k);
    lines.push(`Clan ${k.id}: ${f2(k.people)} people, ${clanOwner(ctx, k)}; ${occupation(ctx, k, armies).short}${next ? `; ${next.value}` : ''}`);
  }
  return lines;
}
