// Trading on the panels (#554): a clan's jobs by name, its route to a second market and what each turn's trip
// carried, and the rows of a festival's clearing. All of it is read from `Sim.inspect`, so it is the final
// allocation of the clearing, not the route's plan. A clan's `panels-clan.js` and a festival's
// `panels-land.js` import it.
import { f1, f2, heldGoods, hex, civName, sum } from './panels.js';

const JOBS = { gather: 'gathering', fields: 'fields', dig: 'digging', herd: 'herding', brew: 'brewing', trade: 'trading' };
const inspect = (ctx, id) => JSON.parse(ctx.sim.inspect(`#${id}`));
/** A basket in words, or 'nothing'. */
export const basket = (ctx, b) => heldGoods(ctx, b).join(', ') || 'nothing';
const bought = (net) => net.map((x) => Math.max(0, x));
const sold = (net) => net.map((x) => Math.max(0, -x));
/** What a row sold and bought, in words. */
export const dealWords = (ctx, net) => `sold ${basket(ctx, sold(net))} · bought ${basket(ctx, bought(net))}`;
/** What a row brought, kept, was worth and ended with, for its tooltip. */
const rowTip = (ctx, r) => {
  const after = r.brought.map((x, g) => x + r.net[g] + r.kept[g]);
  const worth = ctx.goods.map((g, f) => `${g} ${f2(r.worth[f])}`).join(', ');
  return `Brought ${basket(ctx, r.brought)}. Kept ${basket(ctx, r.kept)}. Holds after ${basket(ctx, after)}. A unit is worth to it: ${worth}`;
};
/** A share of days, never rounded up to a whole: only a trader reads 100%. */
const percent = (x, whole) => `${whole ? 100 : Math.min(99.9, Math.floor(1000 * x) / 10)}%`;

/** A clan's trade, for its panel: `{doing, numbers, list}`, each empty when it has none of it. */
export function clanTrade(ctx, k) {
  const seen = inspect(ctx, k.id);
  const t = k.trading;
  const numbers = [];
  const jobs = Object.entries(seen.worked).filter(([, d]) => d > 0.005);
  if (jobs.length) {
    numbers.push({ label: 'Days', value: jobs.map(([j, d]) => `${JOBS[j] ?? j} ${f1(d)}`).join(' · '), tip: 'The days each job took at its last harvest' });
  }
  const list = [];
  if (t) {
    const share = percent(seen.tradeShare, seen.trader);
    const cap = t.cost > 0 ? (t.days / t.cost) * t.load : 0;
    const visit = seen.rows.find((r) => r.role === 'visitor' && r.market === t.market);
    const unsold = t.offer.map((x, g) => Math.min(x, t.back[g]));
    if (seen.trader) numbers.push({ label: 'Trader', value: 'all its working days go to trading', tip: 'No job but the route got a day, and it made nothing' });
    numbers.push({
      label: 'Trades',
      value: `festival ${t.home} → ${t.market} · ${share} of its working days (${f1(t.days)} days)`,
      tip: `Its walkers go from its festival to the second market. ${t.path.length - 1} tiles, ${f1(t.cost)} days there and back`,
    });
    numbers.push({ label: 'Carries', value: `up to ${f2(cap)} weight each way`, tip: `${f2(cap > 0 ? cap / t.load : 0)} walkers, ${f2(t.load)} each` });
    numbers.push({ label: 'Offered', value: basket(ctx, t.offer), tip: 'The spare wares it took to the second market this turn' });
    numbers.push({ label: 'Brought back', value: basket(ctx, t.back), tip: `What its walkers carried home: what it bought and what did not sell (unsold ${basket(ctx, unsold)})` });
    if (visit) numbers.push({ label: 'Sale', value: dealWords(ctx, visit.net), tip: `At festival ${t.market}. ${rowTip(ctx, visit)}` });
    numbers.push({
      label: 'Net return',
      value: `${f2(t.realised)} food this turn${t.days > 0 ? `, ${f2(t.realised / t.days)} a day` : ''}${t.turns > 0 ? ` · ${f2(t.rate)} a day over its trips` : ''}`,
      tip: 'What it bought less what it sold, at its festival’s prices: wares carried home unsold count for nothing',
    });
    numbers.push({
      label: 'Share because',
      value: `${t.learned ? 'its returns' : 'the markets'} suggest ${f2(t.estimate)} food for these days`,
      tip: t.learned ? 'Read from what the route has brought' : `An estimate from the two markets: its own returns replace it after ${ctx.rules.trade_learn} trips`,
    });
    list.push({
      label: 'Trades between',
      rows: [t.home, t.market].map((m) => {
        const r = seen.rows.find((x) => x.market === m);
        return {
          select: { kind: 'festival', id: m },
          label: `Festival ${m}`,
          text: `${m === t.home ? 'its festival' : 'second market'}${r ? ` · ${dealWords(ctx, r.net)}` : ''}`,
          tip: r ? rowTip(ctx, r) : '',
        };
      }),
    });
  }
  const end = k.route_end;
  if (end) {
    const where = end.tile != null ? ` at (${hex(ctx, end.tile)})` : '';
    numbers.push(end.why === 'cut'
      ? { label: 'Last cut', value: `turn ${end.turn}${where} by ${civName(ctx, end.by)}’s land`, tip: `Its route from festival ${end.from} to ${end.to} was cut` }
      : { label: 'Last route', value: `ended turn ${end.turn}: ${ENDS[end.why]}`, tip: `From festival ${end.from} to ${end.to}` });
  }
  const doing = seen.trader ? `Trader: trades at festival ${t?.market ?? '?'}` : t && sum(t.offer) + sum(t.back) > 0 ? `trades at festival ${t.market}` : '';
  return { trader: seen.trader, doing, numbers, list };
}

