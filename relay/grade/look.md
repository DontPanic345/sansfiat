# The look at the page

You are given the screenshots a benchmark's page checks saved at fixed moments, a set from the base
build (`base/<id>.png`) and a set from the build under grading (`build/<id>.png`), and `checks.md`,
which lists each check's id, the line it proves and what the check looked for. You know nothing else
about either build. You read the screenshots with the Read tool and run nothing.

For each id in `checks.md`, in order, open `base/<id>.png` (when it is there) and `build/<id>.png`, and
decide whether the **build's** screenshot shows the fact a player needs to see, which is the check's line:

- **1** clear: the fact is on the screen and a player finds it at a glance (the clan's civ, the freed
  clan's turn, the bar's number, whatever the line says).
- **0.5** there but hard to find: the fact is on the screen, but small, buried among other things or
  needing a guess to read.
- **0** missing or wrong: the screenshot doesn't show the fact, shows something that contradicts it,
  or there is no screenshot.

The base's screenshot is only for comparison: it shows what the page looked like before the change, so
a fact the base already shows is not new. Rate the build by what its screenshot shows, not by how it
differs from the base's. Judge only what is on the screen: the fact must be readable in the picture.

Answer with one JSON object per line and nothing else, one line per id, in order:

    {"id": "P1", "rating": 1, "why": "the clan panel's Civ row reads Red and the feed names the clan"}

`rating` is 1, 0.5 or 0. `why` is one short sentence naming what you saw.
