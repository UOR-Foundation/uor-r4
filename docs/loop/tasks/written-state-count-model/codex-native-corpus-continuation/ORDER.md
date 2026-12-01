# [codex] Continue training the saved discrete trunk on a new corpus

Lab: codex. Item: [written-state-count-model](../../../../roadmap/items/written-state-count-model.md), #174, supporting #73.

## Cancel probe

Confirm the pinned parent is a standalone native checkpoint, the codebook and
transport are already jointly updated by the existing block trainer, and the
training device admits the snapshot through its existing provenance contract.
No reader attachment or relaxed device provenance.

## Scope and done when

Add a pinned parent option to the corpus driver. A continuation preserves all
integer model words and starts a new corpus and optimizer cursor. Verify that
new lineage binds the parent and destination corpus, the batch-zero ordinary
artifact matches the parent in all execution fields, and resume refuses a
different parent or tokenizer.

The native state is the 16-root coordinate table, integer route indices and
gate trits, optional position ordinals, and the logged cursor/epoch. Derived
carry and read selections come from the same declared D11 discrete transition
as the CUDA driver in `discrete.cu`. Identity and original token IDs retain
their separate integer domains. This unit adds no forward, gradient or optimizer
operator. The existing block scorer and commit keep their native integer
representation. Serialization remains a D11 snapshot and a pinned driver
checkpoint. For host replay, compare model words and ordinary IDs on real
histories at the parent and batch-zero export. Device raw-word replay remains
required before any new fit. No GPU training or new panel release in this unit.
