// A clan's owner in its panel: whose it is, said outright, and for a clan freed on the turn just
// completed, the civ whose army can win it by staying alone on its home another end.

const civName = (ctx, id) => ctx.v.civs[id]?.name ?? `civ ${id}`;

/** Why clan `k` is `civ`'s, or of no civ: the army on its home. */
export function whose(ctx, k, civ) {
  if (!civ) {
    if (k.freed_by != null) {
      const by = civName(ctx, k.freed_by);
      return `Unaligned: ${by}’s army freed it this turn. If ${by}’s army stays alone on its home another end, it wins the clan`;
    }
    return 'Unaligned: it joins the civ it leans to most, or the civ whose army stands alone on its home at the end of a turn';
  }
  if (civ.clan === k.id) return `${civ.name}’s own clan`;
  return `It is ${civ.name}’s until it leans to a rival, or a rival’s army stands alone on its home (one end frees it, the next wins it)`;
}

/** The Civ row: its owner by name (`yours` only for the led civ), or `Unaligned`, with who freed it. */
export function civRow(ctx, k, civ) {
  let value = 'Unaligned';
  if (civ) value = k.civ === ctx.v.player ? `${civ.name} (yours)` : civ.name;
  else if (k.freed_by != null) {
    const by = k.freed_by === ctx.v.player ? 'your' : `${civName(ctx, k.freed_by)}’s`;
    value = `Unaligned: freed by ${by} army; one more end alone on its home wins it`;
  }
  return { label: 'Civ', value, tip: whose(ctx, k, civ) };
}
