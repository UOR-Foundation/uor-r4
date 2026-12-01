# Fixed-question state readback

This exploratory readback consumes the sealed 4407 feature and ordinary captures. It uses each fixed-question original/swapped fact pair at the first differing target ID, with byte-identical original answer IDs before that offset. It verifies that the two conditional requests contain their own ordinary prompt and exactly those common preceding answer IDs. EOS cannot be the first discriminating ID in this panel.

```text
readback.sh SEALED_RUN SEALED_EVAL_PANEL NEW_REPORT
```

For each of the 12 pairs, the report compares exact signed i32 Q15 coarse and fine feature words. Counts distinguish opposite nonzero signs, transitions to or from zero, and changes that preserve the nonzero sign. L1, the maximum coordinate difference, and the signed sum use unscaled Q15 words. Carry and shift-history comparisons use the full recorded SHA-256 fingerprints. The report verifies feature-word and state-hash equality across all three checkpoint arms on the same 144 conditional requests before using their common state for the pairwise comparisons.

Conditional elections are recorded per arm with the rank and margin. Free generation records whether it reached the common answer prefix and whether it emitted the correct distinguishing ID and complete answer. A free trajectory that reaches the conditional boundary must agree on its exact winner and state hashes. Outputs at the matching numeric offset after an earlier free error remain ordinary observations under a different history.

The report contains token, request, and row IDs, plus aggregate feature differences and fingerprints. It runs no model and does no tuning. Its results describe this opened panel under the registered checkpoints.
