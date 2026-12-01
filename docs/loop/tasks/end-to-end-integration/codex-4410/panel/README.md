# Recurrent fact credit TRAIN panel

The panel reuses both 4407 TRAIN passages and their three established question pairs. It authenticates the original editorial input, the 4096-ID tokenizer, and the 4408 TRAIN blind and join tapes. The ordinary literal-roles v2 encoder reproduces all 12 original openings and their 54 teacher-forced prefix/target events through EOS.

Each question runs on the original passage, the passage with only fact A changed, and the passage with only fact B changed. The replacements are distinct from the other slot's value. All 24 edit-to-original comparisons preserve both facts' original-token index sets and their distances to the supervised boundary. An edit to the requested slot changes the target and preserves the rival. An edit to the other slot changes the rival and preserves the target. Across both slots, 12 comparisons hold the target and source positions fixed while editing only the other fact.

| Stream | Rows | Coverage |
|---|---:|---|
| `train-probes.jsonl` | 36 | Two passages, three wording families, three fact conditions, both requested slots |
| `fixed-target-probes.jsonl` | 12 | Canonical wording only, common original-A target and original-B rival across all three conditions and both questions |

Each row identifies its passage/wording pair, condition, and requested slot. `input_ids` is the ordinary original-ID opening with the common answer prefix appended. `loss_index` is its zero-based final index and predicts the next token, `target_id`. The rank boundary is immediately after the assistant marker. The year boundary includes three common answer IDs. `rival_id` is the other fact's first differing answer ID in the true-target stream. Both IDs are held constant in the fixed-target diagnostic. This makes its supervision deliberately counterfactual where original-A does not answer the current question. The diagnostic uses exactly the same input and loss coordinates as its corresponding true-target probe. Changing the canonical question shifts the boundary by six IDs for rank and one ID for date.

The source annotation includes every original user-content token that covers a byte of the fact. The builder walks the ordinary token byte pieces, proves they reproduce the serialized user body exactly, and checks that a fact index covers only the named value and any fused leading space. The 36 private annotation rows retain the ranges, ordinary opening, full ordinary answer document through EOS, natural response mask, single-target mask, and same-slot counterfactual ID. The builder checks that both source spans carry zero in both masks. Device streams contain original token IDs and index metadata.

```text
v4-fact-credit-panel TOKENIZER 4407_TRAIN 4408_TRAIN_DIR NEW_PANEL

cd NEW_PANEL
sha256sum --strict -c SEALED
sha256sum --strict -c members.sha256
jq -n -e --slurpfile train train-probes.jsonl \
  --slurpfile fixed fixed-target-probes.jsonl \
  --slurpfile annotations annotations.jsonl -f /path/to/panel/verify.jq
```

The independent JSON verifier checks projections, masks, loss indices, label changes, original-to-edited token differences, and the fixed-label controls. Its negative controls insert a source index into the single-target mask and separately assign the rival to the target on an edit that should leave the target intact. Both mutations are rejected. The private packet was sealed on Wick as `panel-v1` under `codex-4410-fact-credit.ywYEEPvn`. The builder runs no model.
