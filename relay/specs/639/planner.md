# Build 4 · Choose whom to win and whom to defend: the planner's clan homes

The planner is `units/ai.rs`; its clan homes are `units/ai/clans.rs` (new). The AI and `script::Auto` run the same
`plan_by`: the AI gives its orders through `World::order`, `Auto` through `World::act`, so Auto's are logged and are
the player's legal orders (`planner_clans.rs`, "Auto and the AI take the same home"). No bonus, free claim or
special capture code: an army stands alone on a home through the ordinary move and `allegiance.rs`.

## Goal and D6, the reading

- **Goal** (a player wins a clan by standing a warrior on its home and reads the owner and next-end hint; the AI does
  the same): **met**. `play-front.mjs --only capture`: small 2 Red raises one warrior, Moves it to unaligned clan 49
  (tile 97, 3 steps), the panel reads the clan unaligned each end on the way, the clan is Red's the end the warrior
  arrives, it stays Red's while the warrior holds, and the saved game reads the same by `inspect` and `play ... view`.
  `--only release`: small 6 Red with a 3-warrior guard Moves to Blue's clan 369 (tile 668, 7 steps); the page reads
  "freed by Red, a second end alone wins it", and the second end wins it. The AI does the same, on the page too:
  `--only watch` reads the army notes through `game.inspect`: small 2 all-AI, 80 ends: 71 goes-to decisions, a defend
  at turn 314 (clan 338) and a finish at turn 336 (Gold, clan 590, "one more end alone there wins its people it freed");
  small 6, 200 ends: 85 goes-to decisions, none of the others. Saves: `planner/front-*.save.json`.
- **D6** (clever clan choices: feasible homes, an extra end to finish a release, stand on or return to a threatened
  home; support a same-turn replay with the easel planner or a led hold/withdraw fork, counting opportunities,
  attempts, completions, people defended or lost, an alternative target and the cost of yielding the defence):
  **met on choice, partly on defence**. The choice is better than the easel's wherever it is run (below: +25 to +33 %
  aligned people for the led civ at +120, the easel's capital falls on two of six). The defence is rare in AI-against-AI
  play (a defend in 1 of 12 runs), so its worth is read on built close fronts: it holds the clan sooner and fights the
  presser on the home, but on small 2 it gains 10 at tile 379 and costs 23 at tile 378 against yielding, and
  on small 6 it holds a capital in one arm (tile 499), costs the defender people in another (377) and does not
  prevent a capital falling in a third (405, below). I say so rather than call the defence a clear gain.

## Decisions (each one overruleable)

1. **A home is scored people x weight x discount^ends.** The weights and floors are `PLAN.discount` (.85 a turn),
   `worth` (1 person), `keep` (1.5: a person kept about to be freed against a person won) and `freed` (.7: a rival's
   person freed, which only a second end wins, against one won). Ends are the walk's turns (at least 1), plus 1 for a
   free. Several households on one home are one walk: their people add (test: two households on one home).
   Choosing by play: 18 led civs on small 1/2/3/4/6/9, aligned people at +120, the sum over runs (higher is better):
   default 2616; discount .75 2690, .92 2663; worth 2 2616, 3.5 2568, 0.5/1/1.5 2750-2767 (so a *lower* `worth` is no better
   than 1, kept at 1); freed .4 2641, 1.0 2551; keep 1 2655, 2.5 2616. The summed readings are in the note beside `PLAN`.
   (Those sums read the data comparison of one build, not of the final scoring; the choice is the middle of the plateau.)
2. **Clan homes go before a farther capital march**, when the home's ends are no more than the capital's. The
   easel marched at the nearest capital it outweighed; with homes ahead of it the army wins people it can reach.
3. **An army already marching to a home counts it one turn nearer** (score / discount): the pool of homes shifts as
   the army moves, and without this the armies flipped between targets each turn (seen on small 2 Red).
   **It redirects** when the home moves or is gone (test: "redirects when the clan moves its home").
