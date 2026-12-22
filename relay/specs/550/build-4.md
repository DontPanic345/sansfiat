# #550 build-4 (ford): herds on the page

A civ's clan on grass keeps a herd: the animals in its store (`core/src/herds.rs`, `spec.md` items 5 to
12). You show it. Keep the engine's rules as they are.

## The view (`web/src/lib.rs`)

- A clan's row gains `herd`: `{animals, carries, took}` (its `stock()`, its land's K, `harvest[ANIMALS]`), or null with no herding share.
- `layout()` gains `graze`, a column: `herds::graze` a tile.
- `living` gains `herding`: the people of herders that aren't settled, taken out of `gathering`
  (`settling.rs`' `Living`), so the parts still add up. `rules()` gains `herd: {herder}`.

## The map: `www/map/layers/herds.js`

- For each clan with a herd, small animals stand on its grass: one mark for every 3 animals, at least 1 and at
  most 8, dealt round its territory tiles with `graze` above 0 in tile order, home last.
- A mark is a side-on beast: a body about 0.3 of a tile wide, a head and four short legs, in dark brown with a
  pale edge so it reads on grass and hills, and never under 7 css px wide. Up to three stand on a tile, in its lower half at
  fixed places from the tile's index, clear of the tents.
- Draw it with canvas strokes, as `fields.js`'s fallback draws furrows. It joins `LAYERS` in `view.js` after
  the territories and under the clans, with a toggle in the View menu and a line in `legend.js`.
- It redraws when the turn changes and pans like the rest (`www/play/pan.mjs` checks).

Look at it yourself, on medium 9 at +40 at the laptop's default zoom, and fix what doesn't read. A herd is
told from a tent and from a field without zooming.

## The panels

`panels.js` is 598 lines: the clan's shape moves to a new `www/panels-clan.js` first, then gains:

- a **Herd** row, `13.9 animals · land carries 27.8`, with a tip: the animals taken into the harvest last turn, that a herd
  breeds toward what its days and grass carry, and that a clan keeps half and eats what grows past it;
- "Keeps a herd" in its doing line, and `herding` in Lives by, for a herder;
- the breeding stock out of its Store row's food.

The civ's Living row gains `herding N`; a tile's kind line labels grazing capacity as room for animals. Empty grass has capacity even when no herd stands there.

## The text view (`cli/src/view.rs`, 618 lines)

A clan's line gains `, herd 13.9 animals of 27.8` beside its fields, and the living line `herding`. `view.rs`
is over 600: `fields_text` moves with the new `herd_text` to a new `cli/src/view_clans.rs`.

## `www/play/herds.mjs`

As `fields.mjs` does, on a stage (a civ's clan on plains, no field ground): play until its panel has a Herd
row; the count changes over turns and equals `game.inspect`'s; the feed's `clanHerding` line selects the clan; the
layer draws on its land and View → Herds turns it off and back on, with the stock count unchanged; the Living row's parts add up. It joins `all.mjs`; `check.mjs` knows the new columns.

## Done

- `engine/check.sh` passes.
- On medium 9, watched (`live.mjs start "?size=medium&seed=9&run=1"`, the pick is turn 294), follow one
  herding clan of civ 590 or 592 (the probe's was 566, home tile 568) at +10, +20 and +30: screenshots and
  the Herd row's count at each in `relay/specs/550/page/`, with one shot of a herder and a farmer selected.

**Yours from `checks.md`:**

- Goal: A civ on grass has a second way to feed itself: its clans keep herds. A herd is a store that walks and breeds. Animals graze the clan's land, breed by what it carries, and are eaten or traded, and herding clans hold wide, thin land. It is rebuilt on main, on C's jobs table, from #342's spec and probe (on branch `relay/342`, `relay/specs/342/`).
- AC1: "On the page, a clan on grass herds: the map draws its herd, the clan panel counts its animals, and the count changes across turns."
- AC2, on the page: "On the page and in a stage test, a herding clan holds land to a wider radius than a farming clan."
- D6: "The page draws herds, and the clan panel counts them."

Commit as `#550 build-4: herds on the page`.

Use spec-review.md for the real-map turn pairs. Compare the panel at its displayed precision. Save screenshots of the same viewport with the layer on, off and restored.
