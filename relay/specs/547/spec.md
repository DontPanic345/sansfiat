# #547 A clan is won by the warrior who stands on it

## What it delivers

Clans are won by armies, not by paint. At the end of a turn, a civ's army that stands on a clan's
home, with no other civ's army there, acts on every clan living there: an unaligned clan becomes
the army's civ's, and a rival's clan becomes unaligned. So a rival's clan takes two turns. A clan
stays its civ's after the army leaves. Claiming land no longer makes a clan anyone's, and Standing
counts a civ's aligned clans and its units, not the unaligned people on its land. The planner wins
clans and defends its own by the new rule. The page, the text view and `game.inspect` show each
clan's civ and the civ that freed it. Two stage tests show the rules. `sweep --judge` gains the
Reach player as a fourth control, so the PR can show that the M5 retro's two-rule exploit (four
warriors at home and the claim the Reach line names) no longer runs away with the game.

## Shape and why

Easel and Canvas, as the piece says. The rules, the views and the control are settled and can be
built to an exact done. What can't be settled here is the important part: whether the planner
plays the new rule well, and whether the game the rule makes has doubt in it. That is judged on the
retro maps and by eye, so it is one Opus canvas on top of three easels.

- **build-1 (easel): the Reach control.** `script::Reach`, a fourth led run in the sweep, and each
  civ's row. Run first, on the rules as main has them, so its sweep is the control.
- **build-2 (easel): the rule.** Whose a clan is, Standing, the events, the judge's land parts, the
  two stage tests, the save version, and every test the rule breaks.
- **build-3 (easel): what the player sees.** The Reach line, the text view, the page's clan panel
  and feed, `game.inspect`, and a page script.
- **build-4 (canvas): the planner and the proof.** The AI wins and defends clans; the sweep against
  the control; the mechanic confirmed on the page and on a real map. It may change the easels.

## The question, the scores and the control

The piece asks a question of **Doubt** and **Standing** (`docs/process.md`, Scores). The answer is
evidence for the merge verdict, not a gate.

- **The control** is main's sweep with the Reach player run on main. build-1 runs
  `sansfiat sweep --judge --json` with the Reach control on the rules as main has them, before any
  rule changes, into `relay/specs/547/judge-main.json`, and the text into `judge-main.txt`. Its
  Reach rows should land near the M5 retro's `reach.py` games (Red: 89.5% on small 2, 51.7% on
  small 6, 51.9% on medium 8; AI-led 33.8%, 26.7%, 16.3%). The script and the CLI aren't the same
  player in every detail, so a gap of a few points is fine. A gap of tens of points is a fault in
  the port, and build-1 finds it.
- **The rule's own run.** build-2 runs the sweep once the rule is in, with today's planner, into
  `judge-rule.json` / `judge-rule.txt`. That is the canvas's starting point.
- **The piece's run.** build-4 runs it at the end into `judge-piece.json` / `judge-piece.txt`, and
  writes `relay/specs/547/evidence.md`: the tables below, main against the piece.

What the PR gives, beside main's numbers:

| Score | Measure |
|---|---|
| Standing | Each civ's row: its Standing and place at the end led by Reach, led by the planner, led idle, and watched (every civ on the AI). The mean of each over the 21 civs. The three named Reach games (small 2, small 6, medium 8, Red) against main's. |
| Doubt | Watched: lead changes and spread at +200 (`total doubt`). Led: how often the led civ's place changed, and lead changes, for the planner, idle and Reach. The Reach games' lead changes (main: 0) and the rival tiles taken on medium 8 (main: none in 250 turns). Games ended early, capitals fallen. |
| Motion | Clans won by an army, freed by an army, joined by leaning, and left, over the seven maps (`total motion`, with the land-join count replaced: build-2). |
| Health | Pre-games by centres 7 of 7, panics 0, digest mismatches 0. |

What would show the piece did what it set out to do (build-4 reads these; none is a pass mark):
the Reach player no longer ends far ahead of the planner on the same civ; the planner-led civ ends
ahead of its idle self on at least as many civs as on main (15 of 21) and ahead of the Reach player
on most; clans change hands by armies on every map, both ways (won and freed); the watched games'
doubt is no lower than main's (lead changes 14, spread at +200 0.261).

## The rule (build-2)

A new `TURN` step, `win`, right after `claim`, in `leaning.rs` (whose a clan is), with `Config.fight`
on and in `Phase::Main`:

1. For each army (a camp, never a scout) with people, its tile is `u.home`. The army acts on that
   tile when no unit of another civ's army stands on or holds it (`u.home == tile` or
   `u.held()` contains it, as `claim::step`'s `army_of` reads it). Several armies of one civ on a
   tile act once. Only the army's own tile counts, not the rest of its zone.
