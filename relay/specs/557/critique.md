# Unit sheet, round one

The built-in Codex image tool read `docs/proposals/boon-year-art-study.png` as a reference image. Generation took 32 seconds, ending at 10:53:01 UTC on 5 December 2026. The returned PNG is 1774 × 887, RGBA, SHA-256 `5627e6820c61e43ac1d2cd8909f8e8965c9801d9dfa1513569ffb2c1bc0635c6`. The file at `docs/proposals/map-art/units.png` is the original output. It needs no colour key or matte.

> Paint a new transparent sprite sheet with TWO full figures for the Sans Fiat hex map. Use the attached Boon Year study for its flat gouache planes, earthy clay, ochre, warm flax, charcoal hair, woven wraps and carried bundles. Isolated on clear ground, no shadow or base. Seen from three-quarter above like the market figures. Same scale, generous space between them and around all feet and gear. Left army: broad squat upright figure, a very large round wicker shield faced with dyed brick-red cloth held frontally, short sturdy wood spear with lashed stone tip. Right scout: forward-leaning wide stride, large packed bundle, plain wood staff, very broad brick-red woven mantle from shoulders to thighs with a billowing back, distinct from brown pack and skin. Each has a single big uninterrupted cloth area for recolouring. Compact bold silhouettes, gear close and fully visible. Simple shapes for 30px high display, no outline, text, grid or frames. First agriculture, no metal, boots, armour or later uniforms. True transparent background.

## Era and cut

The study's porters wear woven wraps and carry rolled bundles and baskets. The generated scout has the same lashed roll, a plain wooden staff and a dyed mantle over a light wrap. The army carries a cloth-faced wicker shield and a knapped stone point bound to a wood shaft. Both wear wrapped sandals. The visible materials and tools fit the vision's spread of agriculture and domestication.

The sprite cut drops source alpha below 96 to clear faint noise outside the paint. All limbs, both pairs of sandals, the top and butt of each shaft and the scout's flowing hem fit within the cells. Each figure has one connected component (eight neighbours). Bounds below use an exclusive right and bottom edge.

| 96 × 96 cell | Figure bounds | Mask bounds | Source ground → cell | Mask pixels, alpha > 0 | Mask pixels, alpha ≥ 128 |
|---|---|---|---|---:|---:|
| Army | (21,2)–(85,93) | (28,15)–(83,70) | (405,847) → (48,92) | 1646 | 1490 |
| Scout | (2,6)–(94,93) | (2,15)–(79,75) | (1274,832) → (48,92) | 2076 | 1893 |

Both masks use their figure's rectangle, scale and ground. Every mask pixel has equal RGB channels, and none exceeds the underlying figure alpha. The enlarged cuts on pale and dark fields show the shield face and red wraps in the army mask and the mantle in the scout mask. The shield bindings, staff, pack, flesh and sandals keep their colours. Both silhouettes have clear margins on all four edges. [Enlarged cuts and masks](shots/alpha.png)

At laptop play zoom the renderer draws each cell at 25.92 CSS px and samples the atlas at 26 px. The preview uses the page's scaled cell alpha at that size. The upright shield and vertical spear distinguish the army from the scout's sloping, pack-heavy back, separated feet and angled staff. [Silhouettes at play size](shots/silhouettes.png)

## Page verdict

Round one passes all four measures. Page critique finished at 10:58:51 UTC, 5 min 50 s after generation. One image, one cut recipe, zero edits. On grass and in forest the foot and staff edges meet the terrain cleanly. In a stack the scout's trailing hem and forward staff read beside the upright army's round face. The two people counts sit above their respective figures. In the Red and Gold led stacks the white hex and capital art make the view busier than the isolated silhouettes. The shield face and the scout's broad mantle still carry their colours. Blue and Gold separate on plains and Gold remains visible under the forest canopy. The selected Blue camp at 475 keeps its white outline. At turn 292 the hungry Gold camp at 285 has a red outer edge around its gold shield. [Paired focal crops at display size](shots/focal-pairs.png)

