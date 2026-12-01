# Masked recurrent weight training

The trainer calls the 814b5012 banded native V4 forward/backward operator. It locates the penultimate layer's six typed key, value and query slices by matching all 18,432 words against the stock optimizer layout and verifying the unique match, type, length and adjacency. It reuses the stock cubin and optimizer with the stock coordinate offsets, cursors and limits; it sends rate zero for every protected slice. The saved checkpoint must agree byte for byte with the parent after replacing only the declared typed projections, and each protected optimizer moment must remain zero.

Build the driver in a stage containing the same native-vector, cudarc, stock source, host driver and AOT SM89 cubin as the [4409 driver](../../codex-4409/fitter/README.md). The included 4409 build script verifies the source and binary identities. Run its machine-code audit on the new executable. No CUDA source modifications are required.

The finite test resets each synthetic lane to BOS. It checks a zero-mask and a zero-rate update, full flat CUDA gradients and raw carry/shift against independent Rust, verifies the effective allowlist, reloads the saved checkpoint and compares original-ID elections. The real fitter consumes four complete histories per update, checked for contiguous answer-only masks. The preflight requires 24 groups and verifies that the two tapes have identical per-row prompts and exchange the entire answer suffix within each passage version. The rotation and the coordinate-indexed update seeds are independent of the arm. All fits start at the pinned parent with zero moments.

```text
v4-recurrent-transfer preflight ALIGNED.jsonl SHA EXCHANGED.jsonl SHA
v4-recurrent-transfer finite PARENT {write,query,joint} NEW_DIR
v4-recurrent-transfer fit PARENT {write,query,joint} TAPE.jsonl SHA NEW_DIR
```

Use the unit release for physical training. Finite receipts report the numbers of changed parameter words in key, value and query order, each with its Q12 diagonal followed by its Q15 shears. The fixed writer and full artifact size are checked at serialization.
