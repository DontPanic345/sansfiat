# Build 11 — Main waves 25 to 27 of 32

Measure **shards 384 to 431 of 512** on the control, main at `517050fc568b6cb6154479eb88afd60f7f29fb04`. From `relay/specs/559/`, run:

```sh
python3 campaign.py run main 384 431
```

Repeat it while it exits 75: each call is one foreground call with a ten-minute timeout, and the waves take about
4 hours in all. Commit and push the records and receipts each time a wave completes. `worker.md` explains the faults.
Do nothing else while it waits, and start nothing else on hosted runners.

A row that times out or doesn't build is a result: keep it. Never edit a record, drop an identity or change a test. If
the session nears its end with shards outstanding, commit, and finish `pending` with the command to repeat. Done
when the command exits 0 for the whole range.
