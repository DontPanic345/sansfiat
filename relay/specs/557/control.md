# #557 current-main control

Base `61af582c4f0accd0bb96d8c144a270b3e7f99747`, using `engine/build-web.sh`
and `engine/www/shots-setup.mjs` in Chrome. For each row call `setUp` with
`window: 'laptop', k: 18, on: 'at'`. Supply the size, seed, lead, raise and
camera below. Use actual turns and orders through the page. The quoted tinted
counts are from `game.map.unitProbe()` on the focal units. Each named focal
unit is fully inside the canvas and nearest its own civ colour.

| Name | Seed | Lead and setup | Camera tile | Turn and digest | Focal units and tinted pixels |
|---|---|---|---|---|---|
| `red-forest` | medium 9 | Red, raise 3 | 1510 | 297, `01a4a6509889c5d4` | Red led scout 593 (113) and camp 596 (136), forest |
| `red-plains` | medium 9 | Red, raise 3 | 566 | 297, `01a4a6509889c5d4` | Gold foreign scout 595 (113) and camp 603 (136), plains |
| `gold-forest` | medium 9 | Gold, raise 3 | 1510 | 295, `74257c93020c58df` | Red foreign scout 593 (128), forest |
| `gold-plains` | medium 9 | Gold, raise 3 | 566 | 295, `74257c93020c58df` | Gold led scout 595 (113) and camp 596 (136), plains |
| `gold-and-blue-plains` | medium 9 | Gold, raise 3 | between 40 and 566 | 295, `74257c93020c58df` | Gold led scout 595 (128) and camp 596 (138), Blue foreign scout 594 (128) and camp 603 (138), plains |
| `small2-gold-forest` | small 2 | Red, end eight turns | 69 | 289, `62e7ba5c81dc85d4` | Gold foreign scout 458 (128), forest |
| `small2-selected` | small 2 | Red, end eight turns, select a camp on tile 475 | 475 | 289, `62e7ba5c81dc85d4` | Blue foreign camp 466 (124), selected, and Gold foreign camp 467 (136), plains |

The camera centres are (21.650635094610966, −16.5) for tile 1510 and
(−6.06217782649107, 7.5) for tile 566. At the older medium 9 shots' camera
tiles, the focal ownership and terrain from #443 no longer describe the page.
Medium 8 at the pick has Red on plains, Blue on hills and Gold on desert.

`node engine/www/shots.mjs --units DIR` ran through the lineup and all preceding
views with each reported unit over the threshold and nearest its own civ.
It exited 1 at `small2-camps-selected` because its scripted selection is at tile
257, now empty of units at that turn. Selecting a camp at tile 475 succeeds
and marks Blue camp 466. Both camps on the tile are fed in that scene. The
canvas uses the corrected recipe on the control and branch.
