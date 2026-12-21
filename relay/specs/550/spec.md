# #550 Herds: spec

**Question.** Do civs on grass gain Standing from herds, against the same map with herds off? In a
sketch on main, yes: 9 of the 12 civs that don't farm gain, +0.016 on average, and herders
hold three times a farmer's land a person (`probe.md`, which also holds the numbers each step checks against).

## What the piece delivers

After the pick a civ's clan on grass may keep animals. Its herd is the animals in its store. It breeds
toward what the clan's days and grass carry, the clan eats or trades what grows past half of that, and
the clan holds wider land than a farmer.

1. **Animals, a good** (`data/goods.rs`): `animals`, after the five foods, so `FOOD_N` is 6, `ANIMALS`
   5, `SALT` 6, `OBSIDIAN` 7, `N` 8. `Use::Food`, weight 0.5 (they walk), spoil 0.1 as every food. No
   tile grows any. `SAVE_VERSION` bumps, with its pins.
2. **`HERD`** (`data/herds.rs`), with its `note`:

   | Number | Value | What it is |
   |---|---|---|
   | `graze` | plains 18, hills 12, marsh 6, coast, forest and desert 3, sea and mountain 0 | animals a tile carries, times its fertility |
   | `tend` | 24 | animals a herding day keeps a turn |
   | `breed` | 0.3 | the logistic rate |
   | `keep` | 0.5 | the share of K the herd is kept at |
   | `start` | 0.5 | animals a person a clan starts with |
   | `lean` | 0.25 | the most of its herd a hungry clan eats a turn |
   | `range` | 3 | grass tiles a clan holds before it herds |
   | `notch`, `margin` | 0.1, 0.01 | as `FIELD`'s |
   | `herder` | 0.1 | the share from which a clan is a herder |
   | `radius` | 3 | a herder's territory radius (others: `CLAN.territory_radius`, 2) |
   | `walk` | 0.5 | the weight of its herding walks: the camp moves with the herd |

3. **`Config.herds`**: on by default and in old saves; off is the control. Herds open at the pick.
4. **The herding job**: a `Job::Herd` row in `jobs.rs` at `Clan.herds` (a saved share), over the tiles
   the clan gathers with `graze > 0`. Gathering's base becomes `1 − fields − herds`.
5. **K and breeding** (`herds.rs`). A tile's room is `min(graze × fertility, its herding days × tend)`
   at the clan's full share; K is their sum. A herd H changes by `breed × H × (1 − H ÷ K)` a turn, and
   above K falls toward K, never past it. K is 0 with no herding days: the clan eats the herd.
6. **Days follow the herd.** The share is the most the clan gives. The herd takes
   `share × min(1, H ÷ K)`; the rest go back to the other jobs that turn.
7. **What it eats.** The herd's take is what stands past `keep × K` after breeding. It joins the
   harvest as animals, inside the surplus target's one factor; what the target leaves stays in the herd.
   A clan still short of `CLAN.stable_at` after its meal eats from the herd, at most `lean` of it.
8. **Breeding stock and larder.** With a herding share, `store[ANIMALS]` is breeding stock:
   `Clan::stock()`. `Clan::larder()` is the store without it, and every food sum reads the larder (the
   harvest's budget, `at_target`, `value_at`, the festival's load and surplus). So the levy, the
   festival and spoiling never touch the stock. Without a share, animals are food like any other.
9. **Starting.** A share rising from 0 starts a herd of `start × people`: the game on the clan's own
   tiles pays what it can, in proportion to its stock; the rest comes from beyond its land.
10. **Who herds** (`herds::notch`, after `fields::notch`). The share moves a notch toward what feeds
    the clan better, weighing the steady herd: K ÷ 2 animals, `breed × K ÷ 4` a turn. It rises only for a
    civ's clan that isn't starving, holds `range` grass tiles and has no fields; a clan with a herd raises no
    fields. It drops a notch when the clan starves or holds fewer than `range`. From 0 it
    emits `ClanHerding`; to 0 it leaves a note.
11. **Wide land.** Every site that trims or grows a clan's territory reads `herds::radius(c)`.
12. **The herd goes with the clan**: a daughter takes her share of the animals and her mother's herding
    share, a clan that moves on keeps both, and a merge brings its animals.
13. **The judge**: a `herds` group and the no-herds control in `sweep --judge`.
14. **The page and the text view**: herds drawn on the map, the clan panel's Herd row, the Living row,
    the tile's grazing, the feed line and the text view's herd.

## Shape: Clay and Kiln

The piece suggested Clay, Kiln and Glaze, because the numbers only work together. This session ran
them together (`probe.md`), so there is no glaze: the clay's numbers are the settled ones, and it checks
that it reproduces them. A ford goes first, because `clans.rs` can split byte for byte before herds touch it.

- **build-1 (ford):** `clans.rs` splits; the 21 digests don't move.
- **build-2 (clay):** the good, the job, the herd through the turn, the notch, wide land, the two stage tests.
- **build-3 (kiln):** the judge's group and control, and the readings.
- **build-4 (kiln):** the page and the text view.

The play step plays **medium 9**, leading civ 590: it lives off grass and herds most.

## Left unsettled

- Whether the finished engine reproduces the probe. build-2 holds it: its done is `probe.md`'s bounds.
- How a herd looks among tents and trees. build-4 draws what its brief fixes; the review looks.

## Decisions the piece left open

1. **Only a civ's clans take up herds.** The goal says a civ's clans keep herds. By running: when every
   clan in the world herds, grass civs gain +0.006; when only civs' do, +0.019 at the same numbers. An
   unaligned clan that joins a civ may herd from then on; a freed one keeps its herd but can't raise its share.
2. **A herd needs three grass tiles.** Otherwise clans crowded round a capital herd on one tile, which is
   neither wide nor thin.
3. **Days follow the herd** (item 6). #342 charged the full share from the first turn, and either no
   herd fed anyone or clans starved.
4. **A herd is kept at half of what its land carries**, where it breeds fastest, and the clan eats the
   rest. So it grows toward K and rests at half of it, or above when the clan is full.
5. **#342's numbers change**: graze 6 to 18, tend 3 to 24, `herder` 0.2 to 0.1.
6. **Animals spoil as food once out of the herd** (#342: never), so a civ's store can't hoard them.
7. **Grazing takes no stock and wears nothing.** Game and grain on a grazed tile stay to gather.
8. **Design says a herding clan "moves across" its land.** A turn is a year, so the walk is inside the
   turn: lighter herding walks and a wider radius, no migration rule.
9. **Design says animals are "the first good with a use beyond eating: they carry".** Out of scope here.
10. **A grass civ gives under a tenth of its days to fields at +200 with herds off**: the piece's "civs
    that don't farm", 12 of 21 on today's main (the piece counted 11).

No open idea is taken: they are about armies, raising and a workflow.

## What the review runs

- `checks.md`, line by line, on the page at medium 9.
- `judge.md` (build-3) read against `probe.md`; no second sweep.
- The PR's description opens `Closes #550` and also closes #342; PR #418 is already closed.
