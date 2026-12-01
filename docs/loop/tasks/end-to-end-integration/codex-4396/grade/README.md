# [codex] Frozen fact grader

```text
v4-frozen-fact-grade ROSTER GO GO_SHA ORDINARY_ROOT PHYSICAL_ROOT OBSERVER_ROOT COUNT_RESULT NEW_OUT
```

The native roots each contain `<arm>/capture.json` for the frozen, true and exchanged checkpoints. Use the unified 4396 GO and its externally supplied SHA-256. The grader authenticates the roster, checks the per-arm release and binary identities, joins ordinary and canonical captures by row, and requires equality of every emitted token, stop, response byte and committed carry/shift boundary. It joins the observer to canonical replay at the opening winner and first boundary, checks all replay boundaries, and validates the coarse and relevant fine rankings under the model vocabulary permutation. It binds the count replay and retained-key certificates to the same GO. No model executes in the grader.

`summary.json` contains the overall, factor and stratum denominators. Per-arm JSON gives every row's first error offset and actual/expected original IDs, raw red/blue scores and rank/tie counts, every paired edge, and the crossed hidden comparisons. The strict current-fact gate requires both exact, distinct responses through natural EOS. Earlier-assistant and unrequested-fact changes use the same sign orientation, and their output changes measure sensitivity while truth stays fixed. For current-fact pairs, the earliest measured failure walks the final hidden change, increase of blue-minus-red margin, strict opposite endpoint preferences, both full-field openings, and exact responses through EOS. That sequence describes these measured boundaries, without inferring a hidden cause from score motion.

A later invalid BOS fails the exact response while preserving any valid opening. A first-proposal BOS enters the raw replay counts and precludes the arm's observer qualification. Competition ranks count strictly better scores, ordered ranks also apply the stock low-slot tie-break. The crossed hidden test compares L1 distances between oriented current-fact deltas on 16 unordered edge pairs.

Run the deterministic planted and corrupted-input checks with `cargo test --locked --manifest-path grade/Cargo.toml`.
