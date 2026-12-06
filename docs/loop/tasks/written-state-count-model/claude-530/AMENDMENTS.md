# claude-530 AMENDMENTS [claude]

## Amendment 1 (6 Dec 2026, 21:30Z, before any fit, score or chat): gate P5 failed as written and is replaced

**What failed.** P5 asked that the 250M file (`S250.tokens.u16`, sha afaf9181) be byte-equal to the head of the 737M stream. On Wick, `cmp` after the 64-byte headers reports the first difference at byte 199,993,971, token 99,996,985. The first 99,996,985 tokens are equal.

**Cause: my gate was wrong, not the data.** I wrote P5 from memory ("the first 250M") without reading how the file was made. claude-506 PROTOCOL.md pins it: S250 is a record-aligned slice of the stream in three ranges, stage 1 `[0, 99,996,981)`, stage 2 `[100,002,311, 199,998,356)`, SFT `[200,004,906, 249,999,769)`, with one-token records left out. It is not a prefix, so the comparison had to differ near token 99,996,981, and it did.

**What P5 was for.** The constants must come from text that the model (Z22), the read (dev2) and the three-token table never trained on. All three were made from S250 only (claude-521 REPORT, claude-529 ORDER, claude-506 PROTOCOL).

**Replacement, P5'.** (i) Every token of S250 comes from stream positions below 249,999,769 (claude-506 PROTOCOL.md, quoted above; the measured equal head of 99,996,985 tokens agrees with the first range). (ii) `fit` refuses to run unless its lowest fit token lies at or past `--after-token`, default 300,000,000; the value it used is written into the weights file and reported. P5' rests on a document for (i), not on a byte comparison; the REPORT says so.

**Not changed.** Bars, arms, predictions, the other four gates.

**Machine note.** Wick was busy at the preparation step (load 20, two scorer jobs of another unit, swap full). The run uses at most 8 threads at low priority; this changes wall time only.
