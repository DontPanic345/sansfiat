# #700 progress

Whole step, done:

1. The rule: `leaning::stand` (the `stand` step after `claim`): an army alone on a clan's home wins
   unaligned clans, frees a rival's (`Clan.freed`, `ClanFreed`, `By::Army`), keeps its own.
   `leaning::land` is gone: land makes nobody's clan, at founding too.
2. Standing: clans and units only (`stats::standing`); `Parts` and the judge's land parts gone.
3. The Reach line names the army that can stand on a clan's home within `units::clan_reach` (two
   turns' march of a store), not a claim; the text view's claim line no longer offers a claim in
   reach, and its legal list offers "the clan in reach" move.
4. Views: the text view's "clans your armies can reach" with whose each is; the page's clan panel
   (Civ, "None · freed by X", Next turn); `game.inspect` gives `civ` and `freed`; feed `clanFreed`.
5. The planner: `units/ai_clans.rs`, the step order in `direct`, two bands of one warrior
   (`PLAN.bands`, `band`, `clan_march`, `rival_clan`, `defend`); readings in `ai.md`.
6. The judge: `script::Reach` and the led games' fourth control (and the AI's row) in `sweep_led.rs`.
7. Stage tests `army-wins-clans`, `nobody-wins-a-contested-clan`; `siege-and-fall` updated;
   page script `www/play/stand.mjs`; a text-view game on small 2 (`game/`).
8. Design ledger: clans.md 7–8, war.md 15–16, page.md 7. SAVE_VERSION 35.

Handed on (build-1): the page on small 2 with live.mjs beside its control, and the sweep.
