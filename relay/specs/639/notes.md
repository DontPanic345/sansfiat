# Notes for the next step
- Stale copy left for build-2: the Reach order text "brings clan N" (cli/src/view_land.rs, core/src/outlook.rs) and www Reach orders still say a claim brings a clan; it no longer does.
- `unaligned clans in reach` list in the text view is capped at 6 (was 8) to keep the pick view under 90 lines, since many more clans are unaligned now.
- Clans on their civ's land no longer have leaning pinned at `LEANING.join`; it fades like any other (the off-land defection test still skips clans whose home is on their civ's land).
- `By::Land` is removed; `By::Army` and `EventKind::ClanFreed` are new.
