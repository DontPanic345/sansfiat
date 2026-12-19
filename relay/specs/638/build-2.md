# #638 build-2 (easel): the views

build-1 made a clan won by the army that stands on its home (`core/src/won.rs`, the `win` step after
`claim`), added `Clan.freed`, `EventKind::ClanFreed` and `By::Army`, and took land out of Standing.
You make the player see it: the Reach line, the text view, the page and a touch-point script. Read
`relay/specs/638/spec.md`, The views: the words and orders there are settled. `engine/AGENTS.md`
is the map; build-1's summary and `relay/specs/638/notes.md` say what moved.

## What to build

1. **The Reach line** (`core/src/outlook.rs`): replace the claim part (b), `ClaimTo` and
   `claim_to`, with an army part, `ArmyClan` or so: of the civ's armies but the one holding its
   capital (the largest army whose `home` is the capital, ties to the lower id), the clan not the
   civ's whose home it can win soonest: key steps from the army to the home, plus 1 for a rival's
   clan, then the lower home tile, then the lower clan id; only homes the army reaches
   (`units::paths::reaches`, or the cheapest equivalent) where no rival army stands. It carries the
   army, the clan, its home, its people, whether it is a rival's (and whose), and the order. With
   no such army: the clan nearest the capital by the same key, and the raise order. Update the
   module doc, `Reach::any` and every reader (the text view's reach line and its legal-order lines,
   `web/src/lib.rs`'s `reach_line`). Words as spec.md has them.
2. **The text view** (`cli/src/view.rs`, `view_land.rs`): spec.md's text-view bullet. The clan
   lines say whose and why; the unaligned list marks a clan the led civ freed ("freed by you on turn
   N: an army of yours ending a turn on its home makes it yours"); a clan freed by a rival from the
   led civ is listed too ("freed from you by Blue on turn N: your army there wins it back"). Every
   claim-brings-a-clan word goes, including the claim order's legal-order lines. A CLI test of the
   freed line.
3. **The page** (`web/src/lib.rs` view, `www/model.js`, `www/panels.js`, the feed):
   - the view's clan row carries `freed` (and the turn, from the clan's latest `ClanFreed`), and
     the reason for its civ (`army`, `gift`, `trade`, `founding`);
   - the clan panel's `whose` line (`panels.js`) as spec.md says, with the freed line for a freed
     clan; its tooltip says the rule in a line;
   - the feed words `ClanFreed` for the led civ (its alert when its own clan is freed) and
     `ClanJoined` by army;
   - the Reach tooltip as spec.md says; the civ panel's Standing tooltip has no land part.
   The map adds nothing (spec D-8): check a freed clan draws pale.
4. **`www/play/won.mjs`**, a touch-point script in `all.mjs`, staged through `../play-stage.mjs`
   (add a stage there if needed): Red with an army a few tiles from an unaligned clan and a Blue
   clan, a Red scout, and a Blue army. It presses the page as a player: selects the army, Move to…
   the unaligned clan, ends turns, and checks the panel, the feed and `game.inspect` (civ Red);
   moves on to the Blue clan, ends one turn: freed line on the panel, `inspect` `civ: null, freed:
   Red`; ends another: Red's. Then Red's scout on a clan's home and a Red and a Blue army on one
   clan's home: unaligned after the turn. Exits non-zero on any miss.

`check.sh` whole, once, before you finish.

## What later steps rely on

- `outlook::reach(w, civ)`'s army part and its order: build-3's Reach player gives exactly that
  order; build-4 may change the key and says so.
- `won.mjs` is the page check the review presses.

## The lines you own (from `checks.md`, word for word)

- D7: The page and the text view show each clan's civ. A rival's clan that a warrior made unaligned
  this turn shows that one more turn makes it yours. `game.inspect` gives a clan's civ, and the
  civ that made it unaligned.
- Goal (its views): As a player, I win a clan by sending a warrior to stand on its home, and I can see on the page and in the text view which civ each clan belongs to and when one more turn will make a freed clan mine. The AI wins and defends clans the same way.
- AC4 (its words and the Reach line): Claiming land alone no longer makes a clan anyone's.

Their Page lines that name `won.mjs` are yours.

## Done

`check.sh` passes with `won.mjs` in `all.mjs`; on small 2 as Red at the pick, `sansfiat play`'s
reach line names a raise for clan 429 (or the nearest by the key), and no line of the text view
says a claim brings a clan.
