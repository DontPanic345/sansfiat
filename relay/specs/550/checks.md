# #550 checks

Page checks run on medium 9, watched: `live.mjs start "?size=medium&seed=9&run=1"`, `lead watch` at the
pick (turn 294). Follow clan 566 of civ 592 from the pick. Use the turn pairs in spec-review.md; if identities diverge, record the actual IDs and repeat the same before/after observations. Readings: `judge.md`, against `probe.md`.

## Goal

A civ on grass has a second way to feed itself: its clans keep herds. A herd is a store that walks and breeds. Animals graze the clan's land, breed by what it carries, and are eaten or traded, and herding clans hold wide, thin land. It is rebuilt on main, on C's jobs table, from #342's spec and probe (on branch `relay/342`, `relay/specs/342/`).

- **Step:** build-2, shown by build-4.
- **Page:** at +100, civ 590's panel has herding people in its Living row; its herding clans show a Herd row; `inspect` of one shows `harvest` animals above 0; inspect market 589 for animals in `ware` on the same turn.
- **Support:** `judge.md`: animals' share of civ 590's and 592's food (probe: 0.19 and 0.20); festival-turns where animals traded (all 7 maps).
- **Met:** herds feed a civ that farms little, a tenth of its food or more. Not met: herds stand on the map and nobody eats them.

## AC1

On the page, a clan on grass herds: the map draws its herd, the clan panel counts its animals, and the count changes across turns.

- **Step:** build-4.
- **Page:** select the clan at +10, +20 and +30: animals are drawn on its land (screenshot), the Herd row's count differs between turns and equals `inspect`'s `store` animals.
- **Support:** `www/play/herds.mjs` on a stage, in `all.mjs`; the text view's herd line.
- **Met:** the count rises (probe: 2.4, 9.9, 13.9) and the drawing is there. Not met: no drawing, or a count that never moves.

## AC2

On the page and in a stage test, a herding clan holds land to a wider radius than a farming clan.

- **Step:** build-2.
- **Page:** the Tests screen runs `herder-holds-wide-land` to its pass; on medium 9 at +100, `inspect` herding and farming clans and compare their furthest territory tile from home, and select one of each. Compare clan 63 with farmer 144 (three and two steps on the sketch). Record both IDs, homes and furthest held tiles; the herder must actually reach farther on the map.
- **Support:** `judge.md`: reach and tiles a person, herders against farmers, over the seven maps (probe: 1.27 against 0.60; 0.71 against 0.23).
- **Met:** the stage's herder holds a tile 3 steps out and its farmer none past 2, and herders' mean reach is above farmers' over the maps. Not met: the radius differs only in the rules.

## AC3

A stage test shows a herd growing toward what the clan's days and grass carry, and a clan that herds doesn't farm.

- **Step:** build-2.
- **Page:** the Tests screen runs `herd-grows-to-its-grass` to its pass. Follow 566 from +10 to +30 on medium 9 and record its capacity, growing stock, first take and zero field share.
- **Support:** `core/tests/herds.rs`: the logistic step, never past K; on a whole game, no clan ever has fields and herds above 0 together.
- **Met:** the herd rises each turn until it rests at half of K or above, never past K, on a clan with field ground in reach and no field days. Not met: it rests at its start, or the clan has no field to refuse.

## AC4

Civs on grass gain Standing against the no-herds control, the sweep with herds off. On main, 11 of 21 civs don't farm, and they gain +0.012 of Standing against no fields where farmers gain +0.049.

- **Step:** build-2 makes it hold; build-3 measures it.
- **Page:** at +200 on medium 9, the Standing of civs 590 and 592 beside their no-herds readings (0.057 and 0.039).
- **Support:** `judge.md`: grass civs' mean gain over +101 to +200, its standard error and how many gain; farming civs' gain against no fields.
- **Met:** the mean gain is above 0 by more than its standard error and more than half the grass civs gain (probe: +0.016, s.e. 0.006, 9 of 12). Not met: a gain carried by one civ, or inside the error.

## D1

#342's spec stands: animals are a good, the herd is the clan's breeding stock in its store, herding is a job row, and the herd grows by the logistic rule toward what the clan's days and grass carry. A clan farms or herds, not both. A herder holds land to a wider radius, and its herd goes where it goes.

- **Step:** build-2.
- **Page:** `inspect` a herder: animals in `store`, `herds` above 0, `fields` 0. Select clan 119 at +4 and +5. Its home changes with animals in its store on both turns; inspect its current claims and the herd drawing.
- **Support:** `core/tests/herds.rs`: the job row, a daughter's share, a move; `goods.rs` for the row.
- **Met:** all of it is true of one clan followed over turns. Not met: a daughter or a moved clan starts without animals.

## D2

The notch weighs a herd by its steady yield, not this turn's increase (#342 spec item 8, probe p4).

- **Step:** build-2.
- **Page:** follow 566 from +7 to +10. Inspect positive herd share while actual take is zero, then positive take at +30.
- **Support:** a test: a clan with a new herd of a few animals values its share by `breed × K ÷ 4`, not the herd's increase.
- **Met:** the clan persists through a zero-take interval; the paired notch test chooses herding even when valuing the actual small herd would reject it. A failure of either check misses the line.

## D3

A herd starts from the game on the clan's tiles, and from the wild beyond them where that isn't enough.

- **Step:** build-2.
- **Page:** inspect clan 566 and all three claims at the pick and +1. Sum their game; the hunted-down claims and newly stocked clan appear together.
- **Support:** isolate start from gathering and regrowth. Check exact local debits for ample, partial and exhausted game, unchanged neighbouring claims, and the same target stock after each.
- **Met:** the three debit cases pass, and 566 starts on depleted claims. Not met: a clan on hunted-out land never starts one.

## D4

`clans.rs` splits when herds touch it.

- **Step:** build-1.
- **Page:** watch the same medium 9 pick at turn 294, with civs 590–592 available. The module boundary is verified in source.
- **Support:** the 21 digests of `../549/digests.sh` unmoved by build-1; `wc -l` of `clans.rs` and `reap.rs`.
- **Met:** the digests match and `clans.rs` is under 600 lines at the piece's end. Not met: it is over.

## D5

PR #418 closes, and #342 closes with it.

- **Step:** review.
- **Page:** nothing: it is GitHub's state. Both objects already report CLOSED.
- **Support:** `gh pr view 418`, `gh issue view 342`.
- **Met:** both objects report CLOSED. Either OPEN fails this line.

## D6

The page draws herds, and the clan panel counts them.

- **Step:** build-4.
- **Page:** as AC1; View → Herds turns the drawing off and on.
- **Support:** `herds.mjs`, `check.mjs`.
- **Met:** a herd is told from a tent and a field at the laptop's default zoom. Not met: it needs a zoom to find.
