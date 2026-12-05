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
