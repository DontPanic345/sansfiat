# build-3 (easel): what the player sees

Read `relay/specs/547/spec.md`: "What the player sees" and decisions 10 and 11. build-2 built the
rule: `leaning::win`, `Clan.freed` (`Freed { by, from, turn }`), `By::Army`, `EventKind::ClanFreed`.
You change no rule.

## What to build

1. **The Reach line** (`core/src/outlook.rs`, `reach_line`, page.md Decided 4). Remove the claim part
   (b) from `Reach` and the line; keep `claim_to` as a public function (build-1's `script::Reach` uses
   it; check it still compiles and its test passes). Add an army part: the clan not the civ's (and not
   a civ's own clan) whose home the civ's armies can walk to soonest, by path from its nearest army
   (`units::paths` or `path_cached`, as the planner finds paths); prefer unaligned (one turn) to a
   rival's (two) when the walk is equal. The line names the clan, its home, its people, "one turn" or
   "two turns", and the `{"type":"move","unit":N,"to":T}` order. With no army, it says that an army
   raised at the capital and walked to the nearest clan (named) would win it. Keep the gift and the
   rival-land parts, and the line's shape when nothing reaches. Update the module header.
2. **The text view** (`cli/src/view.rs`, `view_land.rs`): the clans line says "an army that ends its
   turn on a clan's home wins it" instead of "(a home on your land makes a clan yours)", and its count
   of clans on your land goes or says it no longer counts. The "the claim in reach … brings clan N"
   line goes. Each clan row gives its civ (or "unaligned"). A clan the led civ freed this turn reads
   "freed by your army: one more turn here makes it yours"; one a rival freed from you this turn reads
   "freed from you by Blue's army". Update the view's tests (`cli/tests/`).
3. **The page.** `web/src/lib.rs`: a clan's view carries `freed: {by, from, turn}` or null. `www/panels.js`:
   `whose(ctx, k, civ)` by the new rule (spec's wording; read the clan's latest join reason from its
   notes or the events if needed, else say it plainly without the reason). A clan freed this turn by
   the led civ shows "Freed by your army: one more turn makes it yours" in its doing line; freed from
   the led civ, "Freed from you by Blue's army: an army of yours on it wins it back". The feed shows
   `ClanFreed` with its text. Tooltips on any new number (page.md §4.2).
4. **`game.inspect`** gives `freed` as saved: check `sansfiat inspect FILE '#clan'` and the page's
   `game.inspect` both show it, and say so in `relay/specs/547/views.md`.
5. **A page script** in `www/play/`, run by `all.mjs` (`clans.mjs` if it fits, else `win.mjs`):
   stage a small map through `../play-stage.mjs` with the led civ's army beside an unaligned clan and a
   rival's clan. Press Move to… onto the unaligned home, End turn: the clan is the led civ's in
   `game.view()` and its panel. Then onto the rival's clan: after one turn it is unaligned and the
   panel says one more turn makes it yours; after the second it is the led civ's. Check the effect on
   the world, not the text alone.
6. Take a screenshot of a freed clan's panel and of the feed line with `www/play.mjs --shot`, into
   `relay/specs/547/`, named in `views.md`.

**Done:** the page script passes; `engine/check.sh` passes; `views.md` has the Reach line on small 2
at its pick for each civ (from `sansfiat play --seed 2 --size small --civ K`), the shots and the
inspect output. Don't change the rule or the planner.