The control uses base `61af582c4f0accd0bb96d8c144a270b3e7f99747` with the corrected `shots-views.mjs` and `shots.mjs` copied in. Both pages use the same built WASM. For all 22 views the recipe, turn, digest, viewport, device scale, camera and drawn unit positions match. Run `node engine/www/shots.mjs --units DIR` after `engine/build-web.sh`. Each PNG has its own same-name JSON with those values and the cloth probe. The saved pairs include the eight real scenes below and the selected lineup. [Control captures](shots/control/) · [Candidate captures](shots/candidate/)

These are the focal cloth pixels at laptop 1280 × 800, DPR 1, k=18. Each arrow runs from base to candidate. All listed units are fully on screen and nearest their own civ by chromaticity. The probe excludes the civ rim.

| Scene | Lead and orders | Turn, digest | Cloth pixels by unit |
|---|---|---|---|
| medium9-red-1510 | Red, raise 3, camera 1510 | 297, `01a4a6509889c5d4` | Red forest scout 593 113→192, army 596 136→171 |
| medium9-red-566 | Red, raise 3, camera 566 | 297, `01a4a6509889c5d4` | Foreign Gold plains scout 595 113→192, army 603 136→171 |
| medium9-gold-1510 | Gold, raise 3, camera 1510 | 295, `74257c93020c58df` | Foreign Red forest scout 593 128→206 |
| medium9-gold-566 | Gold, raise 3, camera 566 | 295, `74257c93020c58df` | Gold plains scout 595 113→192, army 596 136→171 |
| medium9-gold-and-blue | Gold, raise 3, camera midway from 40 to 566 | 295, `74257c93020c58df` | Blue scout 594 128→207, army 603 138→174. Gold scout 595 128→209, army 596 138→174 |
| small2-gold-forest | Red, end 8 turns, camera 69 | 289, `62e7ba5c81dc85d4` | Foreign Gold forest scout 458 128→206 |
| small2-camps-selected | Red, end 8 turns, camera 475, select camp | 289, `62e7ba5c81dc85d4` | Blue selected army 466 124→155, Gold army 467 136→171 |
| small2-hungry | Red, end 11 turns, camera 285 | 292, `a17e17c60c1bf3ab` | Gold hungry army 467 138→172 |

The unchanged thresholds pass for every sampled unit. At k=18 the 53 readings span 155–227 (bar 100). At k=35 the 10 readings span 567–714 (bar 350). The 12 at k=6 span 92–116 and the six at k=5 span 79–104 (bar 40). Every reading is nearest its owner. One early candidate capture process ended on signal 15. A fresh complete run with the final recipes exited 0.

## Atlas checks

Two runs of `node engine/www/assets/draw-atlas.mjs` produce byte-identical JSON and PNG (`cmp` on both). SHA-256 for the JSON is `307ffcd981bf7fbe2a21249be304c4a2c40bbc52b9af9eb26abfa21f70a60cba` and for the PNG `0426e436e0ad2b68ba576ae6eed38d3d5ca182a96bc76aa91e335979d8852616`. The generator's `--check` reports 158 cut cells match their sources and 168 match the layout.

`node relay/specs/557/compare-atlas.mjs BASE/engine/www/assets engine/www/assets` passes. Both sheets are 1024 × 2544, with 168 matching keys, rectangles and anchors. All 164 non-unit entries and their pixels match. Changed pixel counts are 5258 for the army, 2273 for its mask, 6398 for the scout and 2690 for its mask. The four cells use only the two named regions from `units.png`.

`timeout 10m engine/check.sh` ran once in the foreground. The cold build passed fmt, clippy, Rust tests and their time bound, the web build, five native/WASM digest comparisons, page and map data checks, and the atlas check. The ten-minute limit expired in the final command, `node www/play/all.mjs` (exit 124 for the wrapper). Running that final command separately on the same tree exited 0. All 33 browser scripts passed, including `units.mjs` in 1.8 s. Every constituent check has a passing result.
