# The atlas

`assets/` is the atlas, drawn by `draw-atlas.mjs` from `placeholders.js` and `sources.js`.

## Files

- `placeholders.js` (each cell's drawing, `layout()`), `sources.js` (the regions and the cells cut from them).
- `cut.mjs` (hex, fill and sprite regions; ops `mirror`, `ramp`, `grey`; keys `ground`, `bank`, `tree`, `tuft`, `actor`; a cell's `over` sprites and `cloth` polygons, `{ poly, where }` for a colour test; `grey` takes `lo`; a sprite's `floor`; derived fringes; `flat`).
- `png.mjs`.
- `draw-atlas.mjs`.

## Cells

- The wood cells are `tree.big.<v>` (80×100, anchor 40,95), `tree.small.<v>` (48×64, anchor 24,60) and `reed.<v>` (48×60, anchor 24,56): each one's ground point is its anchor.
- The actor study's `unit.<kind>` (96×96, anchor 48,92), `clan.<kind>` (112×96, anchor 56,90) and `place.<kind>` (176×128, anchor 88,118) cells: an owned one has a `.mask`, its cloth in grey, multiplied by the civ's colour.
