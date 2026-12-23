# Every lever, on each map (AC1)

`Ln` is the line of the map's `.live.jsonl`, which holds what the page showed; a PNG is `play/<map>-NAME.png`. Turns are the turn it was
first pulled; `×n` how often. "Tried" is a lever pulled once to see its result, with no other reason: the notes say so.

| Lever | small 61288, Gold | medium 9, Red | What the page showed |
|---|---|---|---|
| Raise… warriors, at the capital | t231 L12, ×13 | t294 L6, ×8 | The army's Attack, Defence and Pack rise, the store falls by the packs; the feed says it (`small-raise2`, `medium-raised`) |
| Raise… warriors, into an army | t237 L63 | t304 L68 | "raises more warriors for its army": the same army's row grows |
| Raise… archers | t254 L168, ×7 | t369 L355 | Archers in the army's row; "Making bows" for the turn |
| Raise… horsemen | t326 L546 | t345 L243, ×6 | "March two days' walk a turn"; the Reach row's turns halve |
| Raise… a scout | t312 L467 | not pulled: the civ had one | A scout on the capital, the store down 10 |
| Raise… at a settlement | no settlement to raise at | no settlement to raise at | **Unproved in play.** `raise.mjs`, `settle.mjs` stage it |
| Gift +1 | t250 L147, ×4 | not pulled: reaches no clan for 100 turns, the row says why and where | Gift row: what it gave and whom it reaches; clan 415 came from Red by it (t296 on) |
| Keep… | t250 L145 | not pulled: the store never held more than its armies ate | One order; the Gift row then says what is left to give |
| Claim | t249 L134, ×16 tiles | not pulled: no clan wanted land; 0 of 91 orders | Claimed rises, the border moves |
| Unclaim | t332 L574, tried, after the end | staged: `buttons.mjs` | Claimed 50 → 49 |
| Signpost… | t236 L39: armed, no tile lit, so no post | t310 L105: posted at (5, 3) | Lit tiles and their list; "a daughter would come" (`medium-sites3`). It drew nobody in 27 turns |
| Remove signpost | no post to remove | t337 L228 | The tile's Signpost row goes |
| Move to… (army) | t232 L17, ×51 | t294 L10, ×45 | Days and turns to go, then "won by Gold's army on its home" |
| Stop | not needed | t347 L264 | The march ends; the army takes the next order |
| Paint | t249 L134 (claim); t332 L568 (zone) | t379 L388, tried | "Holding 2 tiles", guard a tile |
| Unpaint | staged: `buttons.mjs` | t379 L391, tried | The zone row falls back |
| Undeploy | t332 L571, tried, after the end | not pulled | "At the capital", Zone not deployed |
| Forage | greyed at t302: "this is a rival's land: pillage it" | t375 L375 | The feed: "Red's army forages at (3, 5)"; the pack covered nothing more: it went hungry next turn |
| Pillage | greyed on each try (L416, L493): "there is nothing to pillage here: it isn't a rival's land", the tile already taken by the march | greyed | **The button is unproved in play**: an army pillages by itself on arrival (t309, t389 in the feed). `camp.mjs`, `buttons.mjs` stage it |
| Resupply | t270 L251 | not pulled | The army turns for its store; the pack fills there |
| Auto-forage | not pulled | t379 L397, tried off and on | The switch says its state |
| Auto-supply | not pulled | t379 L395, tried off and on | The switch says its state |
| Pack animals | t306 L425, ×4 | t317 L145, ×3 | "3.0 of 3, save 5.3 days a turn"; the line carries 15.8 where walkers' carries 5 to 11 |
| Disband… (some) | t270 L249: 3 archers | not pulled | They rejoin the clan the feed names |
| Disband all | t249 L132, ×6 | t301 L53, ×14 | "they rejoin clan 625": people where the army stood |
| Scout: Move to… | not pulled | t346 L257, refused: sea | The refusal under the panel. On land: `buttons.mjs` |
| Scout: Route from… | t314 L475 | not pulled | The start's mark, then "now Route to…" |
| Scout: Route to… | t240 L76, ×3 | t301 L55, ×4 | Known and possible routes in days, turns and trails (`medium-route`) |
| Scout: Clear route | not pulled | t333 L192 | The routes go; "route cleared" |
| Scout: Disband all | t323 | t393 | "they rejoin clan 244" |

A greyed button's reason is in the panel's `refused:` line in the logs: "the store can't fill their packs", "its line is cut: raise at a store",
"1 warrior holds at most 1 tile: raise more to hold more".

**Unproved in play, each with its staged script:** Raise… at a settlement, the Pillage button, a scout's Move to… on land. A settlement needs ground no clan gathers,
and neither map had any for more than a few turns (`canvas.md`, left 1).

## Commands by kind (D8)

- small 61288: select 152, button 110, end 89, right 51, click 36, stepper 27, list 23, key 21, look 14, shot 14, tip 14, save 11, load 10, ui 3, lead 1, press 1
- medium 9: select 117, button 92, end 75, right 45, tip 20, stepper 18, shot 16, look 13, click 10, save 9, list 8, load 8, key 5, lead 1

The world changed only by `button`, `stepper`, `click`, `right`, `key`, `end` and `lead` (and one `press`). There is no `act`, no ordering `eval`,
and no `inspect` in either log. `load` reopens the same game's own save on a rebuilt page.
On medium the page froze at t364 (`canvas.md`, 1): the 27 turns since the last save were pressed again from the log on a second page, and came to
the same turn and Standing on every command, so the log holds them once.
