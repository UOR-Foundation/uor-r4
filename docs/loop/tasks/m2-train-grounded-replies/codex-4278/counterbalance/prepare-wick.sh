#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
study=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$study/panel-input/predecessor-paths.sh"
on_wick
original=$(realpath "${1:?sealed original natural panel}")
out=$(realpath -m "${2:?new complementary design directory}")
[[ $original == "$study"/panel-v* && $out == "$study"/panel-v*-complement-design && ! -e $out ]]
client="$study/build/uor-chat-v4"
fitted="$study/fit-physical-v1/models"
learned="$fitted/fold-8/ordered-all.d11"
native="$root/relation-models-v1/matched/fold-8/ordered-all.d11"
check_hash a4f89685e5bb252dba8892a1649c679c8b9d0c05898ea4d29b495cc546be81bc "$client"
check_hash 1f9d778417c6cd3b6b0936fbc860b498d68450533bbbc5ff9d6de389b7aeb7fe "$fitted/models.sha256"
check_hash 06a7d1f197870a193699b75dd58ce6269455da3047da87f032de1d45600ccfa2 "$learned"
check_hash "$codec_sha" "$codec"
check_hash "$parent_sha" "$stock_model"
(cd "$original" && sha256sum --strict --quiet -c SHA256SUMS)

export CARGO_TARGET_DIR="$study/build/counterbalance-target"
cargo build --release --locked --offline --manifest-path "$here/../panel/Cargo.toml"
tool="$CARGO_TARGET_DIR/release/bound-instruction-panel"
"$tool" prepare-complement "$codec" "$original" "$out"
jq -e '.exact_scope_sentence_swaps==128 and .unique_combined_scripts==256 and (.match|length)==128' "$out/census.json" >/dev/null
[[ $(comm -12 <(sort "$original/natural/ids.txt") <(sort "$out/natural/ids.txt") | wc -l) == 0 ]]
date -u +%FT%T.%NZ > "$out/design-sealed.utc"
authority=("$0" "$tool" "$here/"{PRE.md,design.rs} "$here/../panel/"{Cargo.lock,Cargo.toml,src/main.rs,src/natural.rs}
    "$original/SHA256SUMS" "$client" "$codec" "$stock_model" "$native" "$learned" "$fitted/models.sha256")
sha256sum "${authority[@]}" > "$out/authority.sha256"
(
    cd "$out"
    find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS
)
