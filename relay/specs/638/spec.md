# #638 A clan is won by the warrior who stands on it

## What it delivers

A clan's civ changes when an army stands on its home, not when a claim covers it. At the end of a
turn, a civ's army alone on a clan's home tile wins every unaligned clan living there and frees
every rival's clan there (it goes unaligned, marked with the civ that freed it). Winning a rival's
clan takes two turns. An aligned clan stays aligned until a rival army stands on it, it leans away,
or its civ falls. Standing is aligned clans and units, nothing for land. The text view, the page
and `game.inspect` say whose each clan is and when one more turn wins a freed clan; the Reach line
names the army that can win the nearest clan. The AI raises small armies to win clans and answers a
rival's army on its own. The judge plays the Reach player beside the AI and idle.

## Shape and why

Easel and Canvas, as the issue suggests. The rule, its words and the judge are settled down to their
words and orders (below), so three easels by the ladder build them. What is not settled is the AI:
which clans to take, which to defend, how many armies to raise for it. That is judged only on the
retro maps, by watching the AI play and reading it beside the Reach player, so it is the canvas, on
Opus. A last easel, after the canvas, takes the long runs: the sweep against the base, and the
readings each line's check names.

| Step | Part | What |
|---|---|---|
| build-1 | easel | The rule: the `win` step, `Clan.freed`, the events, Standing without land, the claim no longer joining, `inspect`, two stage tests, every test and pin the rule moves |
| build-2 | easel | The views: the Reach line's army, the text view's clan lines, the page's clan panel, feed words, map and `won.mjs` |
| build-3 | easel | The judge: the Reach player (`script::Reach`), `story reach`, the sweep's fourth control and the clan-change counts |
| build-4 | canvas | The AI: `units/ai.rs` plays for clans by the new rule, proved on the retro maps |
| build-5 | easel | The readings: the sweep against the base, the page on small 2, each line's support |

The canvas comes after the judge so it can read the AI beside the Reach player with `story reach`
and `judge` on one map at a time (2 s a small game), and before the last easel so the sweep reads
the finished AI.

## The rule (settled)

1. **The `win` step** runs after `claim` in `TURN` (`world.rs`), so it reads the tile after every
   march, fight, retreat, surrender, capital's fall and taking. Its module is `core/src/won.rs`
   (whose a clan is by armies; `leaning.rs` stays whose a clan is by leaning). For each land tile
   where armies (`UnitKind::Camp`, people above `EPS`) stand, by `u.home` alone, all of one civ:
   every clan whose `home` is the tile, in id order,
   - unaligned: joins the civ (`ClanJoined`, `By::Army`), its leaning set to `{civ: LEANING.join}`,
     gifts cleared, `drawn` 0, `freed` cleared — as `leaning::come` does it, which the step reuses;
   - a rival's: goes unaligned (`ClanFreed`, new `EventKind`, `civ` the freer, `other` the civ it
     left), its leanings and gifts cleared, `drawn` 0, `freed = Some(civ)`;
   - the civ's own: nothing.
   Nothing before `Phase::Main` or once a civ `is_out()`. A tile with armies of two civs, or only a
   scout, does nothing. A zone's other tiles do nothing, and a rival's zone over the tile does not
   block (only an army standing there does).
2. **Freed.** `Clan.freed: Option<u32>`, the civ whose army freed it, kept until it joins a civ by
   any way, saved (a `SAVE_VERSION` bump). A daughter starts with `freed: None`.
3. **The claim no longer joins.** `leaning::land` goes from `lean`, from the claim order
   (`orders.rs`), from `claim::step` and from `settle.rs`. A clan on a civ's land joins or leaves
   only by an army, by leaning or by a fall. Founding keeps its join (below, D-3), as a
   founding-only function in `civs.rs` or `leaning.rs` named for it.
4. **Leaning stays**: an unaligned clan, freed or not, wherever its home, joins the civ it leans to
   most at `LEANING.join`; a civ's clan off its civ's land leaves when drawn `leave_run` turns.
   Clearing a freed clan's leanings is what stops its old civ taking it straight back by leaning in
   the next `lean` step, before the army's second turn.
