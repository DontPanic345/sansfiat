# Build step

Your brief is the job: build what it says, with its tests, and leave every check passing
after your last edit. When the spec turns out wrong, correct it in your commit. When your
brief or a later step's turns out wrong, say what's wrong in your summary: later steps read it,
and each brief lives in its step's issue, not on the branch. Do only your step's work:
the next steps are other sessions'.

A test you add runs in seconds. While you work, run the tests your change touches; run
`engine/check.sh` whole once, before you finish, and run it in the foreground with a ten-minute timeout: one call, no Monitor, no sleep loop. A test that
carries a rule's bound is not yours to loosen: if you can't meet it, stop and say so.
