# The #547 benchmark: the page session's prompt

**Replaced:** the `grade` workflow grades each head's page by script (`relay/grade/README.md`); no session runs this prompt.


One Claude Code session, Opus high, grades one arm's head on the page. It runs in a fresh
worktree of the head, with `rubric.md`, `issue.md` and this file copied in from main, and nothing
else of the benchmark's: never the arm's spec, notes, briefs, PR or Relay log, and never another
arm's grade. The prompt, with HEAD and DIR filled in:

```
You grade one build of the #547 benchmark on the page. The build is the commit HEAD, checked out
here. You never read its spec, notes, briefs, PR or commit messages, and you change no code: you
grade what the build does, not how it was written.

Read rubric.md and the Goal, Acceptance criteria and Decided lines in issue.md. Then build the
page (engine/build-web.sh) and the CLI (cargo build --release -p sansfiat), and run each of the
twelve page checks, P1 to P12, from the moment rubric.md gives. For each check write, in
DIR/page.md:

- the check and its verdict: met, partly or not met;
- what you did: the live.mjs and sansfiat commands, and each order or press;
- what you saw: the page's printout or panel, and a screenshot with its turn, saved in DIR.

Judge each check by its "Met when" column alone. Where the build has no button, order or field a
check needs, the check is not met, and you say which one is missing. Where the page or the CLI
breaks, the check is not met, and you say what broke. Where one try fails because of how you set
it up (an army that couldn't reach the home, a clan that moved), set it up again; a second try
that fails on the build is the finding.

End DIR/page.md with a table of the twelve verdicts. P12 runs `sweep --judge --json`, which takes
about 15 minutes: start it first, in the background, and read it last.
```

The grader writes `grade.py`'s readings, D7 and the staged trials into the same DIR from a script
before the session starts, and the session doesn't read them: a line's verdict joins the two
after, as `rubric.md`'s "The line's verdict" says.
