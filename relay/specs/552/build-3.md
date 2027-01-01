# #552 build-3 (canvas): the page, played

You play the page as a player, find what is worst about it, and fix that. The easels gave you gifts at every store, a ledger,
clean alerts and a result for each lever. You may change any of it. What you are after: at the end of a hundred turns a player
can say what each thing they did brought, and always has something worth doing next.

`probe.md` has what main showed and the baselines. Read both games of #338 in `relay/specs/338/play.md` and `faults.md`, and M5's
`relay/retro/m5/play.md`, for what earlier players met.

## The two games

| Game | Lead | Watch for |
|---|---|---|
| `small-61288` | Gold | its capital fell at +27 to an idle player and at +11 in #338's first game: keep an army home |
| `medium-9` | Red | herds, pack animals, horsemen, obsidian at (13, -9), and no visitors at the pick |

A lever at a settlement (Raise…, its gifts) needs one: post signposts early where a daughter would live. No AI civ on medium 9 founds one
by +100 on main, and Gold on small 61288 doesn't either.

Each runs 100 turns past the pick through `www/play/live.mjs`. Start the page in the background with its own `--dir`, then
`relay/specs/552/live.sh DIR` reads commands from stdin and prints only the lines that changed. Quote a tile named `#ID`. A capital that
falls ends the game: keep that save as `<map>-first` if it taught you something, and start again from the pick.

- Play to win. Before each decision write a line in the notes: what you saw on the page and why you do it. Never press a lever to raise
  the count; a lever you try to see its result is tried once, and the note says so.
- Read the page: the panel, the feed, the alerts, tooltips and screenshots. `inspect` explains a failure and is never evidence.
- Fix as you go or between games. A page fix keeps the save: save, rebuild, load. An engine fix that moves the digest bumps
  `SAVE_VERSION` and ends the game in hand, so gather those before the counted games start.
- The counted games end on a build with your fixes in, and both saves load on your last commit.

## What to fix

Rank what you met by what it cost the player, and fix the worst: at least the three worst, and any lever still without a
result. Each has a script in `www/play/` that fails without it. Candidates the spec's probe saw and left to your eye:

- At laptop size the civ's buttons sit under the fold of the panel (`probe/medium-9-red-t327.png`).
- A rival's army stood 4 steps from the capital for turns before it fell, and the first alert was the last fight. That is the led
  civ's trouble; when it is worth an alert is for you to judge.
- `people leave Red's clans` comes every other turn, small, with nothing to do about it.
- The Why list is mostly `posted its spare food` and `collected its levy`, which the ledger now says.
- The Reach line names one clan and stays on it while others would be better.
- A second Raise... at the capital makes a second army beside the first.

No new levers and no change to what an order does. A rule that needs changing is an idea or a `fix`, with its repro.
Where a file passes 600 lines, split it as the easels did.

## What you leave

- `play/`: for each game `<map>.json`, `<map>.live.jsonl` (never `.lines.jsonl`: `sansfiat judge` reads that name as its own),
  `<map>.notes.md`, and PNGs at the pick, about every 25 turns and at the end.
- `play/levers.md`, `play/alerts.md`, `play/decisions.md`, as `checks.md` AC1, AC3 and AC4 say. Build the counts from the files with a small script, kept as `play/count.py`:
  the play step after you plays small 2 as Red and adds its row with it.
- `canvas.md`: the faults ranked, each fixed (with its script) or left (with why), and before and after screenshots.
- `notes.md`: what the next builder should know.

