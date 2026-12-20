# #638 checks

Every owner line, word for word, with the check that proves it. "Small 2 as Red" is the retro map
small, seed 2, led as Red (civ 453), from the pick (turn 281). `S2` below is build-5's page script
`relay/specs/638/page-small2.mjs`, which drives `www/play/live.mjs` on `?size=small&seed=2&run=1`;
`won.mjs` is build-2's touch-point script on a staged world. "The control" is the same map, seed and
civ on `origin/relay/638-base`.

## Goal

As a player, I win a clan by sending a warrior to stand on its home, and I can see on the page and in the text view which civ each clan belongs to and when one more turn will make a freed clan mine. The AI wins and defends clans the same way.

- **Step:** build-1 (the rule), build-2 (the views), build-4 (the AI).
- **Page:** S2: lead Red, raise one warrior (Raise… with 1, Go), select it, Move to… the clan the
  Reach line names, and end turns until it stands there. The clan's panel says it is
  Red's, won by its army, and the feed says so. Then march to a Blue clan: after one turn the panel
  says "Freed by you: one more turn …" and `game.inspect('#clan')` gives `civ: null, freed: 453`;
  after the second it is Red's.
- **Support:** AC1–AC7's checks; the text view (`sansfiat play`) of the same moves; build-4's
  `canvas.md` and build-5's `readings.md` for the AI.
- **Met:** the clan turns Red's under the warrior, the freed state shows on the panel and in the
  text view, and on the AI's games clans change hands by army on every map. Not met: a clan joins
  by the claim, or no view shows the freed state, or the AI wins no clan by army.

## AC1

An army that ends its turn alone on an unaligned clan's home makes the clan its civ's.

- **Step:** build-1.
- **Page:** S2's first march: the clan's circle takes Red's colour at the end of the turn the army arrives;
  `game.inspect('#clan').civ` is 453; the feed has "Clan N joins Red: won by Red's army standing
  on its home". `won.mjs` does the same on its staged world.
- **Support:** stage test `army-wins-a-clan` (build-1); `readings.md`: `ClanJoined` by army per civ
  over 200 turns on each retro map, all on the AI.
- **Met:** civ set at the end of the turn the army stands there. Not met: still unaligned, or joined
  a turn late, or joined with another civ's army on the tile.

## AC2

An army alone on a rival's clan makes it unaligned on the first turn and its own on the second.

- **Step:** build-1.
- **Page:** S2's second march (a Blue clan off Blue's capital): end of the first turn there,
  `inspect` gives `civ: null, freed: 453`, the panel's freed line, the feed's `ClanFreed`; end of
  the second, `civ: 453`.
- **Support:** `army-wins-a-clan` (both turns, and a gap: the army leaves after the first turn and
  comes back later, and the clan is still unaligned, then Red's); `readings.md`: `ClanFreed` per
  civ, and for each freed clan who took it next and how many turns later.
- **Met:** one turn unaligned, then the army's. Not met: Red's in one turn, or Blue leans it back
  before the second turn with no gift given.

## AC3

An aligned clan stays its civ's after the army leaves.

- **Step:** build-1.
- **Page:** S2: after the first win, march the warrior on; ten turns later `inspect` still gives Red.
- **Support:** `army-wins-a-clan` holds the civ for the turns after the army leaves.
- **Met:** the clan stays Red's with no army near. Not met: it goes unaligned or to a civ whose
  claim covers it.

## AC4

Claiming land alone no longer makes a clan anyone's.

- **Step:** build-1 (rule), build-2 (the words and the Reach line).
- **Page:** S2 at the pick: Claim (the claim panel) a tile over unaligned clan 429's home at
  (-3, -5); end the turn; the clan is still unaligned (`inspect`, its pale cloth), and no feed line
  says it joined. The Reach line names an army, not a claim.
- **Support:** `army-wins-a-clan`'s claim case; `readings.md`: `ClanJoined` with `by: land` after
  the pick is 0 on every retro map (the base has 19–54, `base.md`); grep: nothing emits `By::Land`.
- **Met:** the clan stays unaligned under the claim. Not met: it joins, or the text view or the page
  still says a claim brings a clan.

## AC5

A tile two civs' armies stand on, and a scout, align nobody.

- **Step:** build-1.
- **Page:** `won.mjs`: a Red and a Blue army on an unaligned clan's home end the turn: it stays
  unaligned; Red's scout on another clan's home: it stays unaligned.
- **Support:** stage test `nobody-wins-a-shared-home` (build-1): the scout for three turns and
  the shared home for two. On turn three one side retreats and the other wins the clan that turn.
- **Met:** no change while both armies stand, and none under a scout. Not met: either aligns it.

## AC6

Standing counts aligned clans and units, not land.

- **Step:** build-1.
- **Page:** S2: the Standing tooltip has no land part; the top bar's Red Standing equals the people
  of Red's clans and units over everyone (`game.inspect` of the civ and the view's clans, summed in
  the script).