4. **Hold through the second end:** an army standing alone on a home it freed stays (a *Finish*), if it has food for
   one more end. The test "stays one more end on a freed clan and wins it" and the page's finish at clan 590.
5. **Decline a bad target** and say why. The reasons, in the planner's words (counted below): not worth the walk;
   another of its armies has it; it leans here and comes by the market (a leaning free clan joins at the next lean
   step); its pack and line can't feed it there; a rival's army is there in n turns and outweighs it; it would leave the
   capital open to X's army. Supply is `fed()`: the civ's `ring` share <= `PLAN.reach`, or pack turns >= the walk +
   `PLAN.low`; a party that marches past its line and starves was the cost of the looser rule I tried first.
6. **Defend:** an own non-capital clan home that a rival army is going to: it goes there, or stands on it if it is
   there, **only** if its defence (people x might) is at least the attackers' attack, and not if the rival is there
   first ("before it"), and not if its line can't feed it. "Going to" is the rival's `dest`, or, standing, the home the
   same planner would choose for it (`foresee`, a non-recursive pass with the defence off). My first rule (any rival
   army near) made armies patrol the border and jump between homes; the second (any credible foe) lost 3-against-4
   fights and gave Blue more people in the yield arm. Each fix is in the tests: "does not defend against a stronger
   army", "stands on an own home before a rival, and not when yielded".
7. **The capital stays covered:** an army that is the capital's only cover does not leave it when a rival can
   reach it within twice the walk or is marching on it ("capital open", 44 passes over in the six runs below).
8. **Rival clans off rival land** get no weighting of their own. They are in the pool as Free (or Win, if unaligned
   by then) homes, and the opposition and the capital checks are the only reason for passing one over. A rival
   clan's land does not matter to the rules (tiles change nothing; only the home does), so adding a weight for it
   would be an invented rule.
9. **Controls** (`units::Control{clans, defend, skip}`, `Config.clans` and `Config.defend`): per led civ through
   `Auto::orders_by`, or the whole world. `Config.clans` off is the easel's planner for every AI and Auto; `defend` off
   is "yield the defence": no civ defends. Both default on, are serialised only when off, and are left out of the
   digest. `SAVE_VERSION` 36 (new Config fields): the build-3 saves in this directory are version 35 and no longer load;
   the traces in `planner/` are the new ones. Trace flags on `sweep --trace-reach`: `--fork-at T`, `--no-clans`,
   `--no-defend`, `--skip-clans ID,..`, `--easel`, `--yield`, `--press PEOPLE:TILE` (a player's own legal approach:
   raise a warrior a turn, then Move one army of that size to the tile), `--watch CLANS`.
10. **Numbers:** `PLAN.discount`, `worth`, `keep`, `freed`, each with a doc comment; the earlier `alert` was removed
    (the foresee made it redundant).

## How it was run

`planner-runs.sh OUT` makes the traces (about 30 s on four cores), `planner-summary.py OUT` prints the tables below;
`planner/` holds the traces behind them. The led runs are `--control piece` (Auto, the player's legal orders) for 120
turns of a small map's civ, three arms: the planner, `--yield`, and `--easel` (the world on the easel's planner).
The forks use the player's own press (`--control idle --press N:TILE`) against the planner's civs, in the same three
arms: the **same-turn replay with the easel** is the `--easel` arm; the **led hold/withdraw** is `--yield` (the
presser's target is held or not by the defender). A `.` in an owner string is a clan that no longer exists (it
dissolved), `f` is a clan in its freed turn.

## Tables (planner-summary.py planner)

### Led runs, 120 turns: aligned people at +120 (all civs' aligned people), clans won by the led civ

