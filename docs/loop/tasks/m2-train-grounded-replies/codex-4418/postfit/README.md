# Replaying the 4418 post-fit census

Build and run this Rust program on Wick against the four sealed teacher JSONL
files. Do not copy those receipts to a workstation. The CLI is:

```text
uor-4418-postfit-constraints OUT.json ARM1 ARM2 ARM3 ARM4
```

Pass the arms in any order. Each input is independently authenticated by the
surrounding custody/run manifest; the result records an arm name derived from
the sealed filename. The analysis rejects any arm that is not exactly 670 rows,
does not contain exactly 36 turns and 36 EOS rows, or violates its strict wire
schema and native score/address invariants.

