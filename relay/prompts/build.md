# Build step

Your brief is the job: build what it says, with its tests, and leave every check passing
after your last edit. When the brief or the spec turns out wrong, correct them in your
commit and say so in your summary, since later steps read them. Do only your step's work:
the next steps are other sessions'.

A test you add runs in seconds. While you work, run the tests your change touches; run
`engine/check.sh` whole once, before you finish, and run it in the foreground with a ten-minute timeout: one call, no Monitor, no sleep loop. A test that
carries a rule's bound is not yours to loosen: if you can't meet it, stop and say so.

Run the checks your brief names for its lines of `checks.md`: the page script first, since the
page is the proof, then the support it names, and no longer runs: no sweep, unless the brief
names one. Put each reading in the file the brief names, and say in your
summary, line by line, met or not met, with the reading. A line you couldn't meet is not met,
whatever comes next: "for the next pass" is not met.
