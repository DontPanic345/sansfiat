# #557 Art from Codex

## What it delivers

Codex generates the first sheet in the art track, for the army (`camp` in the atlas)
and the scout. On the CI runner Codex draws one sheet, critiques the cut sprites on the page,
and revises the same sheet as needed. The accepted PNG lives at
`docs/proposals/map-art/units.png`. `engine/www/assets/sources.js` names its regions and
`draw-atlas.mjs` builds the runtime atlas in `engine/www/assets/` from checked-in pixels.
The art track uses normal Relay builds, play, review and a PR while the next game piece waits.

The roadmap's M11 line and §4 put generated art on a track alongside the milestones.
The opening and §7 of `docs/process.md` describe the workflow, with the atlas manifest and
the Boon Year study as the art brief. The sound commission and its manifest stay in the plan.
`docs/art/LICENSES.md` records provenance and the terms for the new art.

## Shape and why

Easel and Canvas. The spec's file-return probe establishes that the runner can draw.
Build-1 makes the critique repeatable and documents the track. Build-2 runs the
draw, cut, critique and revise loop inside its Codex session and owns how the new figures read.
The canvas can fix the comparison or the capture setup if real-map evidence exposes a fault.

## Settled here

- [The runner probe](probe.md) produces [a PNG](image-probe.png) from `codex exec` with
  the built-in tool. The image decodes and shows the requested cup. The build uses that
  same generation route, with the Boon Year study as reference.
- The probe's file is RGB with an opaque pale ground. The tool may not return alpha, so
  the build asks for a transparent sheet and, when the file comes back opaque, asks for
  one flat background colour far from the earth palette and the civ colours (a pure
  magenta, say), then mattes it. The committed `units.png` is the matted RGBA; the raw
  generation and the matte script sit under `relay/specs/557/`, and the cut reads only
  the committed RGBA. A pale or green ground is not keyed: a pale one leaves a halo on
  forest and a green one a fringe on grass. Spec-review could not re-probe this, as
  Codex is not signed in on a Claude runner.
- The study's walkers have simple wraps, bundles, baskets and sandals in ochre, clay red
  and undyed cloth. Its woven containers, clay vessels and wooden tools fit the first
  agricultural societies of `docs/design/vision.md`. Use the silhouettes, earth pigments
  and broad cloth shapes. Read ambiguous materials in the study, such as the hearth pot,
  through that era. Reference the study's colours and clothing when inventing the army,
  whose weapon the study does not establish.
- The live atlas contract is four existing keys, `unit.camp`, `unit.camp.mask`,
  `unit.scout` and `unit.scout.mask`. Each is 96 × 96 with the feet anchored at (48, 92).
  The mask has the same anchor and geometry as the figure. The runtime already shades
  the mask by civ and draws the civ rim, the selected and hungry outlines, the stack
  number and the archer's bow. The new sheet uses these paths and their current scale.
- `sources.js` supplies the cut, scale, ground point and cloth for each unit. Cut both
  masks from their figure's cloth using the existing greyscale op. The atlas preserves
  every key, rectangle and anchor. All non-unit entries and pixels match the control.
  The place flag and any other callers of `actors.png` keep that source.

## Decisions

- Design says the page draws to cells the paid art will fill (`docs/design/page.md` §6).
  #557 puts Codex-generated art into those same cells and records the track in the roadmap
  and process. The review records the decision in the page's Decided ledger.
- The army reads as a broad, upright figure with a round hide or wicker shield and a
  wooden spear with a stone point. The scout reads as a striding figure with a broad
  carried pack and a walking staff. Use simple woven or hide clothing, wood, plant fibre,
  stone and leather. Keep clan colour in cloth, such as a wrap, a sash, a pennant on the spear or staff,
  or a shield face of dyed hide or cloth. Keep skin, wood, stone and bare wicker out of
  the tint mask. Avoid metal armour, steel weapons, uniforms and elaborate heraldry.
- The units take nothing from `actors.png`. #443's camp and scout carry the study's flag
  as an `over` cut from `actor.flag`; the new cells drop it, and any banner the figures
  carry is drawn on the generated sheet. `actor.camp`, `actor.scout` and `actor.flag`
  leave `sources.js` once nothing cuts them; `place.flag` and `FLAG_CLOTH`, which the
  capital uses, stay.
- The cloth has to be broad. Spec-review measured #443's masks in the 96 × 96 cell: the
  camp's cloth is 1398 pixels (shield face 789, flag 97, tunic 512) and the scout's 1071
  (flag 200). On the page at `k=18` those give 136–138 and 113–128 tinted pixels, about one
  for every 9–10 in the cell. A mask under about 1000 cloth pixels in the cell will miss
  the 100-pixel bar; a tunic alone, like #443's camp without its shield and flag, gives
  about 50.
- The loop allows three generated images, the first generation and up to two edits. An
  image revision uses the preceding sheet as its edit target. Fix the failed measure
  and preserve passing details. Cut, matte and mask-recipe fixes on the same image do
  not use a round: they are deterministic and cost seconds. Stop at the first full pass. At the cap, record what fails and stop the build
  with a blocker and evidence. Ship only art that passes the critique.
- Record CC0 1.0 Universal for rights Sans Fiat holds in the generated probe, the accepted
  unit sheet and the four unit cells cut from it. Name the generator, reference and paths.
  List the four regions explicitly because the atlas also contains earlier work.
  [CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/)

