# #700 progress

Plan (whole, one session):

1. Core rule: `leaning::stand` (a `stand` step after `claim`): an army alone on a clan's home wins
   unaligned clans, frees a rival's (`Clan.freed`, `ClanFreed`), keeps its own. `leaning::land`
   is gone: land makes nobody's clan. Done.
2. Standing: clans and units only (`stats::standing`; `Parts` and the judge's land parts gone). Done.
3. Outlook (Reach line): names the army that can stand on a clan's home, not a claim.
4. Views: text view and page show each clan's civ, and "one more turn makes it yours";
   `game.inspect` gives `civ` and `freed`.
5. AI planner: wins clans with its armies, defends its own.
6. Judge: the Reach player as a fourth led control.
7. Stage tests; design ledger; evidence on a retro map; check.sh.
