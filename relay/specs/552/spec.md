# #552 The page, played: spec

## What it delivers

Every lever on the page shows what it did, or says why it did nothing and where it could. The gift is given at every
market the civ has a store at. The view says what filled and spent each store last turn. Alerts are the led civ's own.
Two 100-turn games are played through the page, and the worst of what they show is fixed.

`probe.md` holds what main does: both maps pressed lever by lever, the gift's reach on eight maps, and the baselines.

## Shape: Easel and Canvas

The piece suggests Clay and Kiln: play, then fix. This spec has played (`probe.md`), so the faults and the Decided lines
are settled work with an exact done. What stays open is how a whole game feels once they are in, and that sits on top.

| Step | Part | Holds |
|---|---|---|
| build-1 | easel | the engine: gifts, the store's ledger, alerts, the words, the text view, the sweep |
| build-2 | easel | the page: each lever's result, with a script each |
| build-3 | canvas | the two played games, and the worst they show, fixed |

**The crew's play step** plays small 2 as Red (civ 1), one map, through the page driver (`www/play/live.mjs` and `live.sh`), not the text
view, since the page is the piece. That is the map and civ of M5's play check and of #338's play step, so AC4 is read there like for like, and
the gift at settlements reaches clans there. It saves its files in `play/` as build-3's are named and adds its row to `play/decisions.md` with
`play/count.py`. Red falls at +41 there to an idle player, so it keeps an army home.

## Settled

1. **The gift** is one number a civ gives a turn, shared over the markets of its capital and its settlements by the people
   there who aren't the civ's, a starving clan's counting five times, as they do inside one market. What a store can't
   give passes on to the civ's later markets. Each store gives from its own food.
2. **Units before gifts.** A store holds back from the gift what its units will draw this turn; the capital also holds
   back its keep. So a keep of 0 no longer gives away an army's food. A scout's draw is two turns' eating, or a quarter pack on an errand, never
   its whole pack. The capital posts to its market only past the
   same amount; a settlement's store still posts nothing.
3. **A gift that reaches nobody** names the market nearest any of the civ's stores where a clan that isn't the civ's
   trades, with the steps, the store they are counted from, and the clans there. A rival's market counts.
4. **The ledger**: for each store, last turn's levy, market, gift, armies, scouts, pay, raises, pack animals, spoiling and
   what was over the cap. It adds up to the change in the store, good by good, and a test holds it to that.
5. **Alerts** (the table is in `build-1.md`): the led civ's own losses, hunger, cut lines and fights, and a clan on the led
   civ's land that a rival wins. What the led civ gains, and what rivals do to each other, goes to the feed.
6. **Words.** `Clan 317, daughter of clan 59, founds Red's settlement at (3, 4)`. `settles` is only the way of life.
7. **A raise** shows, before Go, the attack and defence it adds and how much of that is obsidian. An army's Attack and
   Defence rows come from the fight's own rule: today the page leaves the obsidian edge out.
8. **Turns beside days** wherever the page gives a march or a scout's route.
9. **Cues before a loss**: the Reach line says when the clan it names is underfed; Move here says what the line would
   carry there against what the army eats; an army whose last warrior starves is an alert of its own.

## Left open, held by build-3

- Which faults a player meets in a whole game beyond `probe.md`'s, which are worst, and how each is best shown.
- Whether the panel's rows and buttons still read at laptop size once build-2's rows are in.
- Whether orders per hundred turns and levers repeated rise. Nobody can promise that before the game is played.

## Decisions the piece left open

1. **Design says "The fill order shows greyed, with the reason, when the store holds no salt."** There is no Fill order:
   #356's rework replaced it with pay an army's civ carries to a market for it, and new levers are out of scope. The army's
   panel says it in Fill's place: a Pay row that reads `none`, with the reason, when the store it draws on holds no salt.
2. **"Shows a result"** means one of two things: something on the page changes and names the lever's effect within the
   turns it takes, or the button is greyed with a reason that says what would let it act. Pillage passes by its reason,
   since it waits for armies abroad.
3. **The herds map** is medium 9, led as Red: 20 herding clans on the AI, and obsidian beside the capital.
4. **Small 61288 is led as Gold**, the civ #338 led there, so AC4's comparison is on one map and civ.
5. **AC4 is read on each earlier play's own map and civ.** "The page play in #338" is both of its games: small 61288 as Gold (57.4 orders per 100,
   4 levers repeated) and its play step's small 2 as Red (101.0 and 3), the number #338 itself set beside its control. Build-3 plays the first and
   the play step the second. 83% of the 101 were claims, when a claim brought a clan by itself, so that figure may not be passed; if it isn't, the
   line is `partly` met and the review says why. Nobody pads orders to pass it.
6. **A fall of another civ's capital, and a clan or tile the led civ wins, stop being alerts.** They are in the feed. The
   end of the game shows its own screen.

## Ideas taken

- **Armies starve silently during long marches**: settled 8 and 9.
- **Won far clans starve and shed people**: the cue before the win (settled 9). The rule that they starve is unchanged.

Left: the mutants workflow, the two on herds, and the lone rider. Each asks for a rule or a permission.

## What spec-review changed

It ran the gift's rules as a prototype on the eight maps (`probe.md`, last section) and changed the plan where the run said so: the scout's draw,
D2's fail line, the play step's map, AC4's reading, and one sweep in place of two.
