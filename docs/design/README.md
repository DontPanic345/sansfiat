# Design

What Sans Fiat should be: the vision, plus one file per mechanic with its rules. The owner writes and owns these files. A file holds rules and relations, not values: the numbers live in `engine/core/src/data.rs`, where a build can tune them. A vision file (`war.md`, `technology.md`, `page.md`) tells a system as a story of play first; `../process.md` says what one holds and which are still to write.

A spec builds what these files say and the piece decided. A question they leave open, the session settles the way they point and records the decision on its step. Relay sessions never edit the prose. Each file ends in a `## Decided` ledger, its decision record: a few lines, each a choice that shapes the game, in the game's words, with the piece's number. How a rule is built is not in it: the code as built says that, and a later piece may change it. A detail is pinned there only once it has churned. A new line goes below the `---` at the foot of the file. The owner accepts a line by moving it above the `---`, or promotes it into the prose, rewords it, or strikes it. Read the ledger as part of the file, both sides of the line.

Headings and statements are numbered, and so are `../roadmap.md`, `../process.md` and `../architecture.md`: cite a statement as `clans §3.4`, the section then the statement. A new statement takes its place in the sequence and the ones after it are renumbered; a list that follows a statement ending in a colon belongs to that statement.

Nothing here comes from the prototypes' docs, which describe what was built rather than what the game should be.
