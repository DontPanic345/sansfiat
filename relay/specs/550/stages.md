# #550 build-2: stages, inputs and observations

Both are in `engine/core/stage/`, listed in `stage_test.rs`, and pass in `cargo test` and on the page's Tests
screen (screenshots in `page/`). Their clan facts are `{"clan": {"animals" | "reach" | "fields" | "herdRose": …}}`
(`core/src/stage_clans.rs`).

## herd-grows-to-its-grass

- **Input:** a civ's clan of 3 on four tiles of an island: home (2, 0), a tamed floodplain (1, 0), (3, 0), (2, 1).
  Herding share 0.5 (so `herds::start` gives it 1.5 animals); 1.5 each of game, fruit and fish a tile.
- **Observed:** the herd rises every turn, 1.5 → 1.93 (turn 1) → 25.20 (turn 15) on land carrying 50.4. The first
  take is turn 15 (1.38 animals); from turn 19 the herd rests at 25.20 and gives 3.78 a turn. Its most is 27.44.
  Field share 0 on every turn. The clan does not divide.
- **Page:** all 4 holds held at turn 22.

## herder-holds-wide-land

- **Input:** two clans of 4 of one civ, each on its own three-armed star of plains (arms of 3, so the home stays
  put), 1.0 each of game, fruit and fish a tile. The herder at (-3, 1) starts at share 0.5; the farmer at (3, -1)
  starts at field share 0.5 with its home a tamed floodplain.
- **Observed:** the herder holds 10 tiles, reaching 3 steps, from turn 7 (share 0.1 by then, still a herder). The
  farmer's reach never passes 2 and it keeps at least 0.2 of its days on fields.
- **Page:** all 5 holds held (the first at turn 7).

## Unit checks (`core/tests/herds.rs`, 12 tests)

- Logistic step, never past K; days follow the herd; hungry meals of 0.8 and 0.5 animals debited exactly from
  stocks of 20 and 2; the festival's load unmoved by the stock; only the take traded; start debits with ample,
  short and no game and with animals already held; daughter, move and merge keep the animals.
- **Notch:** a clan of 6 on four bare plains: the steady herd at share 0.1 beats no herd by more than the margin,
  and the same share valued with its 3 starting animals does not; the notch takes herding up.
- Small 2, 60 turns past the pick: no clan ever has fields and a herd.
