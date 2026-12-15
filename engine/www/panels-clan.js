// A clan's panel prose: whose it is and why, who lives and stands on its home, and the clans leaning to a
// civ. `panels.js` and `panels-land.js` read these; the owner is always the clan's own `civ`, never the
// tile's. "Yours" is only the led civ.

import { civName, f2 } from './panels.js';

/** The civs with a camp of living people on `tile`, each with its camps' people, in civ order. */
export function armiesOn(ctx, tile) {
  const by = new Map();
  for (const u of Object.values(ctx.v.units)) {
    if (u.kind !== 'camp' || u.tile !== tile || !(u.people > 0)) continue;
    if (ctx.v.civs[u.civ]?.fallen) continue;
    by.set(u.civ, (by.get(u.civ) ?? 0) + u.people);
  }
  return [...by.entries()].sort(([a], [b]) => a - b).map(([civ, people]) => ({ civ, people }));
}

/** A civ's possessive for a sentence: "your" for the led civ, else "Name's". */
export const ownWord = (ctx, civ) => (civ === ctx.v.player ? 'your' : `${civName(ctx, civ)}’s`);

/** The clan's owner in a word or two: its own civ (marking the led one), or unaligned and who freed it. */
export function ownerWords(ctx, k) {
  if (k.civ != null) return k.civ === ctx.v.player ? `yours (${civName(ctx, k.civ)})` : civName(ctx, k.civ);
  return k.freed_by != null ? `unaligned, freed by ${ownWord(ctx, k.freed_by)} army` : 'unaligned';
}

/** Why clan `k` is `civ`'s, or of no civ: whose army stood on its home, or whom it leans to. */
export function whose(ctx, k, civ) {
  if (!civ) {
    const by = k.freed_by;
    const freed =
      by == null
        ? ''
        : by === ctx.v.player
          ? 'Your army freed it this turn: it is yours if your army stays alone on its home another turn. '
          : `${civName(ctx, by)}’s army freed it this turn: staying alone on its home another turn wins it for ${civName(ctx, by)}. `;
    return `${freed}Unaligned: it joins the civ it leans to most, or the civ whose army alone stays on its home`;
  }
  if (civ.clan === k.id) return `${civ.name}’s own clan`;
  return `It stays ${civ.name}’s until a rival’s army stands alone on its home (it is freed, then won a turn after), or it leans to a rival, or ${civ.name} falls`;
}

/** The clans living on `tile`, each with its owner and people: rows that select their clan. */
export function residentRows(ctx, tile, except = null) {
  return Object.values(ctx.v.clans)
    .filter((k) => k.home === tile && k.id !== except)
    .sort((a, b) => a.id - b.id)
    .map((k) => ({ select: { kind: 'clan', id: k.id }, label: `Clan ${k.id}`, text: `${ownerWords(ctx, k)} · ${f2(k.people)} people` }));
}

/** The armies standing on `tile`, as one number row: who, how many, and what that does to the clan `k`. */
export function homeRow(ctx, k) {
  const on = armiesOn(ctx, k.home);
  if (!on.length) return { label: 'On its home', value: 'no army', tip: 'No army stands on its home. An army that ends its turn alone there acts on every clan living there' };
  const who = on.map((a) => `${civName(ctx, a.civ)}’s army ${f2(a.people)}`).join(' and ');
  let tip;
  if (on.length > 1) tip = 'Armies of two civs stand here, so none acts on its clans';
  else if (on[0].civ === k.civ) tip = 'Its own civ’s army: nothing changes';
  else if (k.civ == null) tip = `${civName(ctx, on[0].civ)}’s army alone here wins it at this turn’s end`;
  else tip = `${civName(ctx, on[0].civ)}’s army alone here frees it at this turn’s end, and wins it a turn after`;
  return { label: 'On its home', value: who, tip };
}

/** The unaligned clans leaning towards civ `id`, strongest first, up to ten: rows that select their clan. */
export function leaningRows(ctx, id) {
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
