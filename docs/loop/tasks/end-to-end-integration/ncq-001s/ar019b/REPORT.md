# AR-019b.1 corpus construction
Native frozen ByteBPE constructor executed on Wick. Books 11,98,345 qualified with 15,9,7 complete paragraph cuts and 51,24,24 heuristic sentence cuts. Book84 rejected (3 paragraph cuts,21 sentence cuts), no replacement. 15 streams of 1024 tokens, 15360 planned model steps; no inference performed. Manifest SHA256 5e1cd200e5e1a92d2ac091802cd9959b7dce4d6a9206ab24451e3166d1378b2a. Separate Python structural audit verified raw source hashes, eligibility, exact token multiset, permutation coverage, token hashes and fixed-terminal paragraph reversal. Boundary semantics and independent native decoding audit remain pending. Implementation choices: byte offset at 20 percent, ceil token boundary snapping, xorshift64 seed 19019019+book ID. Sentence detection heuristic, not linguistic ground truth. Initial build without sourced environment failed /tmp quota; retry with persistent scratch succeeded. No checkpoint or S21 TEST accessed.

## AR-019b.2 frozen native falsification

Registered before execution at commit 251320f7d. Frozen original checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and frozen corpus manifest SHA256 5e1cd200e5e1a92d2ac091802cd9959b7dce4d6a9206ab24451e3166d1378b2a. The native release experiment exited zero with 15 streams and 15,360 actual token steps. Reference/prepared greedy output, coarse and fine state, carry and original physical KV memory were equal at every step; writer-key physical lag was asserted. 240 genuine sampled native next-token hierarchical losses. Raw JSONL SHA256 98b3df18d9d1820068f5e87268b8eae1d0b055507c8474187bd37af42f479ff6. Independently saved-only audited: 15,360 token/next-target checks, 240 loss samples and original coarse+fine loss equality, stream totals and manifest identities. No training, production modifications, checkpoint promotion, or sealed S21 TEST access.

Native correct next-token counts per stream (1023 genuine next-target positions) for ordered / paragraph reverse / sentence reverse / block32 reverse / complete token shuffle:

* Gutenberg 11: 39 / 38 / 36 / 40 / 17.
* Gutenberg 98: 50 / 50 / 54 / 55 / 27.
* Gutenberg 345: 54 / 53 / 49 / 49 / 21.

Sampled next-BPE losses in transformed streams predict different actual next targets and therefore cannot be interpreted as a matched task improvement. Sentence and paragraph reversal has inconsistent effects on generated-token prediction; token shuffling harms it in all three. No learned paragraph-scale semantics established.

Exploratory 1024-sample TwoNN reader Q64 and writer K64 estimates for original then complete token shuffle: Gutenberg 11, 8.03/8.22 then 14.23/14.69; Gutenberg 98, 8.87/8.93 then 15.00/13.97; Gutenberg 345, 8.69/8.58 then 14.08/14.79. Paragraph reversal is much closer to the ordered values, without stable semantic advantage. Offline f64 MST sensitivity in metrology.json. Finite, temporally dependent state samples are not an intrinsic fractal dimension or discourse-understanding result.

Limitations: no matched fixed-target intervention across reordered contexts, no random-weight 1024-step control, heuristic sentence boundaries, no independent separately implemented native model engine, no heldout generated discourse or reciprocal semantics evaluation. These remain prerequisites for AR-020 recursive observer promotion.