2. On a tile it acts on, in clan id order, each clan whose `home` is the tile:
   - **unaligned:** joins the army's civ (`come`, by `By::Army`: "won by Red's army"),
     `ClanJoined`, the civ's `joined` counted;
   - **a rival's:** becomes unaligned. Its leanings and gifts are cleared and `drawn` reset (else
     the next `lean` step would join it straight back to its old civ). It records
     `freed: Some(Freed { by, from, turn })`. Emits a new `EventKind::ClanFreed` (`civ`: the civ it
     left, `other`: the army's civ, `clan`), notes the clan and both civs ("Red's army freed it from
     Blue: one more turn and it is Red's");
   - **the army's own civ's:** stays as it is;
   - **a civ's own clan** (`civs::is_civ_clan`): never acts on it. It goes only with its capital,
     whose fall is its own rule.
3. `Clan.freed` is saved state (`#[serde(default)]`), cleared whenever the clan joins any civ. It
   is a record for the views. The second turn needs no memory: it finds an unaligned clan, so any
   civ's army standing there alone wins it, the freeing civ's or a third's.

What goes:

- `leaning::land` as a turn rule: its calls in the `lean` step, `claim::step`, `settle.rs` and
  `orders.rs` (the claim order) go. A clan no longer changes civ with its tile.
- `By::Land` becomes `By::Army`. The page's feed says army, gifts or trade.
- `stats::Parts.land` goes. `standing_parts` either keeps one part or becomes `standing` alone;
  what it feeds follows: the judge's `land_200` and `on_land_200`, `SoloGain.land`, the civ panel's
  Standing tooltip (`web/src/lib.rs`), `sweep_text.rs`. The motion line's "on a civ's land after N
  turns there" becomes clans won by an army and clans freed.

What stays:

- Founding (`civs::found`): a clan whose home is on a civ's first claim joins it quietly at founding,
  as founding.md Decided 3 has it. Keep that as a founding-only call (decision 2).
- Leaning: `lean` fades leanings, joins an unaligned clan to the civ it leans to most wherever its
  home is, and a civ's clan whose home is off its civ's land, drawn to a rival for `leave_run`
  turns, leaves for it. A civ's clan whose home is on its own land doesn't leave by leaning. The
  numbers don't change.
- A capital's fall makes its civ's clans unaligned, as now. Since `win` runs after the fall (in
  `units`), the army on a fallen capital wins the clans living there that turn.

`SAVE_VERSION` and `cli/tests/save.rs` pins move.

## The stage tests (build-2)

Two tests in `core/stage/`, listed in `LIST` after the existing ones, each running in well under a
second with no AI. Pattern: `relay/specs/546/gen-combat.py` and `gen-land.py`, and `stagegen.py`.
Feed the clans and stores as `relay/specs/546/notes.md` says (a bare clan starves).

- `army-wins-a-clan`: Red's army walks onto an unaligned clan's home and wins it at the end of that
  turn; it walks off and the clan stays Red's for the rest of the test. Blue's army walks onto a clan
  of Red's: unaligned at the end of the first turn there, Blue's at the end of the second. A claim
  of Red's covering a second unaligned clan's home leaves it unaligned. Holds use `clanCiv` and
  `events` (`clanJoined`, `clanFreed`).
- `nobody-wins-a-shared-home`: Red's and Blue's armies stand on one unaligned clan's home (they
  fight; equal sizes, packs full, ending before either breaks), and the clan stays unaligned every
  turn. Gold's scout stands on another unaligned clan's home and it stays unaligned. Then Blue
  leaves, and the clan is Red's the turn after.

A fact the tests need (e.g. a clan's `freed`) may be added to `stage_fact.rs` in its shape.

The tests' claims, for the Tests screen:

- army-wins-a-clan: "An army that ends its turn on an unaligned clan's home wins it, and the clan
  stays when the army leaves; a rival's clan takes two turns: freed, then won."
- nobody-wins-a-shared-home: "A clan's home that two civs' armies stand on, or a scout stands on,
  goes to nobody."

## What the player sees (build-3)

- **The Reach line** (`outlook.rs`, page.md Decided 4). Its claim part (b) brought a clan by paint;
  that is gone. (b) becomes the nearest clan not the civ's that one of its armies can walk to: the
  clan, its home, its people, whether it's unaligned (one turn) or a rival's (two), the army and its
  `move` order; with no army, it says raising one at the capital is what would. The gift part (a) and
  the rival-land part (c) stay. `outlook::claim_to` stays as a function: the Reach control uses it.
- **The text view** (`cli/src/view.rs`, `view_land.rs`): the clans line drops "(a home on your land
  makes a clan yours)" and says an army that ends its turn on a clan's home wins it; "the claim in
  reach ... brings clan N" goes (a claim brings no clan). The clan rows give each clan's civ. A clan
  the led civ freed this turn says "freed by your army: one more turn here makes it yours"; one a
  rival freed from you says so.