## Scores and control

The piece asks no question in Standing, Doubt, Decisions or Motion. It introduces no
order, rule, simulation change or save change. Health is checked by matching digests in
the paired page views and by the engine checks. A judge sweep serves no tuning decision.
The art control is the #443 unit art on the piece's base from main
(`61af582c4f0accd0bb96d8c144a270b3e7f99747`). Prepare main and branch with the same
capture setup. Match seed, lead, orders, turn, viewport, device scale, pan and zoom
within each pair. Save the camera and digest with each image. An image alone cannot
prove its scene matches.

## Left unsettled

Build-2 holds the exact sheet, crop scales and margins, cloth polygons and shading,
alpha cleanup, and how the figures read on the rendered map. It records each candidate’s
four measures and era check in `relay/specs/557/critique.md`.
Build-1 owns only the settled comparison and delivery steps. Independent Sonnet play
and Opus review judge the final page.

## Critique

| Measure | Pass |
|---|---|
| Cell and anchor | Both source figures fit without cropping limbs or gear. Their ground points map to (48, 92). Report the bounds of positive alpha and the projected foot point. Every cell has at least one transparent pixel of clearance at each edge. Figure and mask occupy the same cell geometry. Masks have greyscale colour, cover visible cloth and have zero alpha wherever their figure has zero alpha. |
| Clean alpha | The sheet and cut figures have fully transparent ground. Inspect edges on black and pale backgrounds at enlargement, then on grass and forest at play zoom. There is no matte, shadow plane, fringe or loose speck. Interior holes between limbs or gear remain open where the pose calls for them. |
| Silhouette | At laptop play zoom (`k=18`), identify the camp and scout by pose and carried shape with colour, rim and labels removed in a size-matched preview. Then identify both in live map captures, including a stack. Feet meet the tile and numbers and outlines still read. |
| Clan colour | Reuse the page's `unitProbe()` and #443's thresholds in `shots.mjs`. At `k=18` the tint has at least 100 pixels and its nearest civ colour is the owning civ's. The probe samples the cloth without the rim. In paired grass and forest captures at the same zoom, a viewer can distinguish led and foreign civs from their colours. Run the existing close and far unit probes as regression checks. |

The era check records clothing, carried tools and weapons, and compares the reference and
each candidate to the vision. By the final round the two figures read with the Boon Year's
simple forms and earth pigments, and each has a clear swatch of its civ's cloth on the map.

## Real-map proof and play

Use the verified laptop `k=18` scenes in [control.md](control.md). Medium 9 shows a
led stack on each terrain by leading Red in forest at tile 1510 and Gold on plains
at tile 566. The opposite camera in each game gives the foreign view. Small 2 adds
Gold's foreign scout in forest so the forest comparison has both Red and Gold cloth.
For plains include Blue from tile 40 with Gold from tile 566. Use the same setup on
both sides. Retune the existing capture recipes and add the needed rows in
`engine/www/shots-views.mjs`. Repair the stale selection in `small2-camps-selected`
using the live stack on tile 475. The built lineup supplements the real-map captures
for inspecting both silhouettes and all civ colours.

Sonnet plays medium 9, the primary retro map, where a raised army can share a tile
with the scout and the grass and forest views exercise colour. Capture the final page
at play zoom on both terrains, looking at friendly and foreign figures, the stack and
its numbers. Record under `relay/specs/557/play.md` and `relay/specs/557/play/`. The standard
play report uses its own led game and AI control. The art comparison uses the matched
main and branch cameras above.

## Review

Read the probe, the sheet, its prompts and critique, paired captures, and independent play.
Use the page on medium 9 for one fresh comparable view of each terrain at `k=18`. Verify
the silhouettes, cloth colours, feet, alpha and stack indicators by eye. Check the accepted
round's pixel and era evidence. Check the non-unit atlas comparison, two byte-identical
builds and the canvas's `engine/check.sh` result. If review changes engine files, run that
check on the changed tree. Record review evidence in `relay/specs/557/review.md` and any
new captures in `relay/specs/557/review/`. The PR opens `Closes #557` and links the probe,
critique and comparison. The retro can read rounds, elapsed generation and critique time,
and the page verdict in `critique.md`.

## Ideas taken

None of the listed ideas concerns the art track or unit art. They stay with their
gameplay systems.

## Spec-review

Spec-review checked the plan against the atlas code and the page on main:

- `shots.mjs --units` on main passes every unit view up to `small2-camps-selected`, then
  exits 1 with "no unit to select" at tile 257, as `control.md` says. The whole run takes
  about a minute, so paired captures on main and the branch cost the canvas little.
- The cloth counts under Decisions come from cutting #443's masks with and without the
  flag and shield. They turned the old rule that kept shield faces out of the tint into
  the broad-cloth rule: without the shield and flag the camp would miss the tint bar.
- The probe's PNG is RGB, so the matte fallback is settled here rather than found by a
  failed round. Codex isn't signed in on the spec-review runner, so whether the tool
  returns alpha stays for the canvas's first generation.
- The canvas rounds now count generated images only; recipe fixes are free.
- `relay/vendors/codex.mjs` runs a step named in Codex's own names as it is, so
  build-2's `astra` `medium` with `hold: only` reaches `gpt-6.2-astra` at medium.
- `relay/specs/443/proto/compare-main.mjs` already compares every key by its own
  rectangle with the four unit keys set apart; build-1 generalises it to two directories.