5. **Standing**: `stats::Parts` loses `land`; `standing_parts` counts aligned clans and units over
   every clan and unit. Every reader (`judge.rs`, `sweep_text.rs`, `sweep_total.rs`, `web/src/lib.rs`'s
   `standing_land`, the page's Standing tooltip) loses its land part. `docs/process.md`'s Standing
   line is the owner's to reword; the review notes it.
6. **`By::Army`**, worded "won by {civ}'s army standing on its home"; `By::Land` goes once nothing
   emits it (old saves fail with their version, page.md D-5.2).
7. **`inspect`**: a clan's JSON has `civ` and `freed` (the clan's own, from `json!(c)`); the extra
   field that is the tile's civ is renamed `land`, so `civ` means one thing.

## The views (settled)

- **The Reach line** (`outlook.rs`, page.md D4): its claim part (b) becomes an army part: the clan
  not the civ's that one of its armies can win soonest. The armies are every army but the one
  holding the capital (the largest army whose home is the capital, ties to the lower id). The key
  is steps from the army to the clan's home, plus one for a rival's clan (a second turn), then the
  lower home, then the lower clan id; only a home the army can reach (`units::paths::reaches`) and
  where no rival army stands. It names the army, the clan, its people and its order
  (`{"type":"move","unit":U,"to":T}`). With no such army it names the clan nearest the capital and
  the order to raise one warrior (`{"type":"raise","n":1}`). The gift (a) and a rival's tile (c)
  stay. Its words: "army 812 to (-3, -5): wins clan 429, 6.2 people" / "frees Blue's clan 48 (one
  more turn makes it yours)" / "raise a warrior to win clan 429 at (-3, -5)".
