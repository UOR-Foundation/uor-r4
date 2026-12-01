# Held wording at the first unassisted error

This post-fit exploratory diagnostic keeps the four reviewed paraphrases in the immutable 4406 evaluation and their two complete answer assignments. Each join compares the same source question, assignment, target ID, and answer offset including EOS. The training prefix tape is re-derived and compared to the sealed original before any held outputs are written. An exact collision between held and training prefixes aborts preparation.

```text
prepare.sh EVAL_V2 PANEL_V1 NEW_TRANSFER_PANEL
compare.sh SEALED_PRIMARY_RUN SEALED_HELD_RUN SEALED_TRANSFER_PANEL PINNED_4404_OBSERVATION NEW_REPORT
```

The panel's `blind.jsonl` is the sole capture request. Reserve `aligned.jsonl` and `swapped.jsonl` for the existing election audit, and `joins.json` for post-capture comparison. Each held run arm, `frozen`, `aligned`, and `swapped`, supplies `features.jsonl` and `teacher.json` under its own directory. Use the existing feature driver and election audit with the 4406 fit checkpoints. The new capture requires its own preregistration and FIT. The existing primary run supplies ordinary emissions for both wordings.

The report verifies the exact original ID and raw recurrent state fingerprints against ordinary generation at every boundary through the first difference, while preceding emissions still match the supplied answer. Any later teacher boundary is a counterfactual continuation. A difference between winner and target cells takes precedence over a fine-head difference. Equal score gaps are classified using the actual elected ID and the pinned 4404 original-ID permutation.

The signed Q15 gaps compare the target with its strongest rival at the coarse head and with its strongest admissible in-cell rival at the fine head. Rank is the original-ID rank from the complete hierarchical field. Each field includes held-minus-fit change and the corresponding improvement over the frozen parent. Feature displacement gives exact L1 distance, maximum coordinate distance, and equal coordinate counts for the signed native coarse and fine words. Distances are expressed in raw Q15 words.

The output uses source IDs and token IDs. It omits private passage and question text.
