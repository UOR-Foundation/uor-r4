# [codex] Open corpus checkpoints in the ordinary conversation client

Lab: codex. Item: [written-state-count-model](../../../../roadmap/items/written-state-count-model.md), #174.
Base: `998928ae972ed8d3dea499ec72975e9a8623a303`.

## Cancel probe

[codex] Stop if the checkpoint cannot supply the training tokenizer digest or
the ordinary client cannot use the existing bare D11 transition.

## Scope and done when

[codex] Carry the digest through export and admit protocol-2 message history on
bare D11. Keep scope to the native exporter, the ordinary CLI, and their boundary
checks. Done when a tokenizer-bound export round-trips the snapshot, the client
accepts history with the bound tokenizer, and the emitted IDs match the same
prompt encoded as raw IDs. No model fitting, reader work, or panel release.

[codex] Check text and raw-ID agreement through text EOS or the token cap.
Verify export evidence against the original checkpoint file digest.