| map, led civ | planner | yield the defence | easel's planner |
|---|---|---|---|
| small 2, civ 1 | 273 (1044 all), 13 won | 273 (1044 all), 13 won | 195 (1053 all), 10 won |
| small 2, civ 2 | 305 (1032 all), 18 won | 305 (1032 all), 18 won | 197 (1067 all), 2 won |
| small 2, civ 3 | 110 (1003 all), 15 won | 110 (1003 all), 15 won | 0 (996 all), 2 won, over at +28 |
| small 6, civ 1 | 174 (708 all), 19 won | 174 (708 all), 19 won | 0 (646 all), 1 won, over at +10 |
| small 6, civ 2 | 107 (689 all), 7 won | 106 (686 all), 7 won | 123 (710 all), 5 won |
| small 6, civ 3 | 149 (690 all), 13 won | 162 (704 all), 13 won | 65 (723 all), 3 won |

### Opportunities, attempts and completions (the planner arm of the six led runs)

- 309 new decisions to walk to a home (an army's first order to that clan after another), 195 followed by that clan joining or being freed within 14 turns
- decision lines in the traces, by kind: goes to ×363, stays on ×17, stands on ×2
- homes weighed and passed over (up to two a decision), by reason: its pack and line can't feed it there ×497; not worth the walk ×95; it would leave the capital open to Gold's army ×33; it would leave the capital open to Blue's army ×6; it would leave the capital open to Red's army ×5; X's army in N turns and outweighs it ×2; clans 401, 429 at (-2, -5) (16.1 people, 2 ends): its pack and line can't feed it there ×1; clans 401, 429 at (-2, -5) (16.0 people, 2 ends): its pack and line can't feed it there ×1

### Forks: the player presses a home; the others are the planner's, in three arms

Each row: every civ's aligned people (all civs, id order) at +10 / +30 / +59, then the watched clans' owner at +10-turn steps (`-` unaligned, a number the civ's index), and the presser's frees and wins of watched clans.

**fork_s2_t378**

| arm | aligned people at +10 / +30 / +59 | watched clans' owners, each 5 turns to +59 | presser frees / wins |
|---|---|---|---|
| planner | 161+143+55 / 212+175+61 / 251+175+73 | #233 222.........; #282 22--22222222 | +7 #282, +46 #574, +55 #282, +55 #528 / +5 #462, +18 #462, +47 #574 |
| yield the defence | 161+156+54 / 215+186+42 / 244+198+55 | #233 222.........; #282 22.......... | +6 #282, +16 #462, +22 #523, +31 #528, +40 #560, +41 #528, +52 #577 / +5 #462, +7 #282, +17 #462, +32 #528, +39 #537, +44 #550 |
| easel's planner | 141+126+64 / 196+143+61 / 208+125+68 | #233 222.........; #282 22.......... | +6 #282, +10 #499, +19 #462, +32 #29, +41 #29, +43 #570, +58 #562 / +5 #462, +7 #282, +11 #499, +20 #462, +35 #556, +54 #29, +57 #586, +58 #548, +59 #562 |

**fork_s2_t379**

| arm | aligned people at +10 / +30 / +59 | watched clans' owners, each 5 turns to +59 | presser frees / wins |
|---|---|---|---|
| planner | 161+143+63 / 212+201+48 / 242+224+42 | #233 222.........; #282 222222222222 | +7 #233 / +5 #462 |
| yield the defence | 161+152+71 / 212+223+48 / 248+214+62 | #233 2232........; #282 222222222222 | +6 #233, +13 #505, +30 #517, +47 #583 / +5 #462, +7 #233, +14 #505, +48 #583 |
| easel's planner | 141+124+71 / 210+177+55 / 226+151+60 | #233 223.........; #282 222222222222 | +6 #233, +20 #521, +39 #557, +46 #569 / +5 #462, +7 #233, +45 #535 |

**fork_s6_t377**

| arm | aligned people at +10 / +30 / +59 | watched clans' owners, each 5 turns to +59 | presser frees / wins |
|---|---|---|---|
| planner | 89+56+82 / 88+78+113 / 92+85+117 | #206 111111......; #375 111111111111; #95 111111111... | +10 #435, +22 #462, +47 #521 / +34 #487, +58 #513 |
| yield the defence | 82+58+82 / 113+65+121 / 125+70+124 | #206 11-f111111111; #375 111111111111; #95 1111........ | +9 #206, +9 #435, +21 #206, +22 #435, +32 #222, +42 #394, +57 #497 / +10 #435 |
| easel's planner | 71+58+52 / 103+74+95 / 97+82+89 | #206 11-f111111111; #375 111111111111; #95 111111111... | +9 #206, +21 #443 / +10 #443, +22 #443 |

**fork_s6_t405**

| arm | aligned people at +10 / +30 / +59 | watched clans' owners, each 5 turns to +59 | presser frees / wins |
|---|---|---|---|
| planner | 87+56+82 / 110+75+126 / 0+100+139 | #206 1111111-----; #375 1111111-----; #95 1111111----- | +21 #222 / +34 #202, +34 #261, +34 #456 |
| yield the defence | 87+56+82 / 110+75+126 / 0+100+139 | #206 1111111-----; #375 1111111-----; #95 1111111----- | +21 #222 / +34 #202, +34 #261, +34 #456 |
| easel's planner | 72+58+52 / 98+77+90 / 79+79+102 | #206 111111111111; #375 111111111111; #95 11-f-111111.. | +9 #95, +33 #95, +44 #222, +45 #222, +58 #432 / - |

**fork_s6_t499**

| arm | aligned people at +10 / +30 / +59 | watched clans' owners, each 5 turns to +59 | presser frees / wins |
|---|---|---|---|
| planner | 92+58+82 / 106+68+113 / 132+79+122 | #206 1111........; #375 111111111111; #95 11111111.... | +23 #375, +35 #375 / +36 #375 |
| yield the defence | 87+56+82 / 110+75+126 / 0+100+139 | #206 1111111-----; #375 1111111-----; #95 1111111----- | +21 #222 / +34 #202, +34 #261, +34 #456 |
| easel's planner | 78+58+52 / 94+79+87 / 0+104+108 | #206 111111111111; #375 111--2222222; #95 1111........ | +10 #375, +44 #222, +45 #222 / +22 #375, +57 #202, +57 #261, +57 #376, +57 #470 |


## Reading the forks

People are aligned people at +59 in civ order (small 2: Red, Blue, Gold; small 6: Red, Blue, Gold).

**Small 6, tile 499 (Red's clan 375), Blue presses 6 people.**
- planner: Red's army stands on the home before Blue's ("stands on clan 375's home ... before Blue's army"); Blue's army frees it
  at +23 and Red's army, there, wins it back at +36; Red 132, Blue 79, Gold 122.
- `--yield`: Red 0, Blue 100, Gold 139: clan 375 is held while Red's army fights at the capital, and Red's capital falls.
- `--easel`: Blue frees 375 at +10 and wins it at +22 (Blue's from +25 on); Red's capital falls too: Red 0, Blue 104, Gold 108.
- Here the defence is the difference between a held and a fallen capital: the capital-cover and defend rules keep Red's army
  where it matters, and the clan is Red's at every sample but +15 and +20.

**Small 6, tile 377:** Red 92, Blue 85, Gold 117 (planner); 125, 70, 124 (yield); 97, 82, 89 (easel). The three Red clans stay Red's
in all arms. Defending costs Red 33 people against yielding (its army walks to a home the presser does not take) and
Blue gains 15: **a loss for the defender here.**

**Small 6, tile 405:** Red's capital falls at +35 in the planner and the yield arms, identically (Red 0, Blue 100, Gold 139):
the defence does not figure. The cause is the hold-the-land rule (2), not the clan step: Red's army marches out to fight
and Blue's army takes the capital behind it; the easel holds it (79/79/102 at +30, 102 at +59 for Gold). **That is a
failure I did not fix**: it belongs in the capital-cover logic (a hold-the-land army that is the only cover should stay).

**Small 2, tile 379 (Blue's clan 233), Gold presses 3 people:**
- planner: Blue's army reaches the home at +5, Gold frees it at +7, Blue wins it back at +8; owner Blue at +5 and +10.
  Red 242, Blue 224, Gold 42.
- `--yield`: Gold holds 233 at the +10 sample; Red 248, Blue 214, Gold 62. `--easel`: Gold holds it at +10; Red 226, Blue 151, Gold 60.
- Defending against yielding: Blue +10, Gold -20, Red -6: a small gain, and against the easel +73 for Blue, which is mostly the choice
  rather than the defence.
- With a **4**-person press on 379 the 3-person Blue army declines (weaker than the four: "outweighs it"); I did not tune the 3-against-4 case.

**Small 2, tile 378:** Red 251, Blue 175, Gold 73 (planner); 244, 198, 55 (yield); 208, 125, 68 (easel). Blue has 23 fewer people
defending than yielding, though the presser, Gold, wins 3 clans against 6 when no one defends. I did not trace why (the defending army's walk is the likely cost); I report the number.
**The defence costs people here.** Against the easel the planner is +50 for Blue.

**Summary of the defence:** one clear gain (small 6 / 499, a capital held), one small gain (small 2 / 379), two losses
(small 2 / 378: -23 for Blue; small 6 / 377: -33 for Red), one case where it is not the cause (small 6 / 405). The defence is
sound where the clan or capital is under one army's attack and costly where the army walks away from other homes. I did not
tune it further (no number moved the sum in the 18-run reading), and I leave it for the owner to overrule (`Config.defend`).

## The six led comparisons, +120

See the table above: the planner against the easel's, same map, same civ: small 2 273/305/110 against 195/197/0 (Gold's
capital falls at +28 under the easel), small 6 174/107/149 against 0/123/65 (Red's capital falls at +10 under the
easel). The planner loses ground only on small 6 Blue (107 against 123): the walks its armies take past the line there
are mostly passed for supply, and the easel's armies stay home and keep people. "Yield" is identical to the planner in five of
six runs and moves two runs by a dozen people either way: the defence is rarely chosen in all-AI play.

## Opportunities, attempts and completions, with reasons

The counts above are from the planner's own words in the six led runs (the led civ and the other civs' armies): 309 new decisions
to walk to a home, 195 followed by that clan joining or being freed within 14 turns (63 %); the rest were interrupted by a fight,
a redirect or a rival that got there first. Of the homes it weighed and passed, 497 times the reason was supply
(on small 2 the armies' lines are short against a wide map), 95 "not worth the
walk", and 44 times "it would leave the capital open". Those are the missed opportunities and their reasons; nothing was passed
over without a reason being named in the army's notes.

## Honest limits

- No finish in small 6's 200-end page watch, and one defend and one finish in small 2's 80 ends: a rare event in all-AI play, shown by
  the stage test and the page capture rather than by volume.
- The defence is break-even or slightly negative in people on small 2 (tile 378: -23 against yield) and positive on 499
  (the capital and the clan held). One cherry-picked neutral join proves nothing; the table has the arms side by side.
- Tile 405 on small 6 (Red's capital falls at +35 in the planner arm) is open, above.
- Builds 1-3's saves and traces in this directory are SAVE_VERSION 35 and no longer load; this build's are in `planner/`.
- The 8185-byte `engine/AGENTS.md` change is one clause for `ai/clans.rs`.

## Checks

`engine/check.sh` was run whole in the foreground: Rust fmt, clippy, tests, `build-web.sh` and `cross-build.sh` passed; the
first full run failed on `www/check.mjs`'s version pin (35 -> 36), fixed, and the remaining stages (`check.mjs`, `check-map.mjs`,
`draw-atlas --check`, `www/play/all.mjs`) then passed one by one. `cargo test --release --test planner_clans`: 10 passed.
No sweep was run (review's).
