# claude-530 AMENDMENTS [claude]

## Amendment 1 (6 Dec 2026, 21:30Z, before any fit, score or chat): gate P5 failed as written and is replaced

**What failed.** P5 asked that the 250M file (`S250.tokens.u16`, sha afaf9181) be byte-equal to the head of the 737M stream. On Wick, `cmp` after the 64-byte headers reports the first difference at byte 199,993,971, token 99,996,985. The first 99,996,985 tokens are equal.

**Cause: my gate was wrong, not the data.** I wrote P5 from memory ("the first 250M") without reading how the file was made. claude-506 PROTOCOL.md pins it: S250 is a record-aligned slice of the stream in three ranges, stage 1 `[0, 99,996,981)`, stage 2 `[100,002,311, 199,998,356)`, SFT `[200,004,906, 249,999,769)`, with one-token records left out. It is not a prefix, so the comparison had to differ near token 99,996,981, and it did.

**What P5 was for.** The constants must come from text that the model (Z22), the read (dev2) and the three-token table never trained on. All three were made from S250 only (claude-521 REPORT, claude-529 ORDER, claude-506 PROTOCOL).

**Replacement, P5'.** (i) Every token of S250 comes from stream positions below 249,999,769 (claude-506 PROTOCOL.md, quoted above; the measured equal head of 99,996,985 tokens agrees with the first range). (ii) `fit` refuses to run unless its lowest fit token lies at or past `--after-token`, default 300,000,000; the value it used is written into the weights file and reported. P5' rests on a document for (i), not on a byte comparison; the REPORT says so.

**Not changed.** Bars, arms, predictions, the other four gates.

**Machine note.** Wick was busy at the preparation step (load 20, two scorer jobs of another unit, swap full). The run uses at most 8 threads at low priority; this changes wall time only.

## Amendment 2 (6 Dec 2026, 21:40Z, before any fit, score or chat): fresh-context review of the ORDER and tool

Verdict FIX FIRST; seven findings. The reviewer found no difference between this tool's vote, bucket, constant and mix code and claude-529's, and no leak of the target. Applied:
1. A model mass of zero would have stopped the run. The target mass is now raised to 1, as the served mass function does. claude-521 counted no zero on DEV-tune, so gate P1 is unchanged.
2. Gate P3 ran the stock loop only and could not see a fault in the read path. **Gate P3b added:** `chat` decodes every prompt with each arm's table forced to weight zero, through the votes, buckets and choice, and stops unless the ids equal the stock reply.
3. Fit set: records of 64 tokens or fewer were not compared with DEV-tune; they are now compared whole (test extended). Not closed and stated as limits: near-duplicates are not caught; that the model, read and table saw only the 250M slice rests on their units' documents.
4. BASIS section 1 overstated gate P4; reworded (it checks the formula and rounding, not the proposal).
5. BASIS section 2 now says the choice compares floored masses.
6. "Paired band" in the bars means: `claude500-q0 tally --paired T3=S250-kn3.u64`, the record bootstrap of 1,000 resamples of the difference in micro-BPB, both ends below zero.
7. Cost: with the parity arm the votes are computed twice; expect more than an hour on a busy machine.
Not reviewed (the reviewer ran out of budget): the reply loop against `ChatModel::reply` line by line (gates P3 and P3b test it on the real model), and that every head row sums to 2^24 (the tool's test checks the product sums to 2^48 on a small model; gate P4 checks it on the real one).

## Amendment 3 (6 Dec 2026, 21:37Z, before any score result was read)

Owner, 21:36Z, verbatim: "why the fuck are you still running training when your mechanisms still do not work and cannot produce working models - thought you said you were going to fix that first?"

Coordinator ruling that followed: stage (b) is dropped. No CUDA build path is requested and no training of any kind is ordered from this unit.

Changes to the ORDER:

- The REPRODUCE bar no longer orders a trainer build. Meeting it means only that the read scores inside the integer decoder on frozen weights as the census said.
- Nothing trains until the read decodes the eight everyday prompts. This unit's own prediction is 0 of 8 answered; if that holds, the REPORT says the read does not produce a working model and no training follows from it.
- What this unit ran that fits anything: 67 counted constants per arm from 1,000 held-out records (3 minutes, CPU, no gradient). The read itself was fitted in claude-529 (3 minutes, CPU). No model weights are trained here.
