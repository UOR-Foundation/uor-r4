#!/usr/bin/env bash
# Source preparation and finite comparisons only. The physical score has its own entry point.
set -euo pipefail
test "$(hostname -s)" = wick
r=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-governing-source-pairs
b="$r/context-v2"
p=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
m=docs/loop/tasks/m2-train-grounded-replies/codex-4283
legacy="$r/train-v1"
alternate="$b/train"
reserve="$r/reserve/panel-v1"
reserve_manifest=46ebb9f5591ce9e5658846d8c3bd63af2528a8d5ff1959d1b9b5c705042f1f35
test "$(sha256sum "$reserve/SHA256SUMS" | cut -d' ' -f1)" = "$reserve_manifest"
(cd "$reserve" && sha256sum --strict --quiet -c SHA256SUMS)
for arm in "$legacy" "$alternate"; do
    (cd "$arm" && sha256sum --strict --quiet -c SHA256SUMS)
done
cmp "$legacy/teacher.jsonl" "$alternate/teacher.jsonl"
cmp "$legacy/baseline.words" "$alternate/baseline.words"
for run in "$b/source" "$b/source-legacy"; do
    arm=alternate
    if [[ "$run" == "$b/source-legacy" ]]; then arm=legacy; fi
    cd "$run"
    export CARGO_TARGET_DIR="$b/target-$arm"
    "$HOME/.cargo/bin/cargo" build --locked --offline --release --manifest-path "$m/context/Cargo.toml" \
        > "$b/reserve-build-$arm.log" 2>&1
    bin="$CARGO_TARGET_DIR/release/governing-source-context"
    "$bin" stage "$p/fit-physical-v1/models/fold-8/ordered-all.d11" "$p/custody-v1/signed/tokenizer.json" \
        "$reserve/fresh/reference.json" "$b/reserve-$arm"
    (cd "$b/reserve-$arm" && sha256sum --strict --quiet -c SHA256SUMS)
done
"$bin" compare-packets "$legacy/scope-pairs.bin" "$alternate/scope-pairs.bin" > "$b/train-address-identity.json"
"$bin" compare-packets "$b/reserve-legacy/reserve-v2.bin" "$b/reserve-alternate/reserve-v2.bin" \
    > "$b/reserve-address-identity.json"
without_train_geometry='del(.equal_point_rivals, .gold_row_geometry_sha256, .pair_geometry_sha256, .gold_pair_geometry_sha256)'
without_reserve_geometry='del(.gold_point_aliases, .exchange_alias)'
compare_non_geometry() {
    cmp <(jq -cS "$1" "$2") <(jq -cS "$1" "$3")
}
compare_non_geometry "$without_train_geometry" "$legacy/annotations.jsonl" "$alternate/annotations.jsonl"
compare_non_geometry "$without_reserve_geometry" "$b/reserve-legacy/addresses.jsonl" "$b/reserve-alternate/addresses.jsonl"
for identity in "$b/"{train,reserve}-address-identity.json; do
    jq -c '. + {all_recorded_token_addresses_equal:true}' "$identity" > "$identity.tokens"
done
