# Build 3: main shards 0 to 47 of 512

Command: `python3 campaign.py run main 0 47`, repeated while it exits 75.

State at stop (commit eff068c):
- Range 0 to 47: 238 of 272 identities recorded in mutants/main/wave-01.jsonl.gz, 34 outstanding.
- Exit 2 (fault): identities 14, 15, 526, 527, 1038 have no row after three attempts.

Evidence (GitHub runs, shard jobs 14 and 15):
- 50997549666 and 50995889777 (earlier waves) completed without fault.
- 51009448756 (request main-20261222082035-0279de): shard (15) cancelled at 08:40:52 after 2 mutants; shard (14) cancelled at 08:43:51 after 2 mutants. Each log ends `ERROR interrupted` then `The operation was canceled.`
- 51016793241 (request main-20261222090002-f40279): shard (15) cancelled at 09:20:12 after 2 mutants; shard (14) cancelled at 09:32:10 after 3 mutants. Same log ending.
- Neither run hit worker.yml's 150-minute timeout or the 125-minute deadline. No code error appears in the logs before the cancel.

Not done: no record edited, no identity dropped, no test changed, the attempt limit not raised.
