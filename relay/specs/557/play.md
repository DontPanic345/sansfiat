# #557 play: medium 9, civ 3 (Gold), one seed

Judge file: `play/medium-9.judge.txt`. Game: `play/medium-9.json`, lines `play/medium-9.lines.jsonl`.

## medium 9

**Standing** at +109: Gold 15.8% (rank 1) in the played game; 4.1% (rank 3) with every civ on the AI;
3.4% (rank 3) as the idle led civ. Started 5.1% at the pick (rank 2); rank 1 from +50. 34 clans changed hands
against 6 in the control.

Played by chaining 2–3-warrior armies from the capital onto clans one step apart (clans 198, 215, 234, 746, 197,
186, 208, 214, 600, 785, 221, 799...), 19+ clans joined by +47. Gift 2–3 a turn; land claim never touched.

### Findings

**no choice / reason / no result / idle** (judge kinds):
- **idle**, turns 369–403: the last armies stood at the capital with no clan listed in reach (`army 931`: no target in the
  `move` list beyond 7 home tiles); 88 of 109 turns had no order, longest run 33. Nothing in the view called for a
  decision, so the game gave nothing to decide.
- **no result**, turns 294–316: `setGift` 3 reached 0–2 clans for most turns ("reaches no clan at your market"); clans joined
  by army win, not gift. The gift shows no result on Standing.
- **no result**, turns 363–373: `route` for scout 595 (to 525, to 607) built a route (1.0 day) and the scout stayed at the
  capital; no clan, levy or view line changed.
- **no choice**, turns 305–360: every raise was followed by the one listed march target; each army chained the one-step
  clan the view named.
- **reason**, turn 299–316: raise orders are listed as legal but turn 316 `raise 4` refused: "the store can't fill their packs"
  (repeats an open idea; omitted from result.json).

Armies shrink while cut off: 596 (2→1→gone by 305), 653 (gone by 316), 749 (3→1, disbanded 357) with pack 0.0, hungry
0–3 turns, line "cut off". Repeats the open idea on armies starving silently; omitted.

### Page and the art (the piece's question)

`node engine/www/play/all.mjs`: 15 of 15 scripts pass. Medium 9 and small 2 views at play zoom, `k=18`, branch build, in
`play/shots/`: `medium9-gold-1510` (Red capital in forest, Gold stack arriving), `medium9-gold-566` (Gold capital on plains,
stack `2.0 3.0`), `medium9-red-1510`, `medium9-red-566`, `small2-gold-forest`. In the two I read (gold-1510, gold-566) the
figures read as small clan-coloured camps on grass and forest, with the Red rim and Gold ring separate from each other,
and the stack numbers legible. At this crop the cloth swatches are a few pixels, so colour is the identifier, not pose.

### Findings for result.json

None new: the starve-in-march and empty-store raise lines repeat open ideas. No fix: nothing in the art broke a Decided line.
