# #550 build-2 (ford): the herd

Read `relay/specs/550/spec.md` whole: items 1 to 12 are yours, with their numbers and the decisions.
Then `probe.md`, and `probe.diff`, a working sketch of all of it on main before build-1's split. The
rule is settled. You give it its shape in the engine, its tests and its stage tests.

## From the sketch to the engine

- `HERD` is a const in `core/src/data/herds.rs`, not a setting string. The sketch's settled setting is
  `CIV=1,FED=1,DROP=1,TEND=24,GRAZE=18,MINT=3` (`MINT` is `range`); leave out its other switches (`WIDE`,
  `WHOLE`, `LM`, `SPEND`).
- `core/src/herds.rs` holds the rule: `open`, `graze`, `carries`, `breed`, the take, the lean, `herder`,
  `radius`, `start`, `notch`. `clans.rs` and `reap.rs` only call into it. `clans.rs` ends under 600 lines.
- The sketch threads `fields, herds, head` as loose arguments through `reap`, `worth`, `could_reap` and
  `value_at`. A clan's split deserves a type; use one split value carrying fields and herds, with the planning/actual stock distinction explicit.
- `head: None` is the steady herd (K ÷ 2), which planning weighs; `Some(stock)` is the real one, which
  the harvest reaps. Keep that distinction plain: it is D2.
- `could` in `worth` (the sources' reckoning) stays at no fields and no herds.
- The sketch leaves these to you: the `ClanHerding` event ("Clan 140 takes up herding at (3, −2)") with its page kind in
  `www/feed.js`, `www/check.mjs`'s `KINDS` and `www/assets/sounds.json`; the note when a herd is given up;
  doc comments; `Config.herds` in `cli/src/retro.rs`; `tests/common/mod.rs:126`, which holds every clan to
  radius 2; the seven-long arrays in tests and `cli/src/view.rs`.
- `SAVE_VERSION` bumps once, with the pins in `cli/tests/save.rs`, `core/tests/save.rs` and `www/check.mjs`.
- `engine/AGENTS.md` names `herds.rs` (under 8,192 bytes), and `docs/architecture.md`'s labour row the herd job.

## Later steps rely on

`herds::graze(w, i)`, `herds::herder(c)`, `Clan.herds`, `Clan::stock()`, what the herd's land carries (K)
kept on the clan each harvest and not saved, `harvest[ANIMALS]` as the herd's take, `EventKind::ClanHerding` and `Config.herds`.

## Stage tests

The Tests screen plays these, so they are how a player sees the rule. The facts they need go in a new
`core/src/stage_clans.rs` (`stage_fact.rs` is over 600 lines): the animals of the clan at a tile (`Cmp`), its reach in
steps (`Cmp`), its field share (`Cmp`), its herd rose this turn. `ClanSpec` gains `herds`, as it has `fields`.

- `herd-grows-to-its-grass`: a civ's clan on plains with field ground in reach and a herd at its start. The
  herd rises turn by turn, rests at half of what its land carries or above, never passes it, and the clan has no field days.
- `herder-holds-wide-land`: a herder and a farmer of one civ on the same open ground. The herder comes to hold
  a tile 3 steps from home; the farmer none past 2.

`core/tests/herds.rs`: the logistic step and its limit; days follow the herd; the stock is out of the levy, the
festival's load and spoiling; the lean; the start with game and with none; the notch on the steady yield; a
daughter's share and a move; an unaligned clan doesn't take herds up; fewer than three grass tiles don't
either; over one small game, no clan with fields and herds together. #342's tests are at
`git show origin/relay/342:engine/core/tests/herds.rs`: take what still fits.

## Done

- `engine/check.sh` passes.
- Build-3 owns the retro comparisons. Use the seconds-long stage and unit checks here. Test an actual hungry meal from stock, surplus offered to trade, conservation through division and merge, and game debits when the larder already has some animals. For the notch, pick inputs where valuing actual stock instead of steady yield reverses the choice.
- Record stage IDs, inputs and observations in `relay/specs/550/stages.md`.

**Yours from `checks.md`** (the page side is build-4's):

- Goal: A civ on grass has a second way to feed itself: its clans keep herds. A herd is a store that walks and breeds. Animals graze the clan's land, breed by what it carries, and are eaten or traded, and herding clans hold wide, thin land. It is rebuilt on main, on C's jobs table, from #342's spec and probe (on branch `relay/342`, `relay/specs/342/`).
- AC2: "On the page and in a stage test, a herding clan holds land to a wider radius than a farming clan."
- AC3: "A stage test shows a herd growing toward what the clan's days and grass carry, and a clan that herds doesn't farm."
- AC4: "Civs on grass gain Standing against the no-herds control, the sweep with herds off. On main, 11 of 21 civs don't farm, and they gain +0.012 of Standing against no fields where farmers gain +0.049."
- D1: "#342's spec stands: animals are a good, the herd is the clan's breeding stock in its store, herding is a job row, and the herd grows by the logistic rule toward what the clan's days and grass carry. A clan farms or herds, not both. A herder holds land to a wider radius, and its herd goes where it goes."
- D2: "The notch weighs a herd by its steady yield, not this turn's increase (#342 spec item 8, probe p4)."
- D3: "A herd starts from the game on the clan's tiles, and from the wild beyond them where that isn't enough."
- D4: "`clans.rs` splits when herds touch it."

Commit as `#550 build-2: the herd`.
