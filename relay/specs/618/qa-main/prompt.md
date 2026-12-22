# Where this session runs (read first)

This is a proof run of Relay's QA step, outside GitHub Actions. Everything below the line
`=== THE RELAY PROMPT ===` is the prompt the crew gives the QA step for piece #547, the latest
piece merged into the game. Here you QA the game as it stands today: `main` now, with #547 merged
and the work since. Follow the prompt as that session would, with these differences, which win
where they disagree with it:

- TREE is `/home/user/blind/main`: today's `main`, a git repository whose `before-547` branch is
  main as it stood before the piece. Where the prompt says "the branch", read today's main. Write
  your files (`relay/specs/547/qa.md`, `relay/specs/547/qa/…`) into TREE, and `result.json` to
  `TREE/relay/runs/result.json`.
- Today's binary and wasm are built: `TREE/engine/target/release/sansfiat` and `TREE/engine/www/pkg`.
  The binary from before the piece is built at `/home/user/blind/control/sansfiat`: it is the
  control where the prompt says to build main in a worktree.
- TMP is `/tmp/qa-main`.
- The hunt matters as much as the verdicts here: this run is for the serious bugs in the game
  today, in the piece or anywhere else.
- Chrome is not installed here and can't be. Use the prompt's fallback for the page: drive the
  wasm `Sim` under Node as `engine/www/check.mjs` and `engine/web/src/lib.rs` show, and write in
  `qa.md` that the screen went unchecked.
- Work only in TREE, in `/home/user/blind/control` (read and run only) and in `TMP`. Leave the
  network, `gh`, GitHub and every other directory alone. Commit nothing and push nothing.
- For the two players, use your Agent or Task tool if you have one: give each what the prompt says,
  and tell it to read only its game's directory. If you have none, play both games yourself as the
  prompt says.
- Your cap is 120 minutes. When you finish, reply with a short report: each owner line's verdict in
  one line, then the bugs you found, the most serious first, each in one line with its repro.

=== THE RELAY PROMPT ===

You are a Relay session for Sans Fiat, in GitHub Actions with no other context: one cold session doing one step of piece #547, "A clan is won by the warrior who stands on it". You are on its branch, `main`, and its spec lives in `relay/specs/547/`. This prompt holds how Relay works; the design and the code hold the rest. The session started at 2026-12-11T08:00:17.916Z, and the crew stops it after 120 minutes: check the clock (`date -u`) before giving up on time.

# Your step: #547 qa

QA this piece's branch: a verdict on every owner line, then two led games, one on the piece and one general, then hunt for bugs through the text view, the engine and the page, as agreed with the owner. The piece:

## The piece

**Goal:** A civ wins a clan by sending a warrior to it, and the stage shows it: the rules below are shown on 1-2 stage tests. An army that ends its turn on an unaligned clan's home makes the clan its civ's. An army on a rival's clan makes it unaligned on the first turn and its own on the second. An aligned
clan stays its civ's after the army leaves. Claiming land alone no longer makes a clan anyone's. A tile two
civs' armies stand on, and a scout, align nobody. Standing counts aligned clans and units, not land.

**Spec:** opus medium

**Spec-review:** opus medium

**Play:** sonnet

**Shape:** Easel and Canvas: the easel is the rule changes and the page. Canvas is confirming the mechanic on the page, real maps and the AIs planner.

**Design:** docs/design/clans.md, docs/design/war.md, docs/design/vision.md,
docs/design/page.md

**Decided:**

- At the end of a turn, a civ's army on a clan's home tile, with no army of another civ on that
  tile, acts on every clan living there. An unaligned clan becomes that civ's. A rival's clan
  becomes unaligned. So winning a rival's clan takes two turns, either both turns in a row or
  with time between them. A clan of the army's own civ stays as it is. Only the army's own tile
  counts, not the rest of its zone. A scout aligns nobody.
- A clan stays aligned after the army leaves. It changes only when a rival's army stands on it,
  when it leans and joins as below, or when its civ falls.
