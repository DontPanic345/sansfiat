# build-4 (canvas): the planner plays the rule, and the proof

Read `relay/specs/547/spec.md` whole: "The planner", "The question, the scores and the control" and
"Left unsettled" are yours. The easels gave you:

- build-1: `script::Reach` and the sweep's fourth control; each civ's row (Reach, planner, idle,
  watched). Main's control: `relay/specs/547/judge-main.json`, `.txt`, `control.md`.
- build-2: the rule (`leaning::win`, `Clan.freed`, `ClanFreed`), Standing without land, two stage
  tests. Today's planner under the rule: `judge-rule.json`, `.txt`, `rule.md`.
- build-3: the Reach line's army part, the text view, the page's clan panel and feed, a page script
  (`views.md`).

You may change the easels where the painting needs it; record it.

## What to paint

The AI and its planner play by the new rule and make clever strategic decisions about which clans to
take and which to defend. `units/ai.rs` is over 600 lines: put the clan work in a new
`units/ai_clans.rs`, called from `direct` and `muster`. Read `rule.md` first: it shows what today's
planner does under the rule (its `raid` aims at land, a clan's home first).

- Take: choose clan homes by worth (people; unaligned in one turn, a rival's in two) against walk,
  pack and the rival armies near. Think about what a good player does: sweep the unaligned clans near
  home early, take a rival's clans where its armies aren't, and come back for a freed clan before the
  rival does.
- Defend: a rival army on or heading for its clans' homes; a clan freed from it this turn, which any
  army of its standing there wins back in one turn.
- Armies: how many and how big, if the rule wants more than one party out.
- Every number in `data/units.rs` (`PLAN`) with a `note`. A note on each army's choice (`w.note`), so
  `sansfiat inspect` on an army says which clan it went for and why.
- Rust tests in `core/tests/` for the choices you can set up on a staged world (seconds each).

## What proves the painting

The sweep against the control, read in Standing and doubt, and a game you play. Run
`sweep --judge --json` (about 6 minutes; wait with one call) as often as you need while tuning, and
`judge --compare` against `judge-rule.json`. At the end, run it once into `judge-piece.json` and
`.txt`, and write `relay/specs/547/evidence.md`: the tables of the spec's scores, main
(`judge-main`) beside the piece (`judge-piece`), with `judge-rule` as a middle column, and each civ's
row. Say plainly what the numbers show, against the spec's list of what would show the piece worked.
None of them is a pass mark; if the planner can't make the rule play well, say what you found.

Confirm the mechanic in play, and put what you saw in `evidence.md`:

- on small 2 as Red with `sansfiat play`: win an unaligned clan with an army, free a Blue clan and
  take it the next turn, and see the AI answer (does it come back for its clan?). Then `sansfiat judge`
  the game;
- on the page (`www/play/live.mjs`): the same orders, the clan's panel and the feed; a shot of each in
  `relay/specs/547/`.

Health must hold in every sweep: 7 of 7 pre-games by centres, no panic, no digest mismatch.
`engine/check.sh` passes before you finish. Bump `SAVE_VERSION` if the digest moved (the planner
changes the AI's games).
