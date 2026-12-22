# Build 23 — Branch waves 25 to 27 of 32

Measure **shards 384 to 431 of 512** on the commit named in `branch-target.md`. From `relay/specs/559/`, run:

```sh
python3 campaign.py run branch 384 431
```

Repeat it while it exits 75: each call is one foreground call with a ten-minute timeout, and the waves take about
4 hours in all. Commit and push the records and receipts each time a wave completes. `worker.md` explains the faults.
Do nothing else while it waits, and start nothing else on hosted runners.

A row that times out or doesn't build is a result: keep it. Never edit a record, drop an identity or change a test. If
the session nears its end with shards outstanding, commit, and finish `pending` with the command to repeat. Done
when the command exits 0 for the whole range.
