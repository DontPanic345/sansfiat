// The tile tooltip of the play screen: what stands on the tile under the pointer, and what the selected unit's
// order, or an armed click, would do there. `makeTip(read)` takes the screen's state
// (`{v, sim, layout, model, view, ringShares, selected, ctx}`) and returns `{show(tile, x, y), hide()}`.

import { app } from '../app.js';
import { f2, hex, tileKind, marketOn, clanRole } from '../panels.js';
import { orderTip, routing } from './orders.js';

const $ = (id) => document.getElementById(id);

export function makeTip(read) {
  let tipTimer = null;
  let tipTile = -2;
  let tipAt = [0, 0];

  function hide() {
    clearTimeout(tipTimer);
    tipTimer = null;
    tipTile = -2;
    $('tip').hidden = true;
  }

  function show(i, x, y) {
    tipAt = [x, y];
    if (i < 0 || !read().v) {
      hide();
      return;
    }
    const tip = $('tip');
    if (!tip.hidden) {
      // Already up: follow the cursor and keep the text current.
      if (i !== tipTile) fillTip(i);
      placeTip();
      return;
    }
    if (i !== tipTile) {
      clearTimeout(tipTimer);
      tipTile = i;
      tipTimer = setTimeout(() => {
        fillTip(i);
        tip.hidden = false;
        placeTip();
      }, 350);
    }
  }

  /** What a held tile says of its clan: a home names the festival its clan walks to. */
  function clanTip(i, id) {
    const { v } = read();
    const c = v.clans[id];
    // Whose the clan is: a clan on a civ's land need not be that civ's.
    const whose = c.civ == null ? 'no civ’s' : c.civ === v.player ? 'yours' : `${v.civs[c.civ]?.name ?? '?'}’s`;
    if (c.home !== i) return `Clan ${id}'s territory${clanRole(c, i).includes('route') ? ', on its festival route' : ''}`;
    if (c.market == null) return `Clan ${id}'s home (${whose}), no festival in reach`;
    const here = c.routes.length === 0 || c.routes[0].path.length === 0;
    return `Clan ${id}'s home (${whose}), ${here ? `its festival ${c.market} is here` : `walks to festival ${c.market}`}`;
  }

  /** A worn tile's foods as shares, each with the cap it would have unworn. */
  function wearTip(i) {
    const { v } = read();
    const w = v.wear.find(([t]) => t === i);
    if (!w) return [];
    const [, worn, unworn] = w;
    return app.data.GOODS.flatMap((g, f) => {
      const pct = Math.round(100 * worn[f]);
      return pct > 0 ? [`${g} worn ${pct}%, unworn cap ${f2(unworn[f])}`] : [];
    });
  }

  const isHearth = (i) => {
    const { v, layout } = read();
    const tame = v.tame.find(([t]) => t === i);
    return layout.wild_grain[i] > 0 && tame && tame[1] >= app.data.RULES.tame_turns;
  };

  function fillTip(i) {
    const { TERRAIN } = app.data;
    const { v, sim, layout, model, view, ringShares, selected, ctx } = read();
    tipTile = i;
    const h = view.clanAt(i);
    // The tile's (q, r), as refusals, the feed and the reach line name tiles.
    const lines = [`<b>${tileKind(ctx, i)}</b> (${hex(ctx, i)})`];
    if (layout.terrain[i] !== 0 && TERRAIN[layout.terrain[i]].land) {
      lines.push(h ? clanTip(i, h) : 'Held by nobody');
      for (const u of model.holders(i)) lines.push(`Held by ${v.civs[u.civ]?.name ?? '?'}'s army`);
      if (ringShares?.size) {
        const share = ringShares.get(i);
        lines.push(share !== undefined && share < 1 ? `Ring: its line takes ${Math.round(100 * share)}% of an army's days here` : "Past the ring: its line can't feed an army here");
      }
      lines.push(`Fertility ${f2(layout.fertility[i])}`);
      if (layout.source?.[i]) lines.push(`Source of ${layout.source[i]}`);
      lines.push(...wearTip(i));
    }
    const civ = sim.tile_civ(i);
    if (civ >= 0 && v.civs[civ]) {
      const c = v.civs[civ];
      const name = `<i class="sw" style="background:${c.color}"></i>${c.name}`;
      lines.push(c.capital === i ? `${name}'s capital` : `${name}'s land`);
    }
    const here = Object.values(v.units).filter((u) => u.tile === i);
    if (here.length) {
      const names = here.map((u) => `${v.civs[u.civ]?.name ?? '?'} ${u.kind} ${u.id}${u.hungry ? ' (hungry)' : ''}`);
      lines.push(names.slice(0, 4).join('<br>') + (names.length > 4 ? `<br>and ${names.length - 4} more` : ''));
    }
    const m = marketOn(ctx, i);
    if (m) lines.push(`Market ${m.id}${v.end && v.end.centres.includes(m.id) ? ' (centre)' : ''}`);
    const town = v.towns?.find((t) => t.tile === i);
    if (town) lines.push(`Town: ${town.clans.length} clans at the festival`);
    if (isHearth(i)) lines.push('Hearth');
    const u = selected && selected.kind === 'unit' ? v.units[selected.id] : null;
    lines.push(...orderTip(sim, u, i, v));
    if (routing.arm === 'signpost') {
      const post = JSON.parse(sim.signpost(i));
      lines.push(post.error ? `No signpost here: ${post.error}` : `Signpost here: would feed a daughter ${Math.round(100 * Math.min(post.worth, 1))}% of her need`);
    }
    $('tip').innerHTML = lines.join('<br>');
  }

  function placeTip() {
    const tip = $('tip');
    const [x, y] = tipAt;
    const w = tip.offsetWidth, h = tip.offsetHeight;
    let left = x + 16, top = y + 16;
    if (left + w > window.innerWidth - 4) left = x - w - 12;
    if (top + h > window.innerHeight - 4) top = y - h - 12;
    tip.style.left = `${Math.max(4, left)}px`;
    tip.style.top = `${Math.max(4, top)}px`;
  }

  return { show, hide };
}