const ENDS = {
  rivalHost: 'a rival holds its second market',
  marketGone: 'a market of the route is gone',
  changed: 'its festival or way changed',
  unprofitable: 'it no longer paid',
};

/** A festival's lists: each clan once with its role, what it sold and bought in the last clearing, and the
 *  others who posted a row. */
export function festivalRows(ctx, m) {
  const { v } = ctx;
  const rows = (inspect(ctx, m.id).cleared ?? []).flatMap((c) => c.rows);
  const of = new Map(rows.filter((r) => r.owner.clan != null).map((r) => [r.owner.clan, r]));
  const deal = (r) => (r ? ` · ${dealWords(ctx, r.net)}` : '');
  const row = (id, role, r) => ({
    select: { kind: 'clan', id },
    label: `Clan ${id}`,
    text: `${f2(v.clans[id]?.people ?? 0)} people · ${role}${deal(r)}`,
    tip: r ? rowTip(ctx, r) : '',
  });
  const home = m.clans.map((id) => {
    const t = v.clans[id]?.trading;
    return row(id, t ? `its festival, also trades at ${t.market}` : 'its festival', of.get(id));
  });
  const visitors = rows.filter((r) => r.from != null).map((r) => row(r.owner.clan, `trading from festival ${r.from}`, r));
  const others = rows.filter((r) => r.owner.clan == null).map((r) => {
    const unit = r.owner.unit != null;
    return {
      select: unit ? { kind: 'unit', id: r.owner.unit } : { kind: 'civ', civ: r.owner.civ },
      label: unit ? `Army ${r.owner.unit}` : `${civName(ctx, r.owner.civ)}’s store`,
      text: dealWords(ctx, r.net),
      tip: rowTip(ctx, r),
    };
  });
  return [
    { label: 'Clans going', rows: home },
    { label: 'Trading here', rows: visitors },
    { label: 'Also selling here', rows: others },
  ].filter((l) => l.rows.length);
}
