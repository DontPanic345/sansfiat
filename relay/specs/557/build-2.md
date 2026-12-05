# build-2: draw and critique the unit sheet

Draw one sheet with the Codex built-in image tool on the runner, using the
file-return route in `relay/specs/557/probe.md`. The brief for the art is
`engine/www/assets/atlas.json` and `docs/proposals/boon-year-art-study.png`.
Use the Boon Year study as a visual reference. Its earthy clay and ochre palette,
simple forms, woven wraps and carried bundles set the look. Check the study and
each candidate's clothing, tools and weapons against the time of first agriculture
and domestication in `docs/design/vision.md`. The first prompt asks for a transparent
sheet with two full figures at the map's angle, separated by clear ground and room
for their gear. The army is broad and upright with a hide or wicker round shield
and stone-tipped wooden spear. The scout strides with a pack and a wooden staff.
Give each a broad cloth shape for the civ's colour: a wrap or sash, a pennant on
the spear or staff, or the army's shield face as dyed hide or cloth. Keep the
figures and gear simple enough to read at the page's play zoom.

The cloth has to be broad enough to tint. #443's masks hold 1398 cloth pixels
(camp: shield face 789, flag 97, tunic 512) and 1071 (scout: flag 200) in the
96 × 96 cell, and give 136–138 and 113–128 tinted pixels at `k=18`: about one
on the page for every 9–10 in the cell. Count each new mask's cloth pixels as
soon as it is cut; under about 1000 it will miss the 100-pixel bar, so widen
the cloth in the prompt or the recipe before running the page.

Ask for a transparent sheet. The spec's probe came back RGB on an opaque pale
ground. If the file has no alpha, ask the next generation (or an edit) for one
flat background colour far from the earth palette and the civ colours, such as
pure magenta, and matte it with a small script under `relay/specs/557/`.
Commit the matted RGBA as `docs/proposals/map-art/units.png` and keep the raw
file beside the script; the cut reads only the committed RGBA. Don't key a
pale or green ground: one haloes on forest, the other fringes on grass. If the
tool cannot take the study as an input image, look at it yourself and carry
what it shows into the prompt words, and record which you did.

Cut the accepted RGBA sheet from `docs/proposals/map-art/units.png` through new
named regions in `engine/www/assets/sources.js`, reusing the cut and cloth ops.
Wire `unit.camp`, `unit.camp.mask`, `unit.scout`, `unit.scout.mask` to that sheet,
with no `over` from `actors.png`: #443's `CAMP_FLAG` and `SCOUT_FLAG` go, and any
banner is drawn on the sheet. Remove `actor.camp`, `actor.scout` and `actor.flag`
once nothing cuts them; keep `place.flag` and `FLAG_CLOTH`, which the capital uses.
Keep each cell 96 × 96 with ground at (48, 92), lined up with its greyscale cloth
mask. Tint cloth only. The current renderer provides the rim, outlines and stack
labels. Make no changes to the simulation, saves, orders, tiles, places or sound.
`draw-atlas.mjs` already cuts from named regions. Where its own self-check depends
on a superseded region, point it at a live region with the same invariant. The
runtime PNG and JSON in `engine/www/assets/` are generated files.

Run the loop in this Codex build. Start with one generation, cut it and critique
it on the actual atlas and page. For a failing crop or cloth cut, revise the
recipe. If the art needs to change, edit the previous sheet in the image tool.
Recheck all four measures after every revision and stop as soon as they pass.
The limit is three generated images: the first generation and up to two edits.
A matte, cut or mask-recipe fix on the same image is not a round.
At the limit, if a measure fails, record the failing results and stop with a
blocker. Keep any candidate evidence under the piece's evidence folder. Commit
and push evidence as you go. The runtime asset change goes in after a pass.
The canvas may correct the easel's comparison or capture setup if the real
maps expose a fault.

- Check the model for transparent ground, full gear and feet. Record the alpha
  bounds and projected foot point after cutting. Require at least one clear
  pixel at each cell edge, no cropping, equal figure and mask geometry, and a
  grey mask over cloth with no alpha off the figure.
- Inspect edges enlarged against pale and dark fields. At play zoom on grass
  and forest, require clear edges with no matte, fringe or loose pixels.
- At `k=18` compare silhouettes alone at the actual displayed size, then on
  the page. Recognise army and scout by shape. Check the feet, figures in a
  stack, the numbers and selection and hunger outlines.
- Use `shots.mjs --units` and the existing `unitProbe()` at the #443 tint
  thresholds (100 pixels at `k=18`, nearest own civ by chromaticity). The
  cloth probe leaves the rim out. Inspect led and foreign colours by eye on both
  grass and forest. Use medium 9 with Red raised and Gold raised, each with a
  camera on tile 1510 and on tile 566. The current-main records are in
  `relay/specs/557/control.md`. Include Blue and Gold on plains from tiles 40
  and 566, and Gold's foreign scout in forest on small 2, tile 69 after
  eight turns. Update the view recipes in `engine/www/shots-views.mjs` as needed.
  The old `small2-camps-selected` aborts because tile 257 is empty (spec-review
  reran `shots.mjs --units` on main: it exits 1 there, after about a minute). Select
  a camp on tile 475 in that view. Use the built lineup only as a supplement.

Capture against the piece's main base (`61af582c4f0accd0bb96d8c144a270b3e7f99747`),
where #443's unit art is the control. Match lead, orders, turn, seed, camera,
zoom, viewport and device scale. Copy the corrected capture recipes to the
control worktree for that run. Save matching digests and camera records
with the screenshot pairs. Rebuild via `node engine/www/assets/draw-atlas.mjs`
twice and compare both runtime files byte for byte. Run its `--check`.
Use the easel's `compare-atlas.mjs` on the base and final output. All non-unit
entries and pixels match, and all four unit keys cut from the new sheet.
Run `engine/check.sh` once on the final change, including the existing
`play/units.mjs` check.

Put prompts, accepted sheet identity, per-round era and critique results,
generation and critique times, hashes, check results, and scene recipes in
`relay/specs/557/critique.md`. Put the alpha and silhouette previews and
paired real-map captures with their scene records in `relay/specs/557/shots/`.
Name both paths in the handoff so Sonnet can play medium 9 and review can
repeat the page comparison. Commit and push.
