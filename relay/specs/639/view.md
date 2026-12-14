# Build 2 · view readings

Replay: `cargo test -p engine --test stage_list` plays both stage tests; `cargo run -p sansfiat -- play --game g.json --seed 2 --size small --civ 1` shows the text view.

## Built
- Text view: one `every clan by owner, <civ> (civ N), K clans (inspect '#ID': civ, freedBy): clan ID people at (q, r)` line a civ plus one for unaligned, so rival and unaligned clans away from the market are addressable by ID. A clan freed on the turn just completed carries `[freed by X's army: staying alone on its home another end wins it for civ N]` ("your" only for the led civ). `unaligned clans in reach` is capped at 1.
- Clan panel (www/panels-clan.js): the Civ row says `Name (yours)`, `Name`, or `Unaligned`, and for a freed clan `Unaligned: freed by Blue's army; one more end alone on its home wins it`. The view's clan rows carry `freed_by` (core `freed_by`, expires after one end; a gap, a join or a capture clears it). `game.inspect` already returns `civ` and `freedBy`.
- Reach (core/src/outlook.rs): `home_to` names an army holding a clan's home alone ("stay alone another end") or able to march to one; the gift and rival-land orders stay. `claim_to` is kept as a pure function; the claim offer is gone from the reach line and from the text view's legal orders.
- Stage tests (core/stage, new facts `residents`, `freedBy`, `standing` in core/src/stage_fact/clans.rs): `army-wins-clans-on-its-home` (join at once, mixed tile: unaligned joins and rival freed same end, won next end, gap and return, persistence after departure; ends on two ClanFreed events) and `only-an-army-alone-on-a-home-wins-it` (scout-only home, unreached home, two rival camps B and C on one home stay unaligned, A alone on a home joins; Standing of Red stays in 0.29-0.32 across raising with a positive unaligned clan on Red's land).
- Perturbation: making `allegiance::step` return early fails siege-and-fall and both new tests at turn 1/4; restored.

## Verdicts
- AC7: engine and test list pins pass (stage_list, check.mjs, play/tests.mjs list pin updated). Not met as a page proof: I did not step the two cases in the browser and watch cloth/border.
- D7: text view and panel show the owner and the freed hint; inspect returns civ and freedBy (core tests from build-1). NOT met as a page proof: no live fork or save/reload of a freed turn was run; play-clans.mjs was not written.
- Not done: feed.js clanFreed entry (needs a sound file; art.mjs requires one), stale `claim` copy in www Reach orders beyond the tip.
