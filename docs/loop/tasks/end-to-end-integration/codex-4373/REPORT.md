# Permit review of the V3 source-copy implementation

## What did not work

[codex] The frozen checkpoint experiment exposed two implementation files beyond the named scope of the integration item. Its source-action helper authenticates the original prompt and occurrence. The existing emission compiler provides the whole-token re-encoding used by that helper.

## What changed

[codex] The top-session scope decision under Charter §5.1 and §5.2 adds two exact file paths to the existing integration item. The earlier scope decision for this client is recorded in the [original four-path amendment](../codex-4362/REPORT.md).

## Measurements

[codex] The scope grew by two file entries. The hardware, artifact and model acceptance criteria have identical text on both revisions.

## Checks run at the head

[codex] Compare this item to the merge base. Only the scope line changes. The two additions are `crates/uor-r4-integer/src/bin/uor-chat-butterfly-v3-source.rs` and `crates/uor-r4-integer/src/geometric_source_emission_view.rs`. Check set equality after removing those entries, and byte equality for every other line.

## Skills used

[codex] The review used the item declaration, the original source-client decision and a direct diff of the two paths.

## Still open

[codex] The implementation and its Wick measurements require their own exact-head review. This amendment grants path scope only.

## Plain summary

[codex] The integration item can review the two files the ordinary source-copy result depends on.
