# [codex] 4400 original-occurrence intake

The intake projects the sealed 64-row 4398 panel without executing a model. It verifies the tokenizer, 4398 projection and truth digests, each role payload digest, the pinned 4383 source grades and the published SQuAD TRAIN file. It opens only selected SQuAD annotations, verifies each published character offset against the original paragraph and 4383 grade, and verifies its original question and paragraph against the supplied user content. Synthetic addresses come from the requested fact in the original record. Each partner address is located on the current row's identical passage.

`blind.jsonl` provides the original prefix IDs, role payload identity, passage tokens, candidate sites, and the actual question tokens. Passage and question segmentation use punctuation and the fixed boundary in the original message. Candidate sites are original passage tokens with non-whitespace bytes, excluding tokens that overlap question bytes. The projection has no answers, labels, pair IDs, or split fields. Pass the blind projection to the reader and use the original 4398 panel's `client/` directory to load the named role payloads. The exact fit subset of 32 rows is in `blind-train.jsonl`.

Grader-only `grade.jsonl` records gold and partner half-open byte and token ranges. Byte offsets are relative to the raw final user message and omit the protocol's injected space. Token indices are absolute in the original prefix. `token_start` is the token overlapping the first answer byte. The token can start before the answer's byte address. The verified extra bytes are whitespace on 61 rows, and the final token ends at the exact span end on all 64. Row 23 has two trailing question spaces removed by V2, which do not affect any retained address. The first body token may include the injected protocol space. No gold or partner starts there. The exact fit subset is in `grade-train.jsonl`.

All 64 original answer addresses are candidate-eligible. There are 61 full lexical-start copies and zero first-token-only copies. In rows 6, 10, and 47 the canonical response starts with a standalone ASCII-space ID. The actual answer starts with a different ID, so those rows retain their lexical address and report `copyability: none` for that start. Their separate `protocol_copy_tokens` range preserves and verifies the older 4383 copy interval including the space. The shared top-level `expected` tape includes EOS. The `gold.expected` and `partner.expected` arrays contain content IDs only.

## Wick restore

The retained inputs and intake are under `/mnt/plexpool/uor-r4-corpus/runs` on Wick. The intake build uses the tokenizer source retained with 4398, inside the 4400 source tree. The receipt records input and output digests. All five generated data and receipt files matched byte-for-byte across two runs, and the frozen checksum manifest passes.

```sh
set -eu
umask 077
runs=/mnt/plexpool/uor-r4-corpus/runs
root="$runs/codex-4400-occurrence.qyosoyrs"
(cd "$root/panel-source" && sha256sum -c "$root/panel-source.sha256")
manifest="$root/panel-source/docs/loop/tasks/end-to-end-integration/codex-4400/panel/Cargo.toml"
replay=$(mktemp -d "$root/panel-replay.XXXXXXXX")
export CARGO_TARGET_DIR="$replay/target"
cargo build --release --offline --locked --manifest-path "$manifest"
"$CARGO_TARGET_DIR/release/v4-original-occurrence-panel" "$runs" "$replay/panel"
(cd "$replay/panel" && sha256sum -c "$root/panel/members.sha256")
```
