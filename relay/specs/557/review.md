# #557 review

## What I checked

- **The diff, cold.** `sources.js` cuts `unit.camp` and `unit.scout` from `docs/proposals/map-art/units.png` by named
  regions; both masks come from the figure's cloth through `dye` and the existing `grey` op. `actor.camp`, `actor.scout`,
  `actor.flag` and the flag overs are gone; `place.flag`, `FLAG_CLOTH` and the `actors` file stay for the capital.
  `draw-atlas.mjs`'s self-check points at `unit.camp`. `shots.mjs --units` now writes a scene record (camera, digest,
  turn, viewport, DPR, drawn units) beside each PNG. No engine core or CLI file changed.
- **The sheet.** 1774 × 887 RGBA on clear ground, two figures: a bearded spearman with a stone-pointed wooden spear and
  a cloth-faced wicker shield; a striding porter with a rolled woven bundle, a wooden staff and a dyed mantle. Frayed plant-fibre
  tunics and lashed sandals; no metal, armour or uniform. It fits the vision's first agriculture. It is more painterly
  and detailed than the study, but at play size only the silhouette and the cloth survive, which is what counts.
  The faint low-alpha fringe in the source is removed by the cut's `floor: 96`; the cut cells show no halo.
- **Reproduction.** `engine/build-web.sh` then `node engine/www/shots.mjs --units /tmp/rev` on this tree: every unit
  view passes its tint bar and nearest-civ check, and all nine candidate PNGs in `shots/candidate/` came back
  byte-identical, with the same digests and cameras.
- **Fresh views by eye** (not in the build's set): medium 8's play view (plains, hills, desert), medium 9's
  `units-play`, small 2's `camps-play` at `k=18`, and the lineup at `k=35`. [fresh-crops.png](review/fresh-crops.png),
  [lineup-close.png](review/lineup-close.png). Close in, the army's round shield and upright spear and the scout's
  bent stride under the pack tell apart at a glance, edges are clean on grass and forest, feet sit on the tile and the
  stack numbers read. At `k=18` the figures are about 26 px tall: the cloth colour is the main identifier and the round shield
  still shows, as the play note also says. The selected and hungry outlines draw round the new figures.
- **Atlas.** compare-atlas.mjs, two identical builds and `--check` are in critique.md; I re-ran only
  `draw-atlas.mjs --check`: 158 cut cells match their sources, 168 cells match the layout.
- **engine/check.sh.** Build-2's run timed out in the last suite, which then passed on its own. CI runs it whole on this
  push, and that run is the result I rely on.

## Fixed here

- `roadmap.md` §4: the units row said "Piece 557, now", which goes stale on merge; it now says "Piece 557".
- Ledger: `page.md` Decided 8, the Codex art track in place of a paid set.

## Left

- `medium9-stack-close` (#443's view at tile 547, `k=35`) has no unit on screen at turn 297, on main's simulation too.
  That's a stale capture recipe, not this piece's art: a line in notes.md.
