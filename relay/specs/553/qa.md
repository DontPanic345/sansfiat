# #553 QA

## Checklist (numbers set before my runs)

| Id | Line | Claims and the number I accept | Observable | Proving step | Put off |
|---|---|---|---|---|---|
| Goal | A settled clan with fields brews beer from grain as a job. Beer keeps a little and isn't food for hunger. A civ that gives beer at a market holds a feast there, which draws clans to that market. | (a) on 2 maps at least 1 settled clan with fields brews, grain falls for it, 0 unsettled or fieldless clans brew; (b) beer spoils at more than 0% and faster than grain; (c) a starving clan's beer falls only by spoiling; (d) a giving civ emits a feast event; (e) clans at that market are >= 5 above the control by +12 turns, on 2 maps | brew days/store beer in inspect, feast events, clan market counts; fails if no beer, or same counts as control | qa/watch.mjs on small 9, medium 9 (run + inspect), control --no-beer | none found |
| D1 | Beer is a `Good` row made from grain. It spoils faster than grain and isn't eaten against hunger. | one good row; spoil rate > grain's; 0 beer eaten across sampled starving clans | store beer next turn >= held*(1-rate) | code row + qa/watch.mjs | none found |
| D2 | Brewing is a row in C's jobs table, open to a clan with fields. | a Brew row in jobs.rs; brewers all have fields (violations 0); days it spends come out of other jobs | jobs rows in inspect; a fieldless brewer fails | code + qa/watch.mjs | none found |
| D3 | A civ's gift may be beer. Beer given at a market counts for more than its weight in food toward a clan's leaning there. How much more is one number in `data/`. | SetFeast 0..20 accepted and takes beer from the store; leaning per beer >= 1.5x per food; exactly one number (FEAST.worth) | leaning rises beside setFeast 0 | play lines with setFeast 0 / food gift 0; code | none found |
| D4 | Clans weigh a market with a feast as a festival worth the walk. | >= 5 clans move to a feasting market within 12 turns and their reasons name the feast; control 0 such | clan why/reasons | qa/watch.mjs, inspect reasons | none found |
| D5 | `goods.md` has no beer prose yet, so this list is beer's design until you write it, as S's was for settling. | the build follows D1-D4 and edits 0 lines of design prose | git diff origin/main -- docs/design | git diff | none found |
| AC1 | On the page, a settled clan with fields brews beer, the store shows it, and it spoils faster than grain and isn't eaten against hunger. | on the page: brew row, beer in a store, spoil % beer > food, a starving clan keeps beer minus spoil | page panels / inspect | live.mjs | none found |
| AC2 | On the page, a civ gives beer at a market, the feed names the feast, and clans walk to that market. | feed line names the feast; clans at the market >= control+5 by +12 | feed + Feast row | live.mjs beside setFeast 0 | none found |
| AC3 | In the sweep, against the control with no beer, capital towns and clans at a civ's markets at +200 rise (motion). On main, capital towns are 3 of 15 at +200, and 2 civ stores hold salt or obsidian. | both counts strictly above the control on the retro seven (builders' sweep, same code) and on 24 seeds nobody ran (100-123) | totals on vs off | beer.rs: FROM=100 SMALL=24 off on | build-4: main's '2 civ stores' figure not reproduced |

## 1. Verdicts

| Id | Verdict | Evidence |
|---|---|---|
| Goal | met | `qa/watch.txt`: brewing on 8 maps with 0 fieldless or unsettled brewers; page: small 9 Gold, 19 clans at festival 346 at +11 against 1 with the beer gift at 0 |
| D1 | met | a ninth `Good` row, spoil 0.3 against food's 0.1, not eaten, made 1:1 from grain; page: starving clan 467, beer 1.238 → 0.866 (×0.700) with no food |
| D2 | met | `Job::Brew` row in `jobs.rs`; 0 brewers without fields. Only *settled* clans brew, as the Goal and AC1 word it; an unsettled clan with fields does not |
| D3 | met | `SetFeast` 0 to 20, the store pays; `qa/lean.txt`: small 9 Gold, 0 leaning with no gift, 0.68 with beer alone; one number, `FEAST.worth` = 3 |
| D4 | met | page and `inspect`: "went to the feast at (-6, 10): worth 26.9 to it", Feast row "+17.1 days"; markets fill with the feast and not without |
| D5 | met | `git diff origin/main -- docs/` is empty; the build follows D1 to D4 |
| AC1 | met | page: clan 318 "Brews 5.2 beer from 5.2 grain", Gold's store "Beer 8.55" at gift 0; starving clan 467 as in D1 |
| AC2 | met | page: feed "Gold holds a feast at (-6, 10)", "Clans going" 19 clans against Clan 318 alone in the control; `qa/watch.txt` small 2 Red, 19 against 2 at +12 |
| AC3 | met | both counts rise on the retro seven (3→6, 285→413) and on four sets nobody had run (`qa/sets.md`); the smallest clan gain is 916→929 |

