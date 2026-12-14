# #638 build-4 (canvas): the AI wins and defends clans

The rule is built: a clan is won by an army standing alone on its home at the end of a turn (the
`win` step in `core/src/won.rs`, after `claim`): an unaligned clan at once, a rival's in two turns
(the first frees it: `ClanFreed`, `Clan.freed`). A claim wins nobody; Standing is aligned clans and
units. The Reach line (`outlook.rs`) names the army that wins the nearest clan; the judge has the
Reach player (`script::Reach`, `sansfiat story reach`) and counts clan motion per civ (`sansfiat
judge`). Read `relay/specs/638/spec.md` (The AI) and the earlier steps' summaries and
`relay/specs/638/notes.md`.

The planner (`core/src/units/ai.rs`, its numbers `PLAN` in `core/src/data/units.rs`) was built for
a world where the claim won clans: it keeps one army (`muster` raises into it, or a new one only
when it has none), widens its claim towards clans' homes (`claim_plan`), and sends its army to
hold land, take capitals and raid. Under the new rule it wins almost nothing. You make it play by
the new rule, well.

## What the AI should do

The owner's line: "The AI and its planner (`units/ai.rs`) play by the new rule, and makes clever
strategic decisions about which clans to take and which to defend."

- **Take** unaligned clans worth the walk: people against turns, nearer its stores so the line feeds
  the army, before a rival gets there. Free a rival's clan when the rival can't answer within the
  two turns, and come back for it. More than one army is how a player wins several clans at once:
  raising is Standing-neutral, and costs food and the clans' work. A party small enough to live off
  the land (`PLAN.party`) may be the right tool.
- **Defend** its clans: a rival army on, or marching to, one of its clans' homes is answered by an
  army that can get there (a shared tile aligns nobody, and the armies fight), and a clan of its
  that a rival freed is won back once the rival leaves. A clan worth more is defended first; a
  clan it can't save isn't chased.
- **Keep** what it does now that still serves Standing: feeding its armies, holding its capital,
  taking a capital it outweighs. `claim_plan`'s aim at clans' homes no longer wins them: change
  what the claim aims at if it helps (the claim's rules are out of scope; the planner's use of them
  is yours).
- Each army's reasons (`w.note`) name the clan it goes to win or defend and why, so a player
  selecting it on the page reads the plan.

The planner has no order the player lacks, draws no random numbers, and runs every turn for every
AI civ: keep it as cheap as it is (`sansfiat bench --size large 8 --after 50` before and after; say
the numbers). Add to `ai.rs` past 600 lines only by moving the clan part to `units/ai_clans.rs`.
Every new number goes in `PLAN` with its `note`.

## What proves it

Read the AI on the retro maps one game at a time (a small game is about 2 s): `sansfiat run --seed N
--size S --turns PICK+200 --events-json` for all-AI games, `sansfiat story reach ... --save F` with
`sansfiat judge F` for the Reach player against the AI on the same map, and `script::Auto` led games
(`sweep_led.rs`'s `led_run`, or a `story` you add) for AI-led against idle. No sweep: build-5 runs
it on what you leave.

- On all seven retro maps, all on the AI, 200 turns past the pick: every civ that survives wins
  clans by army, frees rivals' clans, and answers its own freed clans. Clan motion is of the
  order of the base's claim motion (`relay/specs/638/base.md`: 19 to 57 changes a game).
- On small 2, small 6 and medium 8, the civs the m5 retro read: the AI-led civ ends above its idle
  self, and the Reach player's margin over the AI-led civ is smaller than on the base (Reach 89.5%
  against the AI's 33.8%, 51.7% / 26.7%, 51.9% / 16.3%).
- Sampled reasons: every 20 turns, each AI army's latest note names a clan, a rival army, a
  capital or its post, and they are the ones the map would suggest.

Watch at least one game on the page (`www/play/live.mjs start "?size=small&seed=2&run=1"`, watch,
`end 10` a few times, shots of the clans changing colour) and say what you saw. Put the readings,
map by map, and what you chose and why, in `relay/specs/638/canvas.md`.

You may change the easels' work where the AI needs it (the Reach line's key, `script::Reach`, the
views' words), and say so. Where a target can't be met without a rule change, stop at your best
and say which and why: that is a finding, not a failure.

`check.sh` whole, once, before you finish; the digest pins move (bump `SAVE_VERSION` only if the
save's shape changes).

## The lines you own (from `checks.md`, word for word)

- D6: The AI and its planner (`units/ai.rs`) play by the new rule, and makes clever strategic decisions about which clans to take and which to defend.
- Goal (its AI): As a player, I win a clan by sending a warrior to stand on its home, and I can see on the page and in the text view which civ each clan belongs to and when one more turn will make a freed clan mine. The AI wins and defends clans the same way.
