# How Sans Fiat gets built

One person with a few hours a week, Claude Code on a Pro plan, Codex on the crew's runner for
art, and money for sound once the game earns it. The process turns those hours into a finished
game by spending the owner's time on taste and decisions, and the plan's tokens on everything else.

## 1. The loop

1. Vision, design, proposal, pieces, Relay, play, retro, and round again.

2. **Vision.** `docs/design/vision.md` says what the game is, and one vision per system
   says how that system should feel to play. The owner tells them as stories; Claude drafts
   and the owner corrects.
3. **Design.** One file per mechanic in `docs/design/`, with its rules and the numbers that
   are decided. The owner owns the prose. A piece's review adds what the piece decided to a
   Decided ledger at the foot of the file, so the design keeps up with the code and the
   owner promotes or strikes each line when they next plan.
4. **Proposal.** A milestone in `docs/proposals/`, written in a planning session: the pieces,
   each as the issue Relay reads, with its goal and acceptance criteria. Game pieces and Relay
   changes are separate files.
5. **Pieces.** Opened once the owner has read the proposal. Big by area: a piece is a system
   the player meets, not a fix around an edge. Once a piece is open its issue is the piece,
   and the proposal is a record.
6. **Relay.** Builds each piece in cold sessions and merges it when its review says so. The
   owner's only stops are a blocker's reply and a merge the crew wouldn't make.
7. **Play.** A session plays each piece before it merges, and its note sits on the PR. The
   owner plays main at the end of a milestone.
8. **Retro.** A planning session reads the milestone back from several angles and writes
   `docs/proposals/<m>-retro.md`. The next proposal starts from it.

## 2. The owner's hours

| When | What | How long |
|---|---|---|
| Weekly | A planning session: the proposal, or the retro | 1–2 hours |
| Between things | A blocker's reply; a merge the crew held back; a look at a PR's screenshots and play note | Minutes, from a phone |
| End of a milestone | Play main; dictate what was good and what wasn't | An hour |

1. Everything else is a session's job. If something needs more of the owner than this, the
   process is wrong, not the owner.

## 3. Visions

1. A vision is one page per system: a story of play first, then the rules that fall out of it,
   then what it needs before it can exist, then what it isn't. It guides a planner cutting
   pieces and a designer settling a spec, so it says how the system should feel, not what its
   numbers are.

| Vision | File | State |
|---|---|---|
| The game | `vision.md` | Written |
| Land and war | `war.md` | Drafted from the owner's story |
| Technology | `technology.md` | Drafted from the owner's story |
| The page | `page.md` | Drafted |
| Winning | `vision.md`, Winning | The first way to win is chosen in M3 |
| Time, distance and labour: the day as the yardstick | `labour.md` | Drafted from the owner's M3 notes |
| Settling and farming: fields, the home choice, towns | `farming.md` | Drafted from the owner's M3 notes and `roadmap.md` M4 |
| Animals: herds, pack animals, horsemen, the camel | `animals.md` | Drafted for M5 |
| Goods: beer first, then salt, obsidian, shells, beads | `goods.md` | Needed before M6; `relay/retro/m2/history.md` has the material |
| The wide world: biomes, deserts, ranges, steppe | `map.md`, grown | Needed before M7 |
| Routes with rests: campsites, caches, caravanserai | `routes.md` | Needed before M7 |

2. A design file holds rules and relations, never values: "a floor", "more than", "a small
   share". The values live in `engine/core/src/data/` so a build can tune them, and a design
   file names a number only to say that one exists.

## 4. Proof and scores

1. **The page proves a piece.** A piece is done when its change works on the page: each
   acceptance criterion can be seen there, in a game on a retro map, and a play script or
   screenshots show it.

2. **The stage and the sweep support it.** A stage test shows a rule works on a built map, and
   `sansfiat sweep --judge` measures the scores below on the retro maps against a control. Both
   are evidence for what the page shows, never a stand-in for it.