- **The page:** `web/src/lib.rs` passes `freed` in a clan's view. `panels.js`'s `whose` says why a
  clan is whose by the new rule ("won by Red's army", or by gifts or trade, or Red's own clan; an
  unaligned clan: "an army that ends its turn on its home wins it; it also joins the civ it leans to
  most"). A clan freed this turn by the led civ shows "Freed by your army: one more turn makes it
  yours", in its doing line. The feed words `ClanFreed`, and it is an alert for the civ that lost the
  clan. The map's clan colour is its civ's, pale for unaligned, as today.
- **`game.inspect`** gives a clan's `civ` and its `freed` (saved state, so it comes as saved).
- **A page script**, `www/play/clans.mjs` or a new `www/play/win.mjs` in `all.mjs`: on a staged map,
  the led civ's army is ordered onto an unaligned clan's home with Move to…; after End turn the clan
  is the civ's in `game.view()` and in the panel; then onto a rival's clan: after one turn it is
  unaligned and its panel says one more turn makes it yours; after the second it is the led civ's.

## The planner (build-4, the canvas)

`units/ai.rs` is 631 lines; the planner's clan work goes in a new **`units/ai_clans.rs`**, which
`direct` and `muster` call. What it must do, by the rule (the how is the canvas's):

- **Take clans.** Choose clan homes to stand on by what they're worth (people, unaligned in one turn
  or a rival's in two) against the walk, the pack and the risk. Today's `raid` aims at a rival's
  land, a clan's home first; land no longer wins a clan.
- **Defend clans.** A rival army on or marching to one of its clans' homes is a threat as one on its
  land is today. A clan a rival freed is retaken in one turn by any army of its civ that stands there.
- **Use its armies.** How many armies and how big (today's cap is `PLAN.party` while no rival is
  near) is the canvas's to decide, if the rule asks for more than one party sweeping clans.
- The claim plan (`claim_plan`) widens toward clans' homes. Land no longer wins a clan, but claiming
  is out of scope: change it only if the planner plays worse for it, and say why.

Every number goes in `data/units.rs` (`PLAN`) with a `note`.

## Decisions

1. "No army of another civ on that tile" reads as no unit of a rival army standing on the tile or
   holding it in its zone (`u.home` or `u.held()`), as `claim::step` reads a tile's holder. A rival's
   zone puts its people on the tile (war.md §2.3), so a tile in it is shared.
2. Founding keeps founding.md Decided 3: a clan whose home is on a civ's first claim is the civ's
   from the pick. The piece replaces clans.md Decided 2 and war.md Decided 4, a turn rule, and not
   the founding rule. Keeping it leaves the pick's Standing as it is.
3. A freed clan's leanings and gifts are cleared, as a fallen civ's clans' are. Otherwise its
   leaning to its old civ (at `LEANING.join`) would join it back in the next `lean` step, before the
   army's second turn.
4. A civ's own clan is never freed or won by an army. It goes with its capital, by the fall's rule.
5. `win` runs with `Config.fight` on, as taking land does. With fight off (the no-fight control),
   clans join only by leaning.
6. `win` runs after `claim` at the end of the turn, so the army on a capital that fell this turn
   wins the clans living there that turn: the fall made them unaligned.
7. A civ's clan off its civ's land still leaves by leaning, as clans.md Decided 3 has it; one on its
   civ's land doesn't. "It changes only when a rival's army stands on it, when it leans and joins as
   below, or when its civ falls" is read to cover leaving by leaning.
8. The Reach control is the M5 retro's two rules, fixed: raise one warrior while the civ's armies on
   the capital have fewer than 4 people (into its lowest-id army the order accepts, else a new army
   at the capital), and each turn send its claim with `outlook::claim_to`'s tiles added. It is the
   same player on main and on the branch, so the change in its Standing is the rule's. On the branch
   the claim no longer brings clans, which is the point.
9. "Each civ's row gives its Standing and place beside the AI's, idle's and the piece's" reads as:
   for each civ of each map, Standing and place at the end led by Reach, led by the planner, led idle,
   and watched. The watched game is the piece's own run.
10. The Reach line's claim part goes and an army part takes it (page.md Decided 4: it names what
    brings a clan, and a claim no longer does).
11. `ClanFreed` is an alert for the civ that lost the clan: it is that civ's trouble (page.md §2.4).

## Left unsettled

- **The planner's play** (build-4): which clans to take and defend, how many armies, and its
  numbers. Proved on the sweep against the control and on one played game.
- **Whether the rule makes doubt** (build-4): read in the sweep. If the planner can't make the rule
  play well, build-4 says what it found, with the numbers. Changing the rule is the owner's.

## For the play step and the review

**Play:** small 2, Red, on the page or with `sansfiat play`: the map where the Reach exploit was
strongest (89.5%) and rivals are near. Play to about +60: win unaligned clans with a warrior, free
a rival's clan and take it, and watch the AI answer. Then the Reach rules for 50 turns, and see that
the claim brings nothing.

**The review** reads `evidence.md` and the three sweeps; runs the two stage tests and the page
script; plays small 2 as Red for 20 turns with `sansfiat play`, ordering one army onto a clan; reads
the planner's notes in one AI game (`sansfiat inspect` on an army) to see it chose its clans; and
adds the decisions the owner should see to clans.md, war.md, vision.md and page.md's Decided
ledgers (the new rule replaces clans.md Decided 2 and war.md Decided 4; vision Decided 1 loses
nothing, since it already counts clans and units). The PR gives Standing and doubt beside main's.
