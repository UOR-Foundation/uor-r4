#!/usr/bin/env bash
# Shared paths and bindings for the Wick experiment recipes.
# shellcheck disable=SC2034
runs=/mnt/plexpool/uor-r4-corpus/runs
root="$runs/20261125-codex-admission-quartets"
joint="$runs/20261125-codex-joint-paired-margins"
previous="$runs/20261125-codex-window-pair-ending"
signed="$runs/20261125-codex-instruction-admission-phase-archive/payload"
frozen="$previous/panel/frozen-v2"
panel="$joint/panel/dev-v1"
recipe="$frozen/recipe"
codec="$signed/signed/tokenizer.json"
client="$previous/build/target/release/uor-chat"
prior_models="$joint/models-v1/joint"
projection="$joint/physical-wick-v1/matched/pair.bin"
stock_model="$signed/signed/parent.d11"
signed_model="$signed/fit/legacy-admit.d11"
client_sha=a2ee99a856e727b606e34ac8effa7123668653a4e7c14a454a9ac8fcbc15ea75
parent_sha=2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
codec_sha=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
signed_sha=b3c1f532feb39f7eacd6dd34c970ec81a4d5cc86be39e92b30dc6608a42f753b

on_wick() {
    test "$(hostname -s)" = wick && test "$(findmnt -no FSTYPE --target "$runs")" = zfs
}

check_hash() {
    printf '%s  %s\n' "$1" "$2" | sha256sum --strict --quiet -c -
}

digest() {
    sha256sum "$1" | cut -d ' ' -f 1
}

verify_chain() {
    check_hash "$client_sha" "$client"
    check_hash "$parent_sha" "$stock_model"
    check_hash "$codec_sha" "$codec"
    check_hash "$signed_sha" "$signed_model"
    check_hash f28a9ec80d02de23358407b777226420cd5900a38ed081dc773bacd6cac5124b "$joint/models-v1/models.sha256"
    check_hash 717fda12c5df401b84b9bd0d10465d202810aa1ff4d0b5019e55864fd26e31dd "$projection"
    check_hash ec7c050348f3703959ed40d6c04d52a694d1f041b24fd7efec92b7ba2d73cd03 "$panel/SHA256SUMS"
    check_hash 80a49dfcd022f539fa969cdb43ceb2459373b72db6a52242f022cae69809e1ca "$panel/TRAIN-RECEIPT.sha256"
    check_hash 05fab32b8cbab3c11f8d0ca873754df5421217e08acad3a225ec26ba140cc290 "$frozen/freeze.sha256"
    (cd "$panel" && sha256sum --strict --quiet -c SHA256SUMS TRAIN-RECEIPT.sha256)
    (cd "$frozen" && sha256sum --strict --quiet -c freeze.sha256)
    (cd "$joint/models-v1" && sha256sum --strict --quiet -c models.sha256)
}

verify_capture() {
    local capture=$1 model=$2 dir=$3 expected=$4
    test -s "$capture/complete.utc" || test -s "$capture/byte-identical.complete.utc"
    if [[ -s "$capture/readback.sha256" ]]; then
        (cd "$capture" && sha256sum --strict --quiet -c readback.sha256)
    fi
    (cd "$capture/raw" && sha256sum --strict --quiet -c dispatch.sha256 raw.sha256)
    (cd "$capture/grade" && sha256sum --strict --quiet -c grade.sha256 references.sha256)
    test ! -s "$capture/raw/failure-ids.txt"
    grep -Fqx "$client_sha  $client" "$capture/raw/dispatch.sha256"
    grep -Fqx "$codec_sha  $codec" "$capture/raw/dispatch.sha256"
    local model_sha
    model_sha=$(digest "$model")
    grep -Fqx "$model_sha  $model" "$capture/raw/dispatch.sha256"
    grep -Fqx "$(digest "$dir/runtime-ids.txt")  $dir/runtime-ids.txt" "$capture/raw/dispatch.sha256"
    grep -Fqx "$(digest "$recipe/capture-wick.sh")  $recipe/capture-wick.sh" "$capture/raw/dispatch.sha256"
    cmp -s "$dir/runtime-ids.txt" <(jq -r .id "$capture/raw/rows.jsonl")
    jq -es --argjson n "$expected" --arg artifact "$model_sha" --arg codec "$codec_sha" '
        length==$n and (map(.id)|unique|length)==$n and all(.[]; .exit==0 and
        .record.artifact_sha256==$artifact and .record.tokenizer_sha256==$codec and
        .record.requested_turns==2 and .record.completed_turns<=(.record.turns|length) and
        (.record.turns|length)<=.record.requested_turns)' "$capture/raw/rows.jsonl" >/dev/null
}