3. The scores, in this order:

   1. **Standing.** A civ's share of the world's people who live on its land or in its clans.
      The score the game is played for, until the vision names another.
   2. **Doubt.** Whether a led game is ever in doubt: the lead changes hands after the pick, the
      spread between first and last opens and closes, and some games end before the limit.
   3. **Decisions.** What the player can do each turn that changes Standing, and what the AI
      does: orders per hundred turns, and levers pulled more than once.
   4. **Motion.** The world keeps moving after the pick: people, land and clans change hands.
   5. **Health.** No clan starves for a reason the rules don't intend, such as days spent on
      work that yields nothing, the pre-game ends on its own, nothing panics, and a build gives
      the digest it gave before. Health is a band the judge holds, not a goal. How many starve
      is the world's consequence, and no piece tunes against it.

4. An acceptance criterion that a number checks names Standing, doubt, decisions or motion,
   with its control. Camps kept and clans joined are health: they say the machinery runs, not
   that the game moved.

## 5. Pieces

1. **Big by area.** A piece is a system: land, armies, the page. Its builds are cut by area
   too, each with room to spare; M2's longest session used a third of its context and half
   its time.
2. **One goal**, a change the player or the AI shows, with acceptance criteria that hold on
   the page. A piece that changes no behaviour is a refactor, and its proof is the digests.
3. **The owner's stop is the merge.** The review's PR description carries the steps table,
   each criterion's evidence, the play note, the design edits and the screenshots, so a merge can be judged
   from a phone.
4. **No surprises.** A piece lists what's decided and what the designer settles. The designer
   settles by reading first and running second, and asks only when a choice would change the
   goal.
5. **Design keeps up.** What a piece decides, its review appends to the `## Decided` ledger
   at the foot of the design file, below its `---`, one line per decision with the piece's
   number, in the same PR. The prose above the ledger is the owner's: in the weekly planning
   session they accept a line by moving it above the `---`, promote it into the prose, reword
   it, or strike it. Designers read the whole file, ledger
   included, so nothing waits.

## 6. The plan

1. Relay runs on the owner's Pro plan, beside the owner's own sessions. Its pacing is in
   `relay/README.md`: a step starts only while the 5-hour window is under 75%, and a stop restarts when the window resets. The week is the real limit: an
   M2-sized piece took about 4 weekly points, and a retro or a proposal session takes 10–15.
   Plan on half the week for Relay and half for the owner: about six M2-sized pieces a week, or
   three M3-sized.

2. A planning session reads the retro and the proposals, not the angle files. Those are the
   evidence, and the retro cites them.

## 7. Art and sound

1. Art is on the Codex track. A system's sheet is drawn once its look has stood through a
   milestone (`roadmap.md`, The look and the sound), and until then the page draws placeholders
   to the atlas the sheet will fill, so the swap is a file, not a piece.

2. **The art brief** is `engine/www/assets/atlas.json`, which names every cell and its size, and
   `docs/proposals/boon-year-art-study.png` as the style reference. A Codex build generates one
   sheet with Codex's built-in image tool. It then critiques the sheet in the atlas and on the
   retro maps. It revises the sheet and cuts again, up to the limit its piece sets (three
   generated images for the first sheet). The source sheet is committed to
   `docs/proposals/map-art/`, beside the studies. The cut atlas is committed to
   `engine/www/assets/`, beside the manifest. The page serves those checked-in files. Each sheet
   goes through its own piece and PR, and the game piece in line waits for it. Licences go in
   `docs/art/LICENSES.md`.

3. **The sound contract** is a manifest, not a conversation: `www/assets/sounds.json` maps each
   feed event kind to a file name. Sound is commissioned from a sound designer, who drops files
   into `www/assets/`, checked by the play scripts' screenshots. Nothing runs against a service
   at play time: the page is files on Pages.

## 8. Engineering under scarcity

1. A refactor is digest-safe, or it's a rule change in disguise.
2. Judges over eyes. Whatever a session can measure, it measures; the owner's eyes go on feel.
3. One door for orders, for the player, the AI and the automatic player alike.
4. Relay stays small. When something goes wrong, look first for what could come out.
