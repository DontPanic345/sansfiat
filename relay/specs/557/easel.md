# build-1 easel: the art track and its atlas comparison

Docs: `docs/roadmap.md` §4 and §4.1 hold the Codex art track beside the milestones, with the paid
unit and tile rows replaced; `docs/process.md` opens and §7 put art on that track, keep the sound
contract and name the Codex build's delivery; `docs/art/LICENSES.md` is new, with CC0 1.0 for the
probe, the unit sheet and its four cells. `docs/architecture.md`'s art row now says Codex art too.
Both manifests (`engine/www/assets/atlas.json`, `sounds.json`) and the study
(`docs/proposals/boon-year-art-study.png`) are linked from those docs.

## Comparison: `relay/specs/557/compare-atlas.mjs`

Usage, from the repo root: `node relay/specs/557/compare-atlas.mjs MAIN_DIR CANDIDATE_DIR`, where
each directory holds `atlas.json` and `atlas.png`. It fails on sheet dimensions, the key set, any
key's rectangle or anchor, the metadata or decoded RGBA pixels of a non-unit cell. The four unit
keys (`unit.camp`, `unit.camp.mask`, `unit.scout`, `unit.scout.mask`) may change `note`, `src`,
`flat` and pixels; their changed pixel counts are reported. Exit 0 passes, 1 fails, 2 is usage.

### 1. Self-comparison on the base atlas: passes

    node relay/specs/557/compare-atlas.mjs engine/www/assets engine/www/assets

```
sheet 1024x2544 on main, 1024x2544 on candidate
keys 168 on main, 168 on candidate; rectangles or anchors changed 0
cells outside the unit set with changed metadata: 0; with changed pixels: 0
unit cells, changed pixels (allowed): unit.camp 0, unit.camp.mask 0, unit.scout 0, unit.scout.mask 0
PASS
```
Exit 0.

### 2. A local copy with one non-unit anchor altered: fails

    rm -rf /tmp/atlas-neg && mkdir -p /tmp/atlas-neg && cp engine/www/assets/atlas.png /tmp/atlas-neg/
    node -e "const fs=require('fs');const j=JSON.parse(fs.readFileSync('engine/www/assets/atlas.json','utf8'));j.cells['terrain.sea.0'].ax+=1;fs.writeFileSync('/tmp/atlas-neg/atlas.json',JSON.stringify(j,null,1))"
    node relay/specs/557/compare-atlas.mjs engine/www/assets /tmp/atlas-neg

```
FAIL (1):
  terrain.sea.0 anchor 64,74 -> 65,74
```
Exit 1.

### 3. Pixel and unit-allowed changes: a non-unit pixel fails, a unit change is reported

Flip one red bit in `terrain.sea.0`, flip the alpha of ten pixels in a row of `unit.camp`, and change
`unit.camp`'s `note` and `flat` in a copy in `/tmp/atlas-pix`. Made with `encode` from
`engine/www/assets/png.mjs`:

    node relay/specs/557/compare-atlas.mjs engine/www/assets /tmp/atlas-pix

```
sheet 1024x2544 on main, 1024x2544 on candidate
keys 168 on main, 168 on candidate; rectangles or anchors changed 0
cells outside the unit set with changed metadata: 0; with changed pixels: 1
unit cells, changed pixels (allowed): unit.camp 10, unit.camp.mask 0, unit.scout 0, unit.scout.mask 0
FAIL (1):
  terrain.sea.0 has 1 changed pixels
```
Exit 1. The unit change (note, flat, ten pixels) does not fail on its own; the one non-unit pixel does.

## Not run

`engine/check.sh` was not run: this build changes no engine files, and `engine/www/assets/png.mjs`
and the atlas are unchanged. The docs and the new script were checked by reading and by the three
runs above.
