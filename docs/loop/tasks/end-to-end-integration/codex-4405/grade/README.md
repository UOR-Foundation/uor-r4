# Cold state-splice grader

Run with the extracted, verified 4404 custody archive as the first argument. The grader reads sealed historical observations and ordinary response captures for both checkpoints. It consumes the new requests, grader-only labels and new physical capture JSONs. No model code is linked.

```sh
carry-state-grade 4404_ROOT REQUEST.jsonl TRUTH.jsonl TRUTH_SHA256 BAND0.json BAND1.json
```

The grader refuses duplicate, omitted and out-of-roster arms. It checks the new requests and answers against the sealed 4404 panel, requires the new capture to bind those exact request bytes, and independently reconstructs the full-vocabulary ranking in every row. Intact identities must reproduce both the conditional divergent boundary and the ordinary self-fed IDs and pre-emission state fingerprints. Full transplant must reproduce the opposite intact boundary and self-fed trace through the same suffix. Sham must reproduce the same-side intact boundary and rollout. A failed control exits with an error and produces no grade.

Each checkpoint has eight pairs and 16 directional rows per arm. `own` means the destination's original label. `partner` means the source state's original label. The margin is the signed own-minus-partner Q15 score difference at the level that decides their order: fine within a cell, coarse across cells. A source-directed move lowers that difference relative to the destination's identity. Crossing the zero boundary requires the identity margin to be nonnegative and the treated margin strictly negative. A tie earns no strict preference. The strongest third is the highest-ranked eligible original ID after excluding the two labels. Full-vocabulary wins use the physical elected ID and exact EOS completion uses ordinary self-fed output from the prompt boundary. A supplied shared answer prefix is used only for the separate divergent-boundary observation. Scores and exact completions are reported independently.

Numeric margin rows follow pair order, with recipient direction before donor direction. Output omits token IDs, prompt text and raw state. The eight pairs come from previously opened fixed-question edited-year examples, and the checkpoints are two conditions of a single pilot seed. These measurements characterize that panel and artifact pair.

First-wrong histograms use zero-based output offsets and count the first missing position when the emitted reply ends before an otherwise matching target. The destination and source histograms are separate for each direction. Pair transitions use the destination's intact identity as the baseline, counting the gain, loss, retention or absence of a both-side outcome. This distinguishes a lower own-minus-partner margin from a changed physical winner and from recovery of the opposite answer through EOS.