If the orders or the levers repeated don't rise, say so plainly with what you think holds them down. No sweep and no long runs. Run `node
www/play/all.mjs` and `engine/check.sh` once each in the background before you finish. If the session runs short with one game
played, finish `pending` with its files committed and a note on where the next picks up.

## The lines you own (from `checks.md`)

### Goal

Every lever a player pulls on the page shows a result. The gift reaches clans at every market the civ has a store at, and when it reaches nobody it says where it could. The view says what spends the store. The alerts are the led civ's own. A session plays the page in Chrome for 100 turns, on small 61288 and on a map chosen for herds, and fixes the worst of what a player meets there.

- **Step:** build-3, on build-1 and build-2.
- **Page:** both games, with `play/levers.md` and the faults found and fixed in `canvas.md`.
- **Support:** the scripts under each line below; `node www/play/all.mjs`.
- **Met:** AC1 to AC5 are met. Not met: any lever in either game leaves a player unable to say what it did.

### AC1

In a 100-turn page play on small 61288 and on a herds map, each lever the page offers shows a result there. In M5's play check (`relay/retro/m5/play.md`), the gift gave 0.0 all game, the store sat near 50, and the army, scout and guard levers showed no result.

- **Step:** build-3.
- **Page:** `play/levers.md`: a row for each lever on each map: the turn it was pulled, what the page showed, and a screenshot or the line in the `.live.jsonl`. The levers are Raise… (warriors, archers, horsemen, a scout; at the capital, at a settlement, into an army), Gift, Keep, Claim, Unclaim, Signpost… and its removal; an army's Move to…, Stop, Paint and Unpaint (the guard), Undeploy, Forage, Pillage, Resupply, Auto-forage, Auto-supply, Pack animals, Disband; a scout's Move to…, Route from…, Route to…, Clear route, Disband.
- **Support:** `buttons.mjs` presses each button staged; `results.mjs` holds the results build-2 adds.
- **Met:** each row names a change on the page the lever caused, or the greyed button's reason and what would let it act. A lever one map never let act is pressed on the other, and the row says so; one that neither let act is named as unproved in play, with its staged script beside it, for the review to weigh. Not met: a lever live and pressed with nothing shown, or a row with `inspect` as its evidence.

### AC3

The page says what spent the store this turn, and its alerts are only the led civ's trouble or a rival's gain from its land.

- **Step:** build-1, build-2; seen over 100 turns in build-3.
- **Page:** `store.mjs`: after a turn that levied, gave, fed an army, raised and spoiled, the rows name each amount and their sum is the store's change. Every alert of both games is read against `build-1.md`'s table.
- **Support:** `core/tests/ledger.rs`: before + the ledger = after, good by good, for every store on small 2 over 60 turns. `core/tests/alerts.rs`: each row of the table. `play/alerts.md`: the alerts of both games by kind.
- **Met:** the amounts add up to the store's change, and no alert in either game is a rival's gain elsewhere or the led civ's own gain. Not met: food leaves with no line, or one such alert.

### AC4

Orders a player gives per hundred turns, and levers pulled more than once, rise against that check and the page play in #338 (decisions).

- **Step:** build-3 for its two games; the crew's play step for small 2 as Red, the map and civ of M5's check and of #338's play step.
- **Page:** the logs of the three saved games.
- **Support:** `play/decisions.md`: turns, orders by kind, orders per 100, the same without claims, and levers pulled more than once, beside `probe.md`'s baselines, counted as `sansfiat judge`'s `player orders` line counts, by its kinds. The play step's row is added by it or by the review.
- **Met:** each game passes both figures of its own map and civ: small 61288 as Gold, more than 57.4 orders per 100 and more than 4 levers repeated; small 2 as Red, more than M5's 16.4 and 2 and more than #338's 101.0 and 3. Medium 9 has no earlier play, so it passes M5's 16.4 and 2. Each order has its reason in the notes. Not met: any of these at or below, or reached by orders the notes give no reason for. A game that passes one baseline and not the other is `partly`, said plainly. The rate without claims explains a figure and never replaces it.

### AC5

Each fix has a page script, and the play is saved under the spec folder with screenshots.

- **Step:** build-2 and build-3.
- **Page:** `node www/play/all.mjs` passes with `gift.mjs`, `store.mjs`, `raise.mjs`, `results.mjs`, `alerts.mjs` and one for each fix of build-3.
- **Support:** `canvas.md` maps each fix to its script; `play/` holds each game's save, `.live.jsonl`, notes and PNGs.
- **Met:** every fix is named with a script that fails without it. Not met: a fix with no script, or a save that doesn't load.

### D7

The play is saved under the piece's spec folder, with screenshots, for the next page play to compare.

- **Step:** build-3.
- **Page:** `live.mjs load` opens both saves on the branch's build.
- **Support:** in `play/`, for each game: `<map>.json`, `<map>.live.jsonl`, `<map>.notes.md`, and PNGs at the pick, about every 25 turns and at the end; `decisions.md` in a table the next play can add a column to.
- **Met:** all are there and both saves load. Not met: a file missing.

### D8

The session presses only what a player can press, through `game.ui` and `page.press`. A debug control is allowed where a player has its equivalent on the page. `inspect` explains a failure; it is never the evidence for a pass.

- **Step:** build-3.
- **Page:** the commands in both `.live.jsonl` files.
- **Support:** a count of commands by kind in `play/levers.md`.
- **Met:** the world changed only by `press`, `button`, `stepper`, `click`, `right`, `drag`, `key`, `end`, `lead`; `inspect` appears only beside a failure and in no row's evidence. Not met: an `act` or an `eval` that orders, or an `inspect` cited for a pass.