## 2. What each proving step showed

- **Invariants** (`qa/watch.rs`, `watch.txt`, `watch-more.txt`; small 2, 9, 101, 131, medium 8, 9, 50, large 3; 200 turns): no brewer
  without fields or unsettled, no negative store, no civ store over 20 beer, `feast` and `usual` in range. The only two starving
  unaligned clans to lose more beer than spoiling (large 3, t415 and t469) divided that turn.
- **The draw by map** (clans at the capital market, on against off): small 9 Gold 19 v 1 at +6; small 2 Red 19 v 2 at +12, Blue 18 v 2
  at +6 then 1 v 2 at +12; medium 8 Gold 12 v 1 at +3, level by +12; medium 9 no difference in the first 12 turns.
- **Running dry** (`qa/trace.rs`): small 2 Blue goes 19 clans at +4 to 1 at +12 as its store empties (2 throughout with no beer);
  medium 8 Red ends +200 with 9 clans against 27.
- **Edges**: `setFeast` −1 and 20.001 are refused with the range; 0 and 20 are taken. The page greys Beer ±1 at 0 and 20 and says why.
- **Put off** on AC3 (main's "2 civ stores hold salt or obsidian" not reproduced): it describes main and the line asks no change in it.
  Left as it stands.

## 3. The two games

Played by two helper sessions; both drove most turns with their own small scripts, so their notes are thin.

**Feature, small 9, Blue (civ 2).** Conquest at +55. `judge`: **36.2% (rank 1)** against 20.7% on the AI and 10.0% idle.
Reached: brewing, the beer gift (set to 20 on the pick), feasts of 9 to 28 clans at the capital. Stopped at: it could not tell what the
feast added; its wins came from one-warrior armies (`qa/judge-feature.txt`).

- **no choice**: nothing found.
- **reason**, turns 250–304: templated notes that don't match the step taken (the player says so).
- **no result**, turn 249: `setFeast 20` against a store that rarely holds more than a few beer; no join was traced to it.
- **idle**: nothing found.
- **missed line**, turns 249–304: the beer gift was never changed again, nor compared with 0.
- Never tried: claim and guard, supply, pillage, zone.

**General, medium 8, Blue (civ 2).** 100 turns. **9.6% (rank 2)** against 12.4% on the AI and 3.7% idle (`qa/judge-general.txt`).

- **no choice**: nothing found.
- **reason**, turns 290–380: templated "surprised: nothing" notes; armies lost to hunger (turns 287, 288) went unnoticed though the feed
  alerted them.
- **no result**, turn 371: 437 refused claim lines, a script trying tile after tile; food gifts reached no clan.
- **idle**: 69 of 100 turns with no order, the longest run 21.
- **missed line**, turns 280–380: AI Red feasted (13 clans at t280) while Blue's store held 0 beer in every sample; the player never
  looked for brewers trading at its own market.
- Never tried: the guard, zone, supply, pillage.

Against the lines: a player reaches brewing and the feast with no order (the default gift is 4). Blue on medium 8 never held beer in
100 turns: its settled clans "pay no levy: it doesn't trade at the capital's market", so the lever did nothing for it. That is the
levy rule as written.

## 4. The page

Played with `live.mjs` on small 9: Gold led at the default gift and at 0, Blue's pick loaded, and watched to t279. Reached: the Beer
row, Beer −1/+1 and both greyed limits, the Feast row on civ and festival, the Brews row, the feed's feast, a starving clan's beer.
`inspect` on the page equals `sansfiat inspect` on the saved game for all three civs, clan 318 and festival 346 (t260, numeric compare).
No page error. Digests were not read off the page; `engine/check.sh` compares them in CI. Screenshots: `qa/page-gold-t260.png`,
`page-clan318.png`, `page-festival346.png`, `page-gift0.png`, `page-starving-clan467.png`.

## 5. Bugs

No bug against an owner line or a design line. Three things for the owner or review, most serious first:

1. **A host that runs dry ends with fewer clans than one that never poured** (`FEAST.miss`, build-3's rule, working as written). The
   default and the AI pour 4 a turn whatever the store holds. Repro: `qa/trace.rs small:2 Blue 1 30`, `medium:8 Red 8 200`. In `result.json`.
2. **Feasts raise starving and lower the world's people** on every map set: +0.05 to +0.59 points, −1.7% to −4.3% people; two of five
   sets are over build-3's half-point bound. Repro: `qa/sets.md`. In `result.json`.
3. Settled clans that trade elsewhere brew beer their civ never gets, so some civs never feast (general game; 5 of 21 on the retro
   maps). The levy rule as written; not filed.

Seen and already on the ideas issue, not filed again: a lone warrior wins clans and takes an undefended capital (both games' gains).
`run` to 1000 turns on small 6, medium 31 and large 5 finished with no panic.