- **Support:** a core test on `standing_parts` (build-1): an unaligned clan on a civ's land adds
  nothing; raising a warrior leaves Standing unchanged. `readings.md`: Standing at the pick on the
  seven maps equals the base's (`base.md`), since founding still joins its claim's clans.
- **Met:** the sum matches with no land term. Not met: a `land` part anywhere, or raising moves it.

## AC7

The rules are shown on one or two stage tests.

- **Step:** build-1.
- **Page:** the Tests screen (page.md D5) lists `army-wins-a-clan` and `nobody-wins-a-shared-home`
  and marks both held; `www/play/tests.mjs` passes with them in `LIST`.
- **Support:** `cargo test` runs them.
- **Met:** two tests listed and held, their claims the rules' words. Not met: missing or failing.

## D1

At the end of a turn, a civ's army on a clan's home tile, with no army of another civ on that
  tile, acts on every clan living there. An unaligned clan becomes that civ's. A rival's clan
  becomes unaligned. So winning a rival's clan takes two turns, either both turns in a row or
  with time between them. A clan of the army's own civ stays as it is. Only the army's own tile
  counts, not the rest of its zone. A scout aligns nobody.

- **Step:** build-1.
- **Page:** as AC1, AC2, AC5; plus `won.mjs` stages two clans on one home (one unaligned, one
  Blue's) and one under the army's zone but not its home: after a turn the first is Red's, the
  second unaligned, the third unchanged.
- **Support:** both stage tests; `readings.md` events.
- **Met:** every clan on the tile acted on, none off it. Not met: only one of several clans changes,
  or a zone tile changes.

## D2

A clan stays aligned after the army leaves. It changes only when a rival's army stands on it,
  when it leans and joins as below, or when its civ falls.

- **Step:** build-1.
- **Page:** as AC3.
- **Support:** grep: nothing sets `Clan.civ` but `won.rs`, leaning's `come` and `leave`, a fall, a
  daughter's birth and founding; `readings.md`: after the pick, `ClanJoined` has `by` army, gift or
  trade, `ClanLeft` has `by` gift or trade, and `ClanFreed` names the civ whose army freed it.
- **Met:** no other cause in 200 turns on any map. Not met: a change by land.

## D3

A clan whose home is on a civ's land is no longer that civ's because of it, and no longer
  changes civ with its tile. This replaces clans.md Decided 2 (#352) and war.md Decided 4.

- **Step:** build-1.
- **Page:** as AC4; and S2 or `readings.md` shows a `ClaimTaken` that cuts off a tile with an
  aligned clan on its home. Its land becomes nobody's and the clan keeps its civ while no rival
  army stands on its home.
- **Support:** a core test runs the claim step alone and confirms that a rival takes the tile
  under an aligned clan while the clan keeps its civ. At the end of a full turn, the separate
  win step frees any rival clan on the taker's own tile.
- **Met:** allegiance survives a change of land alone. A clan under the taking army follows D1.

## D4

Leaning stays as clans.md Decided 3 has it. An unaligned clan leans by gifts and trade at a
  civ's market and joins the civ it leans to most, wherever its home is. That includes a clan an
  army just made unaligned.

- **Step:** build-1.
- **Page:** S2: a clan at Red's market, freed from Red by Blue's army (or staged in `won.mjs`):
  with Red's gift raised, it joins Red by gifts in the turns after (feed "won by Red's gifts").
- **Support:** the existing `core/tests/leaning.rs` holds unchanged but for the land cases; a test
  that a freed clan, with leanings cleared, joins by gifts once its leaning reaches `LEANING.join`;
  `readings.md`: joins by gift and trade per map against the base's 1–6.
- **Met:** freed clans lean and join as any unaligned clan. Not met: a freed clan can't lean, or
  rejoins its old civ the next turn with no gift.

## D5

Standing is the people of a civ's aligned clans and of its units, over the people of every clan
  and unit. Unaligned clans on a civ's land no longer count (the `land` part of
  `stats::standing_parts` goes). Units still count, so raising an army neither wins nor loses
  Standing (vision #101).

- **Step:** build-1.
- **Page:** as AC6.
- **Support:** as AC6; grep: no `Parts::land`, no `standing_land`.
- **Met / not met:** as AC6.

## D6

The AI and its planner (`units/ai.rs`) play by the new rule, and makes clever strategic decisions about which clans to take and which to defend.

- **Step:** build-4.
- **Page:** S2 watched (no civ led) from the pick for 60 turns: the map shows AI armies walk to
  clans and their circles change colour; the feed shows `ClanJoined` by army and `ClanFreed` for
  each AI civ; selecting an AI army shows a reason naming the clan it goes to win or defend.
- **Support:** `canvas.md` (build-4) and `readings.md` (build-5): per retro map, all on the AI, 200
  turns: clans won by army, freed, lost and answered per civ; the AI's reasons sampled every 20
  turns for each civ's armies; for each `ClanFreed` of an AI civ's clan, whether that civ contested
  or won it back within 5 turns, beside whether it had an army within 5 turns' walk; AI-led beside
  idle and Reach on every civ (the sweep).
- **Met:** every surviving AI civ wins clans by army on every map; most freeings of its clans that
  it could reach are answered; the AI-led civ ends above idle on most civs, and the Reach player's
  margin over it is smaller than the base's. Not met: the AI wins no clans, or never answers, or
  leading by the planner ends below idle on most civs.

## D7

The page and the text view show each clan's civ. A rival's clan that a warrior made unaligned
  this turn shows that one more turn makes it yours. `game.inspect` gives a clan's civ, and the
  civ that made it unaligned.

- **Step:** build-1 (`inspect`), build-2 (the views).
- **Page:** S2's second march and `won.mjs`: after the freeing turn the clan's panel line
  "Freed by you: one more turn with an army on its home makes it yours", the feed's line, and
  `game.inspect('#clan')` giving `civ` and `freed`; the text view's unaligned list gives the same
  for that clan.
- **Support:** `www/play/inspect.mjs` (or `won.mjs`) checks `civ` and `freed` keys; a CLI test of
  the text view's freed line.
- **Met:** all three say it. Not met: any one is silent.

## D8

`sweep --judge` runs the Reach player as a fourth control. Each civ's row gives its Standing
  and place beside the AI's, idle's and the piece's.

- **Step:** build-3 (the control), build-5 (the run).
- **Page:** none of its own; the Reach player's game is a save (`story reach`) that loads on the
  page and plays on.
- **Support:** `readings.md`: the sweep's led table, one row per civ per map with Reach, AI-led,
  idle and unled Standing and place, beside the base's figures from `judge --compare` and the m5
  Reach figures (89.5% / 51.7% / 51.9%).
- **Met:** 21 rows with the four columns. Not met: a column missing, or Reach not run.