- **The text view**: each clan line says whose it is and why ("yours: won by your army on turn
  290", "yours since founding", "won by gifts"), the unaligned list says "freed by you on turn N:
  an army of yours ending a turn on its home makes it yours" for a clan the led civ freed, or
  "freed from you by Blue on turn N: your army there wins it back" for a clan Blue freed from the
  led civ. These clans are listed even outside market reach. The wording "a home on your land makes
  a clan yours" and "or at once when your claim covers their home" goes, with the claim order's
  "a clan whose home is on it is no longer yours" and "brings clan N". A clan's reason for its civ
  comes from its latest alignment event. A direct transfer by leaning records `ClanLeft` with the
  joining civ in `other`, so it supplies the reason along with `ClanJoined`. The fallback is founding.
- **The page**: the clan panel's `whose` line says the same as the text view, from the view's
  `freed` and the clan's latest join; a freed clan shows a line "Freed by you: one more turn with
  an army on its home makes it yours" (or "Freed by Blue: …makes it Blue's" for a rival). The
  feed words `ClanFreed` for both civs; for the led civ's own clan freed it is an alert. The map
  keeps page.md D6: a freed clan is unaligned, so its cloth is pale; it adds no new mark. The
  Reach tooltip loses "a claim that joins a clan's home" for "an army that ends its turn on a
  clan's home".

## The judge (settled)

- **The Reach player** (`script::Reach`, beside `Auto`), the two rules of
  `relay/retro/m5/game/reach.py` on the new Reach line: (1) while the army holding its capital has
  under 4 warriors (or there is none), raise one into it (`into` that army, else a new army at the
  capital); (2) give the order the Reach line's army part names (the move or the raise). Refusals
  are ignored. No gift, claim or other order.
- **`sansfiat story reach --seed N --size S --civ K --save F`** plays it on a retro map to the end,
  for `judge F` and `play --game F`.
- **The sweep's fourth control**: `sweep_led.rs` plays each civ led by Reach beside the AI-led and
  idle games. Each civ's row gives Standing and place at the end for Reach, the AI-led game, idle,
  and the unled game (every civ on the AI, the piece's own run). Totals add Reach's doubt, ends and
  Standing as the others have them. JSON carries the same.
- **Clan motion**: the judge counts, per civ through +200 or the last judged turn if earlier,
  clans won by army, freed by its armies, freed from it by a rival, and joined by gift or trade.
  Direct transfers by leaning count for the receiving civ. The sweep compares the all-AI game
  to the no-army control, and the game judge compares the save to the same map on the AI.
  This is the Motion score for the piece.

## The AI (unsettled: the canvas)

The planner (`units/ai.rs`, `PLAN` in `data/units.rs`) plays by the new rule and chooses well which
clans to take and which to defend. What it must do, the canvas chooses how:

- **Take**: win unaligned clans worth the walk (people against turns, near its stores so the line
  feeds the army), and free rival clans when the rival can't answer in time. It may raise more than
  one army: a small party per target is how a player wins several clans at once. Raising is
  Standing-neutral; the cost is food and the people's work.
- **Defend**: a rival army on one of its clans' homes, or freeing one, is answered: an army that can
  reach it stands there (the tile is then contested and aligns nobody; the armies fight) or wins the
  freed clan back the turn the rival leaves. A clan worth more is defended first.
- **Keep the rest**: holding the capital, feeding armies, taking a capital it outweighs, as now.
  `claim_plan` widens towards clans' homes only because that once won them; the canvas may change
  what the claim aims at (the claim's rules are out of scope; the planner's use of them isn't).

What proves it (the canvas's own reading, one game a map, no sweep): on every retro map, all on the
AI, 200 turns past the pick, each surviving civ wins clans by army, frees rivals' clans and answers
its own freed clans; clan motion is of the order of the base's (`base.md`: 19 to 57 changes a game);
and on at least small 2, small 6 and medium 8 (the three maps the m5 retro read the Reach player
on) the AI-led civ ends above idle and the Reach player's lead over the AI-led civ is smaller than
on the base (89.5% / 33.8%, 51.7% / 26.7%, 51.9% / 16.3%). The canvas reports what it got, map by
map, in `relay/specs/638/canvas.md`.

## The checks the review runs

`checks.md` holds every owner line with its page check, support and met. The review plays
`www/play/won.mjs` (build-2) and the small 2 page script of build-5
(`relay/specs/638/page-small2.mjs`), reads `readings.md` (build-5) and may run `sweep --judge`
once. The play step, if the crew adds one, plays **small 2 as Red**: at the pick the unaligned
clans 429, 10 and 56 live a few steps off Red's claim, and Blue's capital is 11 steps away with its
clans between, so both rules bite inside 20 turns.

## Decisions (the piece left open)

- D-1. The `win` step runs after `claim`, at the very end of the units' turn: "the end of a turn" is
  after fighting, so a side beaten off the tile that turn doesn't block, and a capital that falls
  leaves its clans unaligned for the taking army to win the same turn.
- D-2. "An army on that tile" is an army whose `home` is the tile; a zone neither wins nor blocks.
- D-3. Design says (founding.md Decided 3) a clan whose home is on a civ's first claim is that
  civ's from the pick. The piece doesn't replace that line, so founding keeps its land join. Without
  it a civ founds with about 40% fewer clans (`base.md`) and the pick's cards change, which is the
  opening's piece, not this one.
- D-4. Freeing clears a clan's leanings and gifts, so its old civ can't lean it straight back before
  the army's second turn; it leans afresh from nothing.
- D-5. Design says (page.md D4) the Reach line names the nearest claim, gift or army that brings a
  clan; a claim no longer brings one, so its claim part names the army that can win the nearest
  clan, leaving out the army holding the capital.
- D-6. The Reach player is the two rules of `reach.py` on the new Reach line (keep four warriors on
  the capital; give the order the Reach line names), built in Rust as `script::Reach` so the sweep
  runs it without the text view.
- D-7. "Beside the AI's, idle's and the piece's" reads as: Reach-led, AI-led, idle-led, and the
  unled game of the piece's build. The base's figures come from a base sweep (`judge --compare`).
- D-8. A clan's civ is shown as before (its colour on the map); the freed state is unaligned with
  the freer named, on the panel, the text view, the feed and `inspect`, and adds no map mark.
- D-9. The `win` step acts on a civ's own clan too (the capital's clan, a settlement's founder): an
  army alone on a capital is a fall already, and a settlement's own clan can be freed like any.

## Left unsettled

- The AI's choices and their `PLAN` numbers: build-4.
- Whether the Reach line's key (steps, plus one for a rival's clan) is the right advice is judged in
  build-4's games; the canvas may change it and says so.
