# [codex] 4401 paired finality panel

Each split crosses two source relation phrasings, two instruction families, two requested people, two fact orders and two color assignments. Each of the 32 cells has a short and long request, for 64 histories per split. Both requests keep the two facts, requested person, raw source coordinates, source token prefix, and first answer ID identical. The short answer emits the opening color ID then EOS. The long answer emits that color ID, the descriptor as written in the record, then EOS. The descriptor belongs to the requested person across the independent color swaps. Both colors precede both descriptors equally often in each split.

The source and instruction templates and personal names are disjoint across fit and development. Both splits use the same two descriptor alternatives, with the descriptor assignments in opposite person slots, and the same fixed preliminary role exchange. A short request yields a longer encoded prompt in 16 of 32 pairs per split. Deterministic, split-specific SHA-256 permutations assign opaque case and pair IDs. The per-case role arrays contain only the three role messages. They serve as the ordinary-client input. The blind JSONL adds opaque identifiers for joining and exposes no answer, finality label, or source annotation.

The grader-only truth JSONL binds the role payloads by case ID and records the full canonical answer IDs through EOS, mode, factorial coordinates, and the opening occurrence. All offsets are zero based and ranges are half open. `source_message` is the original user message index. `source_byte_start..source_byte_end` covers the opening token's raw bytes including its leading space in that message. `opening_byte_start..opening_byte_end` covers just the color's spelling. `source_token_start..source_token_end` is the absolute opening-token range in the V2 assistant prefix. The builder validates the source bytes with the pinned tokenizer, checks that the original source begins with exactly the canonical opening and descriptor IDs, and uses the normal role encoder to verify the full answer segment and EOS. The fitting packet contains only fit rows, with ordered short and long targets.

## Replay on Wick

Two independently generated copies matched byte for byte. `members.sha256` covers all 134 data and receipt files. The earlier `panel` path is retained and contains the same fitting packet but its truth byte starts omit the raw token's leading space. Use `panel-v2` for source authentication.

```sh
set -eu
umask 077
runs=/mnt/plexpool/uor-r4-corpus/runs
root="$runs/codex-4401-finality.wEwkT8oD"
(cd "$root/panel-v2-source" && sha256sum -c "$root/panel-v2-source.sha256")
repo="$root/panel-v2-source"
manifest="$repo/docs/loop/tasks/end-to-end-integration/codex-4401/panel/Cargo.toml"
tokenizer="$runs/20261127-codex-visible-answer/panel/inputs/tokenizer.json"
replay=$(mktemp -d "$root/panel-v2-replay.XXXXXXXX")
export CARGO_TARGET_DIR="$replay/target"
cargo build --release --offline --locked --manifest-path "$manifest"
"$CARGO_TARGET_DIR/release/v4-finality-panel" "$tokenizer" "$replay/panel"
(cd "$replay/panel" && sha256sum -c "$root/panel-v2-members.sha256")
```