- A clan whose home is on a civ's land is no longer that civ's because of it, and no longer
  changes civ with its tile. This replaces clans.md Decided 2 (#352) and war.md Decided 4.
- Leaning stays as clans.md Decided 3 has it. An unaligned clan leans by gifts and trade at a
  civ's market and joins the civ it leans to most, wherever its home is. That includes a clan an
  army just made unaligned.
- Standing is the people of a civ's aligned clans and of its units, over the people of every clan
  and unit. Unaligned clans on a civ's land no longer count (the `land` part of
  `stats::standing_parts` goes). Units still count, so raising an army neither wins nor loses
  Standing (vision #101).
- The AI and its planner (`units/ai.rs`) play by the new rule, and makes clever strategic decisions about which clans to take and which to defend.
- The page and the text view show each clan's civ. A rival's clan that a warrior made unaligned
  this turn shows that one more turn makes it yours. `game.inspect` gives a clan's civ, and the
  civ that made it unaligned.
- `sweep --judge` runs the Reach player as a fourth control. Each civ's row gives its Standing
  and place beside the AI's, idle's and the piece's.
- The sweep is evidence for the merge verdict, not the goal. The PR gives doubt and Standing
  beside main's: on main the two-rule Reach player (`relay/retro/m5/game/reach.py`) ends at
  89.5% on small 2, 51.7% on small 6 and 51.9% on medium 8, where the AI on the same civ ends at
  33.8%, 26.7% and 16.3%; its games have 0 lead changes, and on medium 8 no rival takes a tile
  in 250 turns. The control is main's sweep, with the Reach player run on main.

**In scope:** whose a clan is, Standing, the AI's planner, the clan's view, the judge's Reach
control, the stage tests.

**Out of scope:** claiming, taking land, fighting, a capital's fall, leaning's numbers.

**After:** #546


---
_Generated by [Claude Code](https://claude.ai/code)_

# The owner's lines

Copied by the crew from the piece, word for word. Give each one a verdict in `result.json` under `checks`, as the QA step below says. A spec, brief or summary that words a line differently doesn't change it: the line here is the one you check.

- **Goal**: A civ wins a clan by sending a warrior to it, and the stage shows it: the rules below are shown on 1-2 stage tests. An army that ends its turn on an unaligned clan's home makes the clan its civ's. An army on a rival's clan makes it unaligned on the first turn and its own on the second. An aligned clan stays its civ's after the army leaves. Claiming land alone no longer makes a clan anyone's. A tile two civs' armies stand on, and a scout, align nobody. Standing counts aligned clans and units, not land.
- **D1**: At the end of a turn, a civ's army on a clan's home tile, with no army of another civ on that tile, acts on every clan living there. An unaligned clan becomes that civ's. A rival's clan becomes unaligned. So winning a rival's clan takes two turns, either both turns in a row or with time between them. A clan of the army's own civ stays as it is. Only the army's own tile counts, not the rest of its zone. A scout aligns nobody.
- **D2**: A clan stays aligned after the army leaves. It changes only when a rival's army stands on it, when it leans and joins as below, or when its civ falls.
- **D3**: A clan whose home is on a civ's land is no longer that civ's because of it, and no longer changes civ with its tile. This replaces clans.md Decided 2 (#352) and war.md Decided 4.
- **D4**: Leaning stays as clans.md Decided 3 has it. An unaligned clan leans by gifts and trade at a civ's market and joins the civ it leans to most, wherever its home is. That includes a clan an army just made unaligned.
- **D5**: Standing is the people of a civ's aligned clans and of its units, over the people of every clan and unit. Unaligned clans on a civ's land no longer count (the `land` part of `stats::standing_parts` goes). Units still count, so raising an army neither wins nor loses Standing (vision #101).
- **D6**: The AI and its planner (`units/ai.rs`) play by the new rule, and makes clever strategic decisions about which clans to take and which to defend.
- **D7**: The page and the text view show each clan's civ. A rival's clan that a warrior made unaligned this turn shows that one more turn makes it yours. `game.inspect` gives a clan's civ, and the civ that made it unaligned.
- **D8**: `sweep --judge` runs the Reach player as a fourth control. Each civ's row gives its Standing and place beside the AI's, idle's and the piece's.
- **D9**: The sweep is evidence for the merge verdict, not the goal. The PR gives doubt and Standing beside main's: on main the two-rule Reach player (`relay/retro/m5/game/reach.py`) ends at 89.5% on small 2, 51.7% on small 6 and 51.9% on medium 8, where the AI on the same civ ends at 33.8%, 26.7% and 16.3%; its games have 0 lead changes, and on medium 8 no rival takes a tile in 250 turns. The control is main's sweep, with the Reach player run on main.

# The spec's plan for play and proof

A plan, not the lines: where it words a line differently, the owner's line holds.

## What the player sees

The map already colours each clan by its allegiance. The panel and text view name the
civ or say unaligned, including when its home is on somebody else's land. After freeing a
clan, the led player sees “one more turn here makes it yours”. Another player's or a
watcher's view names the civ involved. On a later turn the cue expires even if the clan
stays free. The feed keeps the event. Both inspect doors give the clan's own `civ` and
the freeing civ in `freed`. Today top-level `inspect.civ` for a clan reads the tile owner.

The Reach line replaces the claim-to-clan advice with a reachable clan home, its people
and allegiance, the army to send, its order, and the one or two **turn ends on arrival**.
If already there, say to stay. If another army stands there, the line explains the contest
before promising a clan. Preserve gift reach and the rival-land advice. Only offer to raise
and march when a raise and a route exist. The historic claim chooser stays available to
the judge. The panel, text view and tooltips must all agree about what painting achieves.


## Proof and control

`probes.md` gives main's measured Reach games, two tested stage layouts and a reproducible
seven-turn game for the builds. All build evidence lives in this directory.

- **Main.** Build-1 runs the actual M5 player on main's rules as a fourth comparison in
  `sweep --judge`. Its offers reproduce the script's timing, including repeated claims and
  refusals. Keep that policy fixed through the piece. Measure all seven maps, every civ,
  into `judge-main.json` and summarise it in `control.md`. Check the three named games
  against the accepted-action hashes in `probes.md`.
- **Rule alone.** Build-2 records the real small 2 game and the two stage outcomes in
  `rule.md`. Before changing the AI, the canvas runs the four-way sweep into
  `judge-rule.json`. The UI easel does not change the game or the historic player.
- **Final.** Build-4 records `judge-piece.json` and `evidence.md`. Use the existing
  `--floor` on main and the final report for the motion/doubt comparison (#546 notes).
  The rule-only run can use the base sweep. Archive one JSON per ruleset. A readable table
  comes from those same measurements.

| Reading | Comparison the review needs |
|---|---|
| Standing | For all 21 civs, its final share and rank when led by Reach, planner, idle, and in the watched piece. Read **each game's own result turn** and show early ends. Give mean shares, planner ahead of idle and ahead of Reach, and Red's three named games side by side on main and final. |
| Doubt | Led place changes (games and changes), lead changes and early ends under each policy. Watched lead changes, spread and swings at the judge's existing horizons, fallen capitals. Report the medium 8 Reach game's rival fight tiles taken and claimed tiles lost through captures separately. |
| Decisions and motion | Show people changing allegiance and claims taken, then military wins, releases, gift/trade joins and departures on the rule and final runs. Show one planner choice to take and one to defend or retake on real maps, including the available alternative, the order and what became of the people. |
| Health | Seven pre-games reach centres, zero panics and zero digest mismatches. |

In the M5 record Red's Reach shares are 89.5%, 51.7% and 51.9%. The accompanying 33.8%,
26.7% and 16.3% are **watched at the played game's horizon**. On current main Reach ends at
89.02%, 49.97% and 51.93%, with 0, 6 and 0 lead changes. Main's planner beats idle on
13/21, watched lead changes are 9 and spread at +200 is 0.2172. These are baselines.
Read how far the Reach advantage survives, whether the planner improves over its rule-only
self, and how often a human has reason to contest a clan. A smaller end spread alone does
not establish doubt. The sweep informs the merge verdict without a prescribed winning
percentage or a change-of-hands quota.


## What the play and review do

- **Stage.** `army-wins-a-clan` shows the neutral capture, departure, a rival's release and
  next-turn capture, the neutral home on claimed land, and Standing. `nobody-wins-a-shared-home`
  shows the two surviving rival armies and the lone scout. Both use core's verdict. The
  page script `www/play/win.mjs` presses the orders and reads the actual world and panel.
- **Play.** Lead Red on small 2. The scratch rule gives a march from 166 to 155, winning
  clan 189 on the way and freeing Gold's clan 29. Watch what the final planner chooses
  in response and what Red leaves undefended. Continue toward +60 or the end. Use the
  actual fronts if the rivals' new orders change the encounter. Describe the choice the
  player faced, the map feedback and the cost in Standing.
- **Review.** Read `control.md`, `rule.md`, `views.md`, `evidence.md`, the three sweeps
  and the play result. Run the two stage proofs and the page script. Independently lead
  Red on small 2, raise and move an army from the text view, inspect the clan on successive
  turns, and check one AI army's orders and reasons against the real-map defence case.
  Put the answer, main/final doubt and Standing, and the visible result in the PR. Append
  superseding decisions to the relevant design ledgers. Vision Decided 1 already states
  the Standing rule.

# The design

## `docs/design/clans.md`

### Clans and the pre-game

The pre-game spreads a light population over the world before play starts, so wherever a
player could get to, people already live. As they settle, small centres grow up around
fertile land on their own, with festivals where people gather. Once enough of those centres
have formed, the game can start.

A clan is an actor (`actors.md`): its labour, territory, routes and market work as every
actor's do. merge4's clans are the starting point. Its rules for diet, growth and dividing are
kept unless this file changes them.

#### 1. Time

1. A turn has no fixed length. It's however long it takes the seasons to average out: a year,
   or longer. Nothing in the rules counts days or seasons.

2. Every year is the same for now. Good and bad years are out of scope (see the end).

#### 2. Scale

1. Early in the game, the world is sparsely populated, but people live everywhere they can
   reach. Only an isolated pocket, such as an island or a valley cut off by mountains, might
   stay empty. By the end game nearly every tile has people on it, often several trading
   groups to a tile. The engine is built for that end state: per-clan work must not grow with
   the number of clans in the world, and markets exist to keep the number of trading pairs
   manageable.

#### 3. The land

1. Each terrain carries a cap of each food it can grow. The foods are game, grain, fruit, fish
   and shellfish.
2. Fertility varies in patches, scaling a tile's caps, so some places are clearly better than
   others. Fertile areas are where centres should form.
3. Food that's taken regrows each turn towards its cap. Game breeds: a hunted-out tile
   recovers slowly.
4. **Depletion.** A tile harvested past what it regrows wears down: its cap falls. It recovers
   once it rests.
5. Foods are spread unevenly. A clan's land seldom carries every food, so clans start out
   specialised by where they live.

#### 4. Trails

1. A route walked year after year (`actors.md`) wears a trail. Trails belong to the tile, not to whoever wore
   them, so everyone uses them. A trail nobody walks wears away again.

#### 5. Clans

1. A clan is a group of people living off a territory.

2. **Seeds.** The world starts with a few small clans, and the population spreads from them.
3. **Territory.** A clan holds a connected patch of tiles around its home tile.
4. **Labour.** A clan divides its gathering evenly over its territory, as every actor divides
   its labour. Walking inside its own territory costs a clan little, but enough that trails
   still form.
5. **Holding land.** A clan holds land as every actor does: a poor tile takes labour from
   better ones, so it can lower the harvest. A hungry clan swaps its worst tile for a better
   one, so it drifts towards better ground. Home follows the middle of the territory.
6. **Diet.** A clan needs one food per person per turn. Variety counts: any one food counts in
   full only up to a share of what the clan needs, and is worth less beyond that.
7. **Growth.** A clan grows only on what it harvests beyond its need. One that just meets its
   need holds; well short, it starves and shrinks. So the pre-game settles on a light
   population the land carries without strain.
8. **Dividing.** A big clan splits its land and people in two. A starving clan sends a daughter
   off to find land within a few days' walk.
9. **Moving on.** A clan that starves for several turns walks to a better site.
10. **Storage.** A clan keeps a small store of what it didn't eat. The store spoils.

#### 6. Taming

1. Clans tame the grain they live with.

2. Grain on a tile a clan holds tames a little each turn, and keeps taming through the main
   game; its grain grows with it. Grain on land nobody holds slowly goes wild again.
3. Fields tame it further (`farming.md`); irrigation later.

4. Tamed grain is what makes a fertile area a centre that can feed a civ.

#### 7. Festivals

1. A clan's market (`actors.md`) is a **festival**. Clans have little to trade there, since food is too heavy to
   carry far: they trade people, and later ideas and small goods such as obsidian.

2. **One route.** Each clan walks one route, to one festival, each turn. It changes festival
   when another is worth more.
3. **Forming.** A festival forms where clans in reach have none worth going to, kept a
   distance from other festivals. A clan can hold one on its own.
4. **Going.** Going costs the walk there and back. It's worth going when what the clan gains
   there, plus its desire to gather, is more than the walk costs.
5. **Desire to gather.** Clans want to go to festivals: to see others, and to share their
   surplus. A clan holding a surplus gets a bonus towards going.
6. **Clearing.** The festival clears with the market algorithm and swaps the goods.
7. **Fading.** A festival nobody comes to fades away.

##### 7.1 People at festivals

1. Clans at one festival trade people. Starving clans shed people to growing ones, so a
   growing clan there grows faster, and a starving one shrinks faster, than it would alone.
2. A clan too small to stand alone merges into another at its festival, or its people spread
   across the clans there.

#### 8. The pre-game ends

1. The pre-game ends once enough centres have formed by themselves. A centre is a clan:

   - a large one, the biggest first,
   - settled at home a while,
   - going to a festival that enough clans come to,
   - with tamed grain on its own land,
   - and far from the other centres: its home is the centre's site.

2. There are always three players for now, so the pre-game waits for three centres. It ends when
   there are three and the people have spread over the land they can reach. A turn limit is the
   backstop. Founding a civ is `founding.md`.

#### 9. The proof's question

1. Does a sparse world of clans, paying real labour to reach their food, spread across the land,
   level off, and form centres with festivals around fertile areas on its own, with no rule
   placing them?

#### 10. Out of scope

1. Good and bad years, and any year-to-year variation.
2. Buildings, materials and crafts. Only food exists.
3. Work besides harvesting in the pre-game: traders, crafters, farmers. Clans farm from founding
   (`farming.md`).
4. More than one festival per clan.
5. Hidden trail costs and scouting (`scouting.md`).

#### 11. Decided

1. Clans grow from this turn's harvest beyond need, not from the store. (#58)
2. A clan whose home is on a civ's land is that civ's from that turn, and changes civ with its tile; only a civ's own clan stays whatever land it is on. (#352)
3. A clan whose home is on nobody's land leans by gifts and trade and joins the civ it leans to most. A civ's clan off its land stays until it leans to a rival. (#102, #352)
4. A clan's home is where it lives, not land it holds: many clans may live on one tile. A clan gathers only the tiles it claims, and never claims a tile another clan holds. (#156)
5. A daughter, or a clan moving on, may go to its civ's signpost instead of its own best site, by chance weighted by the walk and the tile's worth; a clan that can't get there doesn't try, and the first of the civ's clans to live on a signpost founds a settlement there. Nobody is sent: the signpost is a draw, not an order. (#353)
6. Crowding kills: each turn a clan loses a share of its people that rises with the square of the people on its home tile past one clan's size. A lone clan loses none. A death from crowding is not starving. (#426)

---
7. After founding, land no longer makes a clan anyone's: a civ wins a clan by an army that ends a turn on its home with no other civ's army there, which makes an unaligned clan its own and a rival's unaligned, so a rival's clan takes two turn ends, in a row or apart. A scout wins nothing. A won clan stays its civ's after the army leaves, and a freed clan leans and joins by gifts and trade like any unaligned clan. This replaces 2, so Standing is won by sending people, not by painting land. (#547)

## `docs/design/war.md`

### Land and war

Red and Blue are rivals. Each claims land out from its capital and sets warriors over it,
spread thin along the border. Blue wants more and paints one of Red's tiles. Where the
claims overlap the guards skirmish: a few losses a turn, costly to both and decisive for
neither. Red answers by gathering every warrior into one army and marching it over the
border. The dispersed Blue guards barely slow it, but Blue's capital is another matter: the
militia there, the guards drawn back to it, and Red's own hunger far from home stop it
short. Then Blue closes round the Red army, cuts its line home, and doesn't fight it.
There's no need. The army eats its pack, goes hungry, and surrenders.

#### 1. Land

1. A civ's land is what it **claims**: a connected patch painted out from the capital.
   Claiming is a decision; holding is the cost.
2. A civ **guards** its land as every actor divides its labour: its guards spread over the
   claim, so a wide claim is thinly held. Unguarded claim is paper: a rival unit walking in
   takes the tile.
3. A clan whose home is on a civ's land leans to it a little each turn, and the civ's guard
   protects it. Clans off its land are won at festivals, as now. The people on a civ's land
   and in its clans are its **Standing**.
4. Claims may overlap. An overlapped tile is contested.

#### 2. Armies

1. A civ raises **armies** from its clans' people, as many as it can feed. An army is a unit:
   a stack of people of one or more kinds on a tile, with a pack and a line home
   (`supply.md`).
2. **Kinds.** Warriors first. Archers need bows, made with labour on forest the civ holds.
   Horsemen need herds and come with animals. A kind has a strength in attack and in defence,
   and what a civ has learned (`technology.md`) shifts it a little.
3. An army **holds** the tiles its people stand on (`supply.md`, the zone) and **marches** as
   a stack.
4. **Militia.** A clan defends its home tile with its own people, weakly. The capital's clan
   and its store make the capital the hardest tile to take.

#### 3. Fighting

1. A **contested tile** skirmishes each turn: each side loses a small share of its people
   there, by the other side's strength. The stronger side holds the tile.
2. **Entrenchment.** A defender that stays put gets stronger, up to a cap.
3. **Retreat.** A side losing badly falls back to its nearest held tile rather than die
   where it stands.
4. A tile changes hands when none of the holder's people are left on it. A capital falls
   when its militia is gone and a rival army stands on it.
5. Fighting is always over a tile. An army sent at another fights it on the tile it holds,
   since arriving contests it; an army on a tile nobody enters isn't fighting anyone.

#### 4. Supply and surrender

1. An army lives on its pack and its line (`supply.md`). A line can't pass a rival's held
   ground, so a surrounded army is cut off.
2. Hungry for long enough, an army **surrenders**: its people join the nearest clan of whoever
   holds the ground, and both civs hear of it.
3. A siege is a line cut: an army round a capital stops its clans working, and its store
   spoils down.

#### 5. Losing and winning

1. A civ **loses** when its capital falls. Its land and clans go unaligned and its armies
   disband.
2. The first way to **win**: the last capital standing, or the most Standing when the turn
   limit comes.

#### 6. What it needs first

1. Orders addressed to a unit, and many units per civ (`../architecture.md`); the page's unit
   panel (`page.md`).

#### 7. What it isn't

1. No stacks of doom: an army eats, and far from home most of its labour goes on staying fed.
2. No fog, and no alliances yet. No walls or cities yet (`../roadmap.md`, M9).

#### 8. Decided

1. A civ's land is its claim: every claimed tile joined to the capital, held with nobody standing on it. No guard and no militia: neither is raised, fed or counted, so what a wide claim costs is the armies it takes to answer for it. (#336)
2. Claims don't overlap: a claim can't cover a rival's land or its capital, so a rival's tile is had only by taking it. (#102, #336)
3. A rival army that ends its turn on a tile of a civ's land where no army of that civ stands takes it, and with it any part of the claim no longer joined to the capital. The tile joins the taker's claim where it touches it; the part cut off is nobody's. (#102, #336)
4. Standing counts a civ's clans and units. A clan whose home is on its land is its clan. (#102, #352)
5. Every turn, wherever armies of two or more civs stand on one tile, they fight: each side loses a fifth of the others' strength there in people, and the strongest side left holds the tile. (#104, #291, #336)
6. Only armies fight, and only an army takes land; a scout neither fights nor takes land, and clans don't defend their homes. (#104, #336)
7. A march stops on the first tile where a rival has people. (#104)
8. A capital is besieged while rival armies hold every way into it: its own clans harvest nothing, and no levy reaches the store. (#104)
9. An army that has gone hungry three turns in a row with its line cut, isn't marching and isn't fighting that turn surrenders whole, with its pack, to the nearest clan of the rival whose land cuts it off. (#104)
10. A capital falls when a rival army stands on it and no army of its civ does. The fallen civ's units go home to the nearest clan, its store fills the packs of the armies that took the capital and the rest is lost, and its market becomes an ordinary festival. (#104, #336)
11. A game ends by conquest only once two or more civs were founded and at most one capital stands, so a watched game of three goes on after one capital falls. (#152)
12. The AI plays every civ the player doesn't lead with the player's orders and no others. Once a turn it sees to the first of these that wants something: its armies fed, its land held, its Standing grown, its nearest rival hurt, a capital it outweighs taken. This ends the stand-in claim of #102 and the AI's raising no army of #152. (#157)
13. A rival army that stands on a scout's tile kills it, and a scout can't enter or leave a tile a rival army holds: it stays until the zone lifts or the army leaves. Killing a scout is not a fight. (#337)

---

14. A scout on a tile a rival's zone took this turn walks out if a turn's walk over that turn's tiles clears the zone; otherwise it stays until the zone lifts or the army leaves, and a scout off the zone can't walk into it. This replaces 13's "can't leave" for a scout the zone caught, so a zone painted over a passing scout doesn't trap it. (#546)
15. Standing counts a civ's aligned clans and its units, over every clan and unit; an unaligned clan on its land counts for nobody. A clan is won by an army on its home (clans.md 7). This replaces 4. (#547)

## `docs/design/vision.md`

### Vision

Sans Fiat (working title) means "without fiat money". It's an economy simulation with a game
layer on top, set at the time of the first civilisations: the spread of agriculture and animal
domestication.

#### 1. No abstractions

1. Strategy games make player interaction easy with abstractions. The best known is the gold coin
   in the corner of the screen: gathered from the land somehow, saved up, then spent all at once
   on a building. It makes sense and it's easy to play, and it's the one Sans Fiat challenges.

2. There is no money or gold in the player's coffers that lets them buy things or interact with
   the game.
3. A resource is worth something only because the people (actors) in the game want it. If
   something does the job of money (shells, beads, markings on clay balls and so on), an actor
   produces it and it's traded. Its value comes from what other actors will give for it.
4. Nothing is free. Every unit, building and action costs real goods and real people's time,
   taken from somewhere in the world.
5. Every abstraction has to justify itself. Before any abstraction goes into the game, we ask
   what real thing it stands for and whether the game needs the shortcut. If it can't answer
   both, it doesn't go in.

#### 2. A world that runs without you

1. The economy is a simulation that runs on its own. People forage, farm, eat, grow, move and
   trade whether or not the player is watching. The depth is in the model behind the scenes, much
   of which the player never sees directly. The world feels big because it is big.

2. The player gets a few touch points into that world. They don't control the economy; it emerges.
   Much of the game's tension comes from that lack of control.

#### 3. The player

1. The game opens on a boon year. The harvest is far bigger than anyone needs, and the surplus
   comes to the market where your house stands. You're the organiser of the biggest clan around,
   and for whatever reason it falls to you to decide what to do with the surplus. That surplus is
   the start of your civ.

2. From there, the player:

   - controls an army,
   - controls their territory,
   - defends their supply lines.

3. How to get anything done without a treasury is the problem the player spends the game solving,
   not one the design solves for them.

#### 4. Winning

1. A civ loses when its capital falls. The game is won by the last capital standing, or, when the
   turn limit comes, by the civ with the most Standing. The ways that may come later:

   - **Influence:** most of the world's people choose to join your civ.
   - **Great work:** you are the first to finish a project that takes the world's labour, such as a
     temple, a city wall or a monument.
   - **Trade:** your market becomes the one the world trades at.

#### 5. Making it a game

1. The simulation comes first. The game layer is what makes it playable, and it is held to the
   same rule: nothing is free, and every abstraction has to justify itself. It needs:

   - a way to win and a way to lose,
   - a start screen, a new game, saving and loading,
   - feedback when things happen: what changed, why, and where,
   - a way for a new player to learn the few touch points they have.

#### 6. What it isn't

1. It doesn't borrow its feel from other strategy games. Its point of difference has to come
   from the game itself.
2. It isn't a game of building everything at once. It grows slowly, one mechanic at a time,
   each kept only if it earns its place.

#### 7. Decided

1. A civ's Standing is its share of the world's people: the people of its clans and of its units, over everyone's. Raising an army neither wins nor loses Standing. (#101)
2. The turn limit counts turns after the pick: 200 on a small map, 250 on a medium one and 300 on a large one. (#152)
3. A game ends when the led civ's capital falls, when one capital is left standing, or at the turn limit. When the led civ falls, or at the limit, the winner is the standing civ with the most Standing, and a tie goes to the older civ. (#152)
4. After the end the world runs on with every rule and the AI keeps playing; the result never changes, and the player's orders are refused with "the game is over". A player whose capital fell may keep watching. (#152)
5. A led game is in doubt when the led civ's place in Standing changes after the pick, a rival passing it or being passed only by more than half a point, or when it ends before the limit. The judge reads it on every civ of the retro maps, led by the AI's planner and led idle. (#157)
6. How many starve is a consequence of growth, not a score. A world where everyone is fed is not this game: hunger is what makes land, stores and walks matter. No test bounds it and no rule is tuned to lower it; health asks only that no clan starves for a reason the rules don't intend. (#156, M4 retro)

---

## `docs/design/page.md`

### The page

The page is the game, not a window on the engine. It teaches the few touch points the
player has, shows what changed and why, and stays out of the map's way.

#### 1. Screens

1. **Start.** New game (size, seed, a random seed), continue the last game, load a file. The
   vision in a line.
2. **The pick.** As now: three cards; pick one, or watch.
3. **Play.** Below.
4. **The end.** Won or lost and how, with Standing over the game as a line per civ. Play on,
   or a new game.

#### 2. The play screen

1. **The map** fills the window: pan, zoom, fit. Tiles, each civ's land as a border, trails,
   routes on demand, units as icons with a stack's size, the ground armies hold.
2. **The top bar:** the turn, every civ's Standing side by side with yours marked, End turn,
   Play and speed, and the menus.
3. **The bottom panel** shows what's selected, in one shape for everything: a name and a line
   of what it's doing, its numbers, its latest reasons, and **one button row**. A unit's row:
   Move to…, Paint, Unpaint, Forage, Pillage, Resupply, the switches, Disband. The civ's row:
   Raise…, Gift, Keep, Claim. A clan's or a festival's row holds what it can be told, which
   may be nothing.
4. **The feed and alerts** on the right, newest first, collapsible; clicking one goes there.
   Alerts are the led civ's trouble, and stay until seen.
5. **Keys:** space ends the turn; P and U paint; H shows hidden country; Escape clears a
   selection or an armed click.

#### 3. What stays out of the way

1. Debug views (fertility, hidden costs, worn land) under a Debug menu, off by default.
2. No ring, radius or circle that isn't a rule.
3. Markets, festivals and camps are called by their names. A unit is the camp, an army or
   the scout.

#### 4. Learning

1. First-time hints at the pick, the first selection and the first alert: one line each,
   dismissed by doing the thing.
2. Every number has a tooltip saying what it is.

#### 5. Saving

1. Autosave to the browser every turn; Continue on the start screen. Save and load as a file.
2. An old save fails with its version.

#### 6. Art and sound

1. One atlas: tiles, units, icons. Placeholders first, drawn to the cells the paid set will
   fill.
2. Sound hooks on feed events, silent until there's sound.

#### 7. Built as

1. Screens as modules; a view model built from `Sim.view()` once a turn; a draw layer per
   mechanic; one panel component fed a selection; one play driver for the scripts.

#### 8. Decided

1. A button that can't act now is greyed, and its tooltip says why. Raise… and Disband… open a count with Go. (#103)
2. The map fills a clan's circle in its civ's colour, pale for a clan of no civ. The feed says what brought a clan to a civ: land, gifts or trade. (#352)
3. A left click on a tile centres the view on it, with the zoom unchanged, so clicking again to cycle what's there leaves the map still. (#338)
4. The led civ's panel always carries a Reach line, which names the nearest claim, gift or army that brings a clan or a rival's land, with its order, or says nothing does and what would. It also carries a Capital line: who holds the capital and the nearest rival army. A claim always reaches a clan on the real maps, so a line shown only when nothing is in reach would never be seen. (#338)
5. A Tests screen sits beside the four, reached from Start: each stage test is listed by name and claim, watched on its small map and marked held or failed by core's verdict, never the page's, so a rule's proof can be seen. (#339)
6. Close in, a clan is drawn as it lives: a tent while it gathers, a hearth once settled, walkers the turn it comes to its home, its cloth in its civ's colour (pale for a clan of no civ) and an unaligned clan's leaning a disc on the ground under it; zoomed out to where the tents would crowd, it keeps its circle. The model's states are what the map tells apart, and no more. (#444)

---
7. The Reach line names the soonest clan home an army of the civ's can win, with the turn ends it takes there, in place of a claim (4); a clan's panel names its civ, and a clan freed this turn names who freed it, telling the freer one more turn makes it theirs. The feed says a clan came by army, gifts or trade (2). (#547)
8. The art that fills the atlas's cells is drawn by Codex, one sheet at a time, after the Boon Year study, in place of a paid set: a sheet is a piece judged by eye on the page. Sound stays paid. (#557)

The other design files, to read as you need them:

- `docs/design/README.md`
- `docs/design/actors.md`
- `docs/design/animals.md`
- `docs/design/farming.md`
- `docs/design/founding.md`
- `docs/design/glossary.md`
- `docs/design/goods.md`
- `docs/design/labour.md`
- `docs/design/map.md`
- `docs/design/scouting.md`
- `docs/design/supply.md`
- `docs/design/technology.md`

# This piece so far

- **spec**: The spec for #547 is in relay/specs/547/spec.md, with briefs build-1 to build-4 and steps.json. The shape is Easel and Canvas. build-1 (easel, sonnet medium) adds script::Reach, the M5 retro's two-rule player, as a fourth led run in the sweep, plus each civ's row (Reach, planner, idle, watched). It runs main's control into judge-main.json/.txt and control.md before any rule changes. build-2 (easel, haiku high) adds a new `win` step after `claim` in leaning.rs. In it an army alone on a clan's home wins an unaligned clan and frees a rival's: leanings cleared, Clan.freed recorded, a ClanFreed event. leaning::land goes as a turn rule but stays for founding. Standing loses its land part, there are two stage tests, and it runs judge-rule.* and rule.md. build-3 (easel, haiku high) covers what the player sees: the Reach line's claim part becomes an army part (claim_to kept for the control), plus the text view, panels.js whose, the feed, inspect and a page script. build-4 (canvas, opus low) puts the planner's clan work in a new units/ai_clans.rs (ai.rs is 631 lines). It runs the final sweep into judge-piece.* and writes evidence.md, main against the piece. Play: small 2, Red.
- **spec-review**: Spec-review for #547 ran on the same vendor as the spec it judges, because the other vendor was over its line for six hours or couldn't sign in. The first spec-review attempt measured main and rewrote the plan, then stopped at 85% of the 5-hour window. The crew committed its edits. This attempt checked them against the code. The functions and steps the briefs name exist as described: outlook::claim_to, stats::standing_parts, leaning::land with its four callers (claim, settle, civs founding, orders), sweep_led::led_run, judge::rank_of, civs::repair, muster::home_clan, the claim and over steps in world.rs, and the thisTurn fact reader. The file sizes behind the split instructions are right too: clans.rs 735, ai.rs 631, civs.rs 662, stage_fact.rs 601, panels.js 590. relay/specs/547/probes.md holds the measurements: main's Reach control on the three named maps (89.02%, 49.97% and 51.93%, with log hashes for parity), two stage layouts measured with the new rule in a scratch copy, and the real small 2 opening. In that opening Red's army from 166 to 155 wins clan 189 at +4, frees Gold's clan 29 at +6 and wins it at +7. The play step leads Red on small 2. This attempt changed one thing: build-1 (Haiku) now runs its floor sweep in the background, because with the fourth run it takes longer than a foreground call's ten-minute stop. steps.json stands as left: build-1 haiku high (easel), build-2 haiku high (easel, large: about 28 files), build-3 haiku medium (easel), build-4 opus low (canvas), then the review.
- **build-1**: script::Reach (core/src/script.rs) ports the M5 retro script as a player beside Auto and Lead. Each turn it reads the batch its last turn's views made (the world before orders, after each accepted order, after End turn) from world offers, not views: the capital guard (outlook::capital_guard, now shared with the capital line), warriors into an army and a new army at the capital (both validated through Action::Order), and the claim in reach (gated as view.rs gates it, sized by outlook::claim_to, kept as the full sorted list). The threshold is REACH.guard = 4.0 in core/src/data/game.rs. Parity: on small 2, small 6 and medium 8 (lead civ = lowest id) the accepted-action logs hash to probes.md's three SHA-256 values exactly. The sweep runs the Reach player as a fourth led run per civ (sweep_led.rs; Player enum), and each row carries Reach and the watched result at the watched world's own end (base world standing by its Over turn, the same for each civ on a map). Totals gain reach_* keys (rank and lead changes, early/fell/won, mean Standing, rival tiles taken by fighting, claimed tiles lost by taker) and watched_*. Measured with main's rules: judge-main.json and relay/specs/547/control.md. Reach ends 89.02%, 49.97% and 51.93% on the three named games; watched small 6 Red 23.74% first at conquest +35; planner ahead of idle 13/21; watched lead changes 9, spread 0.2172; health 7 of 7 centres, 0 panics, 0 digest mismatches. Medium 8 Red's Reach run takes 0 rival tiles by fighting and loses 0 claimed tiles. Build-2 and later build on these numbers as main's control. engine/check.sh passed once on the commit (about eight minutes). Tests: core/tests/script.rs (the reinforcement preference on small 2), and script::tests (a batch keeps a claim read before the world moved on), plus sweep_led's row fixture.
  - Decided: The watched result is the watched world's own end (its Phase::Over turn, the same turn for every civ on a map), not the Reach run's end. (The brief reads standing[over.turn] and expects watched small 6 Red at 23.74%, first at conquest +35. The base world ends by conquest at +35; the Reach run on small 6 runs to the +200 limit, which gives 24.83%.)
  - Decided: Reach reads claims only when the current claim validates, and sizes the claim-in-reach with outlook::claim_to; the order carries the full sorted union of the claim and the new tiles at that observation. (This mirrors the legal list's gates in view.rs and view_land.rs, and it preserves the M5 script's lag: a claim read in the last turn's batch is sent even when the world has moved on.)
  - Decided: The capital guard is outlook::capital_guard, shared with the capital line; the threshold is REACH.guard = 4.0 in data/game.rs, with a note naming the M5 script. (The threshold and the guard count are the judge's numbers and the view's, so the player reads what the capital line displays rather than a copied figure.)
  - Decided: tiles taken by fighting and claimed tiles lost to a taker (ClaimTaken's other) are on every led run's JSON (planner, idle and Reach), and the totals report the Reach runs. (Adding keys keeps the comparable ones; the brief asked for the Reach run's figures and the other runs carry the same shape.)
- **build-2**: build-2 puts the military join in the engine. A new `win` step after `claim` (core/src/leaning/army.rs) lets the sole civ with surviving army people on a clan's home win the clan: an unaligned clan joins by army (`By::Army`), a rival's clan is freed (`ClanFreed`, the clan's `freed {by, from, turn}` record, cleared by any join). Two civs on one home block each other; a zone alone and scouts count for nothing; the no-fight control wins nothing. A freed, still unaligned clan is resolved after occupation: a sole army wins it, else the market rule (`join_lean`, shared with the ordinary lean) joins it, once its release is a turn old. `leaning::land` is now founding-only (quiet), gone from the lean, claim orders, the claim step and settlement founding. A designated clan that is no longer its civ's is replaced by `civs::own_clan` (in repair and muster's home_clan), checked again at the end of `win`. Standing is now aligned clan and unit people over all clan and unit people; the land part is gone from stats, judge, sweep text/total/solo, the wasm JSON, model.js and the civ tooltip. Judge motion counts army wins and releases from events (replacing land joins and waits). SAVE_VERSION is 35 and the digest pins are updated. Two stage proofs were added from relay/specs/547/gen_stages.py: army-wins-a-clan (Red's Standing 50.95%, 50.05%, 62.13% on the three turns, matching probes.md) and nobody-wins-a-shared-home. Both pass in stage_list, as do the fast regressions in core/tests/army.rs (12 tests) and the rewritten land tests in leaning.rs and claim.rs. The real small 2 Red game (relay/specs/547/rule.md, rule-lines.txt) reproduces probes.md's timeline: clan 189 joins Red at event 284, clan 29 is freed from Gold at 286 and won at 287, clan 472 is freed from Red and won by Gold at 287. Build-3 must replace the Reach line's claim advice, which still says the claim brings the clan; the claim-in-reach tests now assert the army step, and the rest of the page wording is build-3's.
  - Decided: A freed clan's market join is resolved in the win step, after occupation, and the ordinary lean skips freed clans. (The brief requires the first frame to stay visible and a market join not to erase it; the lean step runs before occupation.)
  - Decided: The freed record is stamped with the turn being ended (the event's turn), and a freed clan is market-resolved only on a later turn's win step. (The brief says the marker gives provenance, not a countdown; this keeps the release visible for one turn end.)
  - Decided: A join by army reads 'won by X's army on its home'; a release's event is ClanFreed with civ = the old civ (alerted) and other = the freeing civ. (The brief asks for old civ and freeing civ; the wording is the feed's, and build-3 may refine it.)
  - Decided: civs::repair (now civs::own_clan) also runs at the end of the win step, so a designated clan freed in a turn is passed on in that turn. (The brief asks for a check between turns; the page reads civ.clan between turns.)
  - Decided: The thisTurn events fact compares the event stamp with w.turn - 1, the turn just ended. (Run::step has already advanced w.turn; the old comparison could never match.)
  - Decided: The P hold in army-wins-a-clan is landOf (Red's land), not heldBy: the army's zone does not reach P at turn 1. (The measured holds are about P being Red's land with P's clan unaligned; the zone test failed on the real layout.)
  - Decided: Judge motion keys change: land_joins and land_wait become army_wins and releases; on_land_200, clans_200 and land_200 are removed; the solo gain has only its total; the wasm civ JSON drops standing_clans and standing_land. (The brief drops Standing's land part and the inferred land wait; sweep JSON shape changes for the sweep run in build-4.)
  - Decided: The page's clanFreed sound reuses clan-left.ogg; there is no new audio. (The sound map has an entry per event kind and no new asset exists; a freed clan leaves its civ.)
  - Decided: Tests that asserted claim-to-clan alignment (leaning, outlook, play, claim standing) now assert that the claim alone does not join the clan and that an army on the home does. (That is the rule the brief sets; the Reach line's wording stays build-3's.)
- **build-3**: The Reach line's claim-to-clan part is now the soonest clan home an army of the civ's can win (outlook::home_to: each live army, or the capital with none, walks to every clan home not its own; walk turns plus one turn end for an unaligned clan or two for a rival's; a home another civ's army stands on is blocked and comes last). claim_to stays for script::Reach, and Reach.claim is now Reach.home. The CLI text view drops the claim-in-reach order and the dropped-tile promises, prints the march (move) or the raise that starts an army, and adds a roster of every clan by civ with a fresh release's home, clan and freeing civ; the 'your clans' homes' line is gone to keep the pick view under 90 lines. inspect's top-level civ for a clan is now the clan's civ, with landCiv, landMatches, freed and freshRelease beside its state. The page's clan panel reads its civ and the release's freeing player (one more turn here makes it yours; the rival's side names the rival), and www/play/win.mjs plays small 2's real opening (raise, march to 155, End turn x7) and checks the panel, feed and inspect at +4, +6 and +7. engine/check.sh passed whole once (exit 0) on the commit. The readings are in relay/specs/547/views.md with the two screenshots. The outlook's clan rules and the sweep are unchanged: the led sweep is not rerun here.
  - Decided: Soonest clan home = walk turns plus turn ends (1 unaligned, 2 rival's), blocked homes last, then the one-turn clan, then id. (The brief's arrival is the first turn end after the walk; blocked homes come last to prefer an available uncontested home.)
  - Decided: With no army, the home is priced from the capital as if a warrior were raised there. (The brief asks for a legal raise and a reachable home when possible; the raise is at the capital.)
  - Decided: The clan-panel changes stay in www/panels.js; panels-clan.js was not extracted. (The brief's extraction is optional ('if extracting'); the file is 590 lines and the change is text only.)
  - Decided: The CLI roster replaces the 'your clans' homes' line so the pick view stays under 90 lines. (cli/tests/play.rs bounds the pick view at 90 lines; the roster carries the homes.)
  - Decided: win.mjs needs no edit to all.mjs: all.mjs runs every www/play script in the folder. (The brief asked to add it to all.mjs; the runner discovers scripts by directory.)
  - Decided: The page's release screenshot is the panel at 1280x800; the feed is a second shot because the feed is collapsed in the same frame. (The brief asks for a release screenshot showing the panel with the feed entry; the collapsed feed doesn't fit one frame.)
- **build-4**: build-4 adds the planner's clan work in engine/core/src/units/ai_clans.rs, wired into ai.rs's direct() through the normal order callback, with numbers in data/units.rs HOMES (danger 1, rival 2, party_walk 6). defend runs ahead of the land threat unless a rival is beside the capital: an army stands on a home of its clans that a rival is on, bound for, or beside. take runs after the capital attack and before raiding: score = people (a rival's x2) / (walk + turn ends), within PLAN.march, not a rival capital, holding through the second turn end. SAVE_VERSION is 36 with new pins. Sweeps: judge-rule.json (old planner, new rule), judge-piece.json (final), compare-rule.txt and compare-main.txt. Against rule-only the final planner clears the floor on led planner Standing (0.0862 -> 0.0960), led early ends (7 -> 2), camps lost (48 -> 1) and warriors starved (214 -> 107). It also wins far fewer clans (joins 155 -> 68, army wins 107 -> 35) and the watched top share falls (0.184 -> 0.155). Health is 7/0/0. On the real small 2 page opening, Gold's army now stands on clan 29's home, so Red's release from probes.md no longer happens. www/play/win.mjs now checks that defence instead of the release; the release UI stays proven by the stages. Not done: per-civ and three-Red-map tables, judge on a saved page game, a scripted threat on a second map. Details and gaps are in relay/specs/547/evidence.md and notes.md. engine/check.sh passed whole once on the final engine.
  - Decided: A civ defends a clan home by standing its army on it when a rival army is on it, bound for it, or one step away (HOMES.danger 1), ahead of the land threat unless a rival is beside the capital. (Two civs on one home block each other, so standing is the defence. At 2 steps, posted armies kept each other home and clans joined fell 155 -> 104.)
  - Decided: take ranks clan homes by people (a rival's x2) over walk plus turn ends, skips rival capitals and homes it doesn't outweigh by PLAN.edge, and sits after the capital attack and before raiding. (The brief leaves weights and priorities open. A capital march stays first because capital loss is out of scope to change.)
  - Decided: www/play/win.mjs now checks that Gold's army defends clan 29 at +6 instead of the release and win. (Under the final planner Gold's army stands on 155, so the rule-only timeline no longer happens on the real opening. The release UI is proven by the army-wins-a-clan stage.)

# QA step

You are the piece's QA: the first session to meet the branch without having built it, and the last
before the review. You bring back two answers, each with evidence a reader can rerun:

1. **Verdicts**: does the branch do each thing the owner asked? One verdict per owner line.
2. **Bugs**: what breaks, anywhere in the game, through the text view, the engine and the page?

You are a **skeptic**. Every line starts unmet and becomes met only when you have watched it hold on
a real map, beside a control. What the builders wrote (the spec, `checks.md`, the summaries,
`notes.md`, the evidence files) tells you where to look; your own runs decide. You write findings
with repros, and the builds after you change the code.

Work through the steps in order. Each ends on what makes it done, and the minutes beside it are its
share of your cap. Commit and push to the branch as you go.

## 1. The checklist (10 minutes)

Your prompt holds the owner's lines, copied from the piece word for word, each with an id: `Goal`,
each Decided line (`D1` …) and each Acceptance criteria line (`AC1` …). They are the only lines you
give verdicts on, each as the owner wrote it. Where the spec or a brief words a line differently,
the owner's line is the one you check.

Write the checklist into `relay/specs/<piece>/qa.md`, one row per line, the line copied exactly,
then:

- **Claims**: every separate thing the line asserts, one per row. Each claim carries the number
  you would accept, set now, before you look.
- **Observable**: what a real map shows when the claim holds and what it shows when it fails: a
  count over turns, a state, a reason, an event, a screen.
- **Proving step**: the command or script that shows it, and the maps.
- **Put off**: anything a step wrote against this line ("not done", "next pass", "gap",
  "deferred", "no time", "not shown"). A line with one starts unmet, and only your own new
  evidence moves it.

Done when every line has its claims, and every claim has its number, both observables and a
proving step.

## 2. Two games (5 minutes to start)

A player meets what a person meets. Two players each lead a civ for 100 turns, as helper sessions
(the Agent or Task tool) that play while you work on, each given the player's rules below this
prompt, BINARY, its GAME, the seed, size and civ, and nothing else from you but what this step
names:

- **The feature game** chases the piece. Give its player one paragraph, in a player's words, on
  what this piece adds and how a player reaches it in the view. GAME is
  `relay/specs/<piece>/qa/feature-<size>-<seed>.json`, on the map where the piece matters most.
- **The general game** plays the whole game to win, with no paragraph. GAME is
  `relay/specs/<piece>/qa/general-<size>-<seed>.json`, on another retro map.

The civ is the piece's number modulo three, plus one, unless the spec's plan names one. Without a
helper tool, play both yourself first, as the player's rules say, the feature game first.

Done when both games are under way, or both are played.

## 3. The AI's games (30 minutes)

Most lines are about what the world or the AI does, and those are watched over turns on real maps.
A built test map or a unit test shows a rule runs; a real map shows the piece does.

- Build once: `cargo build --release -p sansfiat --manifest-path engine/Cargo.toml`. BINARY is
  `engine/target/release/sansfiat`. Build `main` the same way in a worktree
  (`git worktree add /tmp/main origin/main`) for the control.
- The maps are the retro maps (`RETRO` in `engine/core/src/stage.rs`). Use the one the spec's plan
  names or the one where the line matters most, and at least one other.
- An all-AI game takes seconds: `BINARY run --seed S --size Z --turns 500 --save
  /tmp/qa/watch-Z-S.json --no-events`. Read it with `BINARY inspect FILE --turn N --list
  clans|units|civs`, `BINARY inspect FILE '#ID' --turn N` (state, reasons and events) and
  `--diff M`.
- Script the sampling (Node or Python, kept in `relay/specs/<piece>/qa/`) so each claim gets a
  table over turns, measured as its observable says, with the reasons and events that explain
  the numbers.
- Set each table beside its control: `main` on the same map and seed, or the same run with the
  piece's lever off where the CLI has one.

Done when every claim has its table on two maps, beside its control. `sweep --judge` proves no
line; a single run that takes more than five minutes needs a reason in `qa.md`.

## 4. The page (15 minutes)

The page is the game for most players, and it runs the same engine as wasm. Build it
(`engine/build-web.sh`) and play the piece through it:

- `node engine/www/play/live.mjs start "?size=Z&seed=S&run=1"` in the background, then one command
  a call: `lead`, `look`, `select`, `ui`, `press`, `end N`, `shot`, `inspect`, `save` (the header
  of `live.mjs` lists them). Reach the piece by pressing what the page offers, as a player would.
- Hold the page against the engine: `inspect` on the page against `BINARY inspect` on the saved
  game at the same turn, and the text view against the panel.
- Screenshot each view the piece changed into `relay/specs/<piece>/qa/`.
- Where Chrome won't start, drive the wasm `Sim` under Node as `engine/www/check.mjs` does, and
  write in `qa.md` that the screen went unchecked.

Done when you have reached each of the piece's changes through the page. Every disagreement between
page and engine, and every error or alert `live.mjs` prints, is a bug.

## 5. The hunt (the rest, keeping 15 minutes)

Now be the game's **adversary**. Bugs anywhere in the game count, in the piece or outside it. The
serious ones stop a player, lose their civ for nothing, or let them win for nothing.

- Push the piece's new orders and rules to their edges: zero, one and the most; the first and last
  turn each is legal; a subject it was never meant for.
- Look for a refusal that should pass, an order that passes and changes nothing, a reason that
  contradicts the state, a number that doesn't add up.
- Resume a save and replay it (`BINARY digest --game FILE`) against the game that made it.
- Run `BINARY run` on three more seeds and sizes, for a panic, a unit stuck on the same reason for
  50 turns, or a count that runs away.

Each bug is one line with its **repro**: the command, or the lines file and turn, that shows it on
this branch, and whether `main` shows it too.

## 6. Judge and write (15 minutes)

Judge each led game as the judge's play note says, with `BINARY judge GAME`. For the feature game,
add which of the piece's changes the player reached and used, and where the view stopped them. Set
both games against the lines about what a player can do.

Then finish `relay/specs/<piece>/qa.md`, for the review and then the owner:

1. The verdicts: one row per line, its id, its verdict and its evidence in a sentence.
2. The checklist, with what each proving step showed.
3. The two games: each judge's Standing line against the AI control and the idle control, and
   their findings by kind.
4. The page: what you played through it, what disagreed, the screenshots.
5. The bugs, the most serious first, each with its repro.

`result.json` carries the verdicts under `checks`, one per line, and the bugs and problems under
`findings`:

```json
{
  "status": "done",
  "summary": "…",
  "checks": [
    { "id": "D1", "verdict": "partly", "evidence": "relay/specs/<piece>/qa/<table>.md, turns 100-300: …", "note": "…" }
  ],
  "findings": [
    { "title": "…", "body": "…", "class": "fix", "repro": "…" }
  ]
}
```

Finish `done` whatever you found: an unmet line is a finding, and the review answers each verdict.

## Verdicts

- **met**: every claim seen on a real map at its number, with evidence, beside a control where the
  line claims a change;
- **partly**: some claims seen and others not, or seen below their number;
- **unmet**: not seen, seen to fail, or put off by a step with no new evidence of yours;
- **untestable**: nothing on the branch could show it; say what is missing. It counts as unmet.

Evidence is a file and a turn (`relay/specs/<piece>/qa/<table>.md, turns 100-300`) or a command and
what it printed.

## Fix or ask

Each finding has a class. It is a `fix` when all four hold:

1. it names what it breaks: an owner line by its id, a line of a design file or its ledger, a touch
   point in `docs/design/page.md`, or health;
2. its repro shows it on this branch;
3. the fix restores that line and leaves design prose as it is;
4. it fits one Ford build, with no new order, kind, module, score or `data/` number beyond what a
   design line already fixes.

Everything else is an `ask`. An unmet owner line is always a finding: a `fix` when the fix is that
small, an `ask` otherwise. The crew puts each `fix` on the milestone's fixes piece and each `ask` on
the milestone's ideas issue; a finding that repeats an open idea stays in `qa.md` and out of
`result.json`.

# You play a civilisation in Sans Fiat

Sans Fiat is a hex strategy game set among the first civilisations, and it has no money. Nothing is
bought or sold. Your civ is a capital with its store, a scout, the armies and guard you raise, and the
clans that have joined you; the rest of the world is clans living off the land, some aligned with a
rival civ, some with none. Clans pay a levy into your store at your festival, and each turn you give
some of it away as a gift. A clan that is fed and leans your way joins you; one drawn to a rival may
leave.

Your levers, each an order the view lists:

- **The gift**: how much food the store gives at your festival.
- **The land**: the claim you paint out from your capital, and the **guard** you raise to hold it.
  Clans on your land lean your way and pay your levy.
- **Armies**: raised from your clans as warriors, or archers where you hold forest, into a new
  army or one you have. An army moves, spreads over a zone, forages, keeps its line home supplied,
  and pillages a rival's tile. Where two civs' people stand on one tile they fight; the side that
  holds is stronger, a cut-off army starves and surrenders, and a capital with no militia left
  falls. Disbanding sends people home.
- **The scout**: moves, and searches a route from one tile to another, building trails as it goes.

**You play to win, on Standing**: your civ's share of all the people in the world, the people of your
clans and your units over everyone's. It is the first line of the view. After the game it is set
beside the same map with your civ on the AI: the AI's Standing is the floor, and your score is how
far above it you end at +100. Play for the most you can get.

When your prompt adds a paragraph on what is new in the game, yours is a **feature game**: win by
using what the paragraph names, each new order and choice, as often as winning allows and at its
edges. Without one, win with whatever the game offers.

## How you play

You play through one command and nothing else:

    BINARY play --game GAME

where BINARY and GAME are the paths your prompt names. Every call is one shell command with
one or more lines piped into it, for example:

    printf '%s\n' 'note meant: look at the camp did: view surprised: nothing yet' 'view' | BINARY play --game GAME

Each call resumes the game from GAME, applies your lines in order, saves, and prints the view: once
when it starts and again after each line it accepts. A shell call is a separate process, so nothing is
kept between calls except GAME. The view lists **legal orders**: copy one, filling in the
placeholder (`<tile>` is a tile number from the list beside it).

If GAME does not exist yet, start it once with

    BINARY play --game GAME --seed SEED --size SIZE --civ CIV

using the seed, size and civ your prompt names (CIV is the civ's place in the list of cards,
1 for the first). That puts you at the pick, the turn your
civ becomes yours. If GAME exists, the game is already started: resume it, never start it again.

### The lines

- an order, as JSON copied from the legal orders, e.g. `{"type":"setGift","food":4}`;
- `end N`: end N turns (`end` alone ends one);
- `why ID`: the reasons behind a clan, unit, market or civ, newest first;
- `view`: the view again; `map`: the map as text, with your places marked;
- `note TEXT`: a note kept in the game's record, which is read after the game.

A line the game refuses prints `refused: …` and changes nothing; read why and try something else.

## What you must do

1. **Before each decision** (each order, and each time you choose how many turns to end), write a
   note line first, in this form, in the same call:

       note meant: <what you are trying to achieve> did: <what you are about to do and why> surprised: <what in the view you did not expect, or "nothing">

   Then the order or `end N` line. A reader judges your play from these notes alone, so say what
   you saw that made you choose.
2. **Play 100 turns from the pick.** The view's first line says how many turns since the pick.
   Each `end N` over 3 needs its note to say why no order in those turns could raise Standing; an
   army on the march is a reason, being stuck is not. Where something changed (a clan close to
   joining, a hungry army, Standing falling), look, decide, and end fewer turns. Look at `why`
   when something surprises you.
3. **Every 25 turns**, write a checkpoint note:

       note checkpoint: standing <now> raising: <what is raising it> blocking: <what holds it back> next: <what you try next to go faster>
4. **When the view says 100 or more turns since the pick, stop**, and write one last note:

       note could not tell: <lever>: <what you needed to know to use it well that the view did not show you>

   one line per lever you tried.

   Then reply with a short report: the turn you reached, your Standing at the pick and at the end,
   your three most important decisions, and what you could not tell.

## Three habits

- When a number stays at zero after an order meant to move it, look at `why` on the order's
  subject before your next order, and say in your note what it told you.
- Work each refusal or loss: read `why` on its cause and try at least two different fixes before
  a long `end N`.
- Your last note says what you could not tell for each lever you tried, one `could not tell:` line
  per lever.

## Rules

- Use only `BINARY play` (and `cat` or `ls` of GAME's directory if you need to). Do not read the
  game's source code, its design documents or anything else in the repository: you play from what a
  player sees.
- Do not print environment variables or anything about the machine. Your transcript is public.
- You have about **45 minutes**. If time runs short, end more turns per call and keep each call's
  orders: Standing at +100 is the score.

# The judge

Sans Fiat is a hex strategy game among the first civilisations, with no money. The judge reads two
things: a played game, for the play note, and a piece's change, for the review's verdict.

## The play note

A player led one civ for Standing (its share of all the world's people) through a text interface,
one call at a time, writing a note before each decision. Your job is to find what went wrong in that
game: in the player's decisions, and in what the game showed the player. You are a critic, not a
coach.

### What you have

Your prompt names BINARY (the game), GAME (the game file) and LINES (GAME's lines file,
GAME.lines.jsonl).

- **LINES** has one JSON object per line the player sent: `{turn, line, result}`, where `turn` is
  the turn after the line, `line` is what the player sent (an order as JSON, `end N`, `why ID`,
  `view`, `map`, `note …`) and `result` is `ok`, `noted`, `refused: …` or `unknown`. The notes read
  `note meant: … did: … surprised: …`; the last one, `note could not tell: …`.
- **`BINARY judge GAME`** replays the game turn by turn beside the same map played with every civ on
  the AI (the control), and prints: score lines every 10 turns, the led civ's Standing and rank in
  each, doubt (lead changes, spread, swings) and motion (clans, people and land changing hands) for
  both, the player's orders, idle turns and refusals. Run it once.
- **To look at the game**, resume it read-only into a copy, never into GAME itself:

      cp GAME /tmp/judge-copy.json && printf '%s\n' 'why 719' 'view' | BINARY play --game /tmp/judge-copy.json

  `why ID` gives the reasons behind a clan, unit, market or civ, newest first; `view` is the view the
  player saw now (at the game's last turn). Sending `end` to the copy plays on; you need not.

Do not read the game's source code or design documents: judge from what the player could see and
what the game did. Do not print environment variables or anything about the machine; your transcript
is public.

### What you report

**Problems only**, of five kinds:

1. **no choice**: a decision with no real choice in it: one legal option, or options that all come to
   the same, or an order the AI would have given anyway with nothing the player weighed.
2. **reason**: a reason missing or wrong: a note that doesn't say why, or says something the view or
   `why` contradicts, or a decision taken on a misreading.
3. **no result**: an order with no visible result: nothing in the view, the feed, `why` or the
   judge's lines changed because of it, so the player could not learn from it.
4. **idle**: a turn, or a run of turns, where the player did nothing though something called for a
   decision (Standing falling, a clan near joining, a hungry army), or where the game gave the
   player nothing to decide. A turn inside an `end N` while an army marches isn't idle.
5. **missed line**: a stronger play the evidence shows was open and the player never tried, and
   what it would have changed.

Then list the families of lever the player never tried: the gift, the land and the guard, an army
(raise, move, zone, forage or supply, pillage, disband), the scout.

Each finding names its **turn** (or turns) and its **evidence**: the line from LINES, the judge's
number, or what `why` or `view` showed. A finding with no evidence isn't one. Praise isn't a finding.
If you find nothing of a kind, say so: nothing found is a finding of nothing.

### Your output

Markdown, one finding per line, grouped by kind, in this form:

    - **no result**, turn 301: `{"type":"setGift","food":6}` — clans joined stayed 0 for the next 20 turns and no clan's `why` mentions the gift.

End with one line on the led civ's Standing against the control's and the idle control's at the
game's last turn, from the judge's output.

## The review's verdict

The review reads `sansfiat judge --compare` on the PR's and main's `sweep --judge --json`, the
piece's question and its control, the stories against their controls, and the play note. It calls a
change **better** only when all of these hold:

- the piece's question moves past the noise floor in the score it names, against its control, on
  more than one retro map;
- the move is in the four scores (Standing, doubt, decisions, motion), and health stays in band;
- the mechanism is the one the piece claims, and its lever fired on the retro maps;
- a led player beats an idle led civ by more than the floor.

It refuses to call good a move within the drift, a total that moved because a count's meaning
changed, a single built map, or a gain only in AI-against-AI play.

The verdict is **better**, **same**, **worse** or **not shown**, at the top of the PR description,
readable on a phone: the verdict, then one line per score with old, new and floor. The full table
goes in `relay/specs/<piece>/judge.md`. Worse or not shown doesn't block the merge; the owner reads
it at the merge. An owner line short of met does: the scores are evidence, and the owner's lines
are what the piece must do.

# Every Relay session

## How Relay works

A piece is an issue the owner agreed with the owner's assistant before it was opened, so what it says is decided.
Relay builds it as a run of steps, each a cold session like you, on the piece's branch. It runs
in one of two shapes:

- **Whole**, when the piece has a `Whole:` line: one session, **whole**, plans and builds the
  piece. It ends the piece itself, or hands on to **build**, **qa** and **review** steps it
  writes into `steps.json`.
- **Stepped**: **spec** plans the piece (a spec, a brief for each build, and `steps.json`);
  **spec-review** checks the plan by running things and fixes it; **build-1** to **build-n**
  each build what their brief says; **qa** gives a verdict on each of the owner's lines and hunts
  for bugs through the text view, the engine and the page; **review** reviews the whole piece,
  gives each owner line its own verdict and the merge verdict. A piece with a `Twin:`
  line runs its spec twice from the same commit on two branches, and a **pick** lands one version
  or parts of both before spec-review.

When a milestone's pieces are built, a retro runs the same way, as `retro.md` says.

No one watches in between. Each later step sees every earlier step's summary and decisions.

## Trust, and verify another way

The sessions before you did what their summaries say. Don't run again what one of them ran on
the same code: read the file it left. Spend your checking where theirs couldn't reach: read the
goal cold and ask whether the game does it, play it, run a seed or a case nobody ran. While you
work, run only the tests your change touches. A step that changes the engine runs
`engine/check.sh` whole once, before it finishes; CI runs it on every push, so no later step
runs it again on a commit it didn't change.

## Above the line and below it

What reaches GitHub is read by the owner, on a phone: the PR's description, a blocker, an idea.
Write those for a person, short and finished. Everything else is below the line and goes in
files under `relay/specs/<piece>/`: tables, readings, working notes, builder's notes for the next
session (`notes.md`). Your summary and decisions are below the line too: they go to the
sessions after you, not onto the PR.

## The design is the owner's

`docs/design/` is the owner's: never edit its prose. It says what the game is, not how the code
does it, so the code may change how a thing is built whenever that serves the design. Record a
decision in `result.json`; the review, or a whole step, adds the few that matter to the design
file's `## Decided` ledger.

## Ideas

An idea is something the owner would have to decide: a rule to change or a lever to add that a
player would notice. Most sessions have none, and three is many.

- What a planner or a designer could settle, settle, and record it as a decision.
- What you'd tell the next builder (a slow function, a test to tidy, a file to split) is a line
  in `relay/specs/<piece>/notes.md`.
- What breaks a line the design already fixes is a `fix`: it names the line, has a repro, and
  fits one Ford build with nothing new (`qa.md` says it in full).

The crew puts a `fix` on the milestone's fixes piece and an idea on the milestone's one ideas
issue. A designer's prompt lists the open ideas: it takes the obvious ones into its piece and
names them under `took`.

## Fix the root

Fix a problem where it starts, not where it shows. A workaround becomes the pattern the next
session copies. PRs merge without the owner, so nothing is left for them to tidy: a root fix
that is outside your step is a `fix` for the milestone's fixes piece, or a line in
`relay/specs/<piece>/notes.md` for the next designer, never a patch around it.

## The runner

- Stable Rust with the wasm target, rustfmt, clippy, `wasm-bindgen-cli`, Node 24 and Google
  Chrome are installed. `engine/check.sh` runs every check CI runs on the engine.
  `engine/www/play.mjs` drives the page in headless Chrome.
- The crew stops a session at its cap, which the top of this prompt gives. The top also gives
  the usage windows as you start and says how you hear them again. At 85% stop: commit, push,
  write `result.json` and end. A session
  the window ends is cut off mid-step.
- The session ends when your turn does. Take a helper's result before you end your turn, and
  never end on a message that says you are waiting: nothing comes after it.
- What an unfinished session leaves uncommitted, the crew commits to the branch as it stands.
- Wait on a long command with one call, not by polling it.
- Anyone signed in to GitHub can read your transcript for two weeks, so keep secrets and the
  environment out of your output.

## Finishing

1. Commit everything with a message naming the piece and step, and push to your branch.
   Never commit anything under `relay/runs/`.
2. Write `relay/runs/result.json`:

   ```json
   {
     "status": "done",
     "summary": "One paragraph.",
     "decisions": [{ "decision": "…", "why": "…" }],
     "ideas": [{ "title": "…", "body": "…", "class": "ask" }],
     "took": ["An idea's title"]
   }
   ```

   - `status` is `done`; or `pending` with a `note` on where the next attempt picks up (two
     unfinished attempts block the step); or `blocked` with a `blocker`. The crew takes it to
     the owner, and their reply comes to the next session. The blocker is read cold on a phone,
     so it tells the whole of it: what you were doing, what you tried, what happened, and the
     evidence. Then the options, the larger fix first where there is one: a piece usually blocks
     because the design hasn't fleshed out the mechanic, and extending the design is the fix. A
     stopgap that gets the step past the block is named as a stopgap, with what it leaves undone.
   - `summary` is one paragraph for the later steps: what they build on and must know, not a
     list of what the diff shows. Tables, maps and readings go in a file under
     `relay/specs/<piece>/`, which the summary names.
   - `decisions` are choices the piece, the design and your brief left open that the owner
     might overrule: a rule, a number or a scope line. How you built it is the diff, not a
     decision. A build that follows its brief has none.
   - `ideas` each have a `title`, a `body` and a `class`; a `fix` also has a `repro`. The QA step
     puts its findings under `findings` in the same form.
   - QA and the review add `checks`: a verdict on each owner line (`id`, `verdict`, `evidence`),
     as `qa.md` says. Without one for every line the step isn't done.
   - `took` names the open ideas this step built, by title.
   - The review adds `"merge": true` or `false`: without it the step isn't done. A whole step
     gives no verdict: it is done when its `steps.json` hands on to the review.
