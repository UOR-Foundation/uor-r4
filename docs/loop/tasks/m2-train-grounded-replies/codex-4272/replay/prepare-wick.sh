#!/usr/bin/env bash
# Run on Wick once all ordinary captures have completed.
set -euo pipefail
root=${1:?Wick research root}
previous=${2:?predecessor research root}
bundle=${3:?new replay bundle under research root}
recipe=${4:?replay driver}
[[ $(hostname -s) == wick && $(findmnt -no FSTYPE --target "$root") == zfs ]]
[[ $bundle == "$root"/replay-* && $(realpath -m "$bundle") == "$bundle" ]]
[[ -f $root/eval/joint-dev-v1/lane.sha256 && -f $root/eval/independent-dev-v1/lane.sha256 ]]
bridge=6519d79ae08f6dab785990f9a1a69b67958dc20968096fd77ed06f8253072b46
device=ebfcc40ff6b1bc3d50538853e7ebde2024b3c33c7358c0915b933c95ce286c62
client=a2ee99a856e727b606e34ac8effa7123668653a4e7c14a454a9ac8fcbc15ea75
signed_parent=2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
codec=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
printf '%s  %s\n' "$bridge" "$root/input/window-bridge" \
    "$device" "$previous/bridge-replay-v1/window-device-int" \
    "$client" "$previous/build/target/release/uor-chat" "$signed_parent" "$root/input/parent.d11" \
    "$codec" "$root/input/tokenizer.json" | sha256sum --strict -c -
(cd "$previous/bridge-replay-v1"; sha256sum --strict -c CUDA-INT-SOURCES.sha256)
(cd "$root/models-v1"; sha256sum --strict -c models.sha256)
mkdir -m 700 "$bundle"
cd "$bundle"
for name in parent.d11 tokenizer.json window-bridge; do ln "$(realpath "$root/input/$name")" "$name"; done
ln "$previous/bridge-replay-v1/window-device-int" .
cp "$recipe" run.sh
parent_bytes=$(stat -c %s parent.d11)
for arm in independent joint; do
    (cd "$root/eval/$arm-dev-v1"; sha256sum --strict --quiet -c lane.sha256)
    for fold in {0..8}; do
        cohort=$arm-fold-$fold
        treatment="$root/models-v1/$arm/fold-$fold"
        capture="$root/eval/$arm-dev-v1/fold-$fold"
        expected=64
        if [[ $fold == 8 ]]; then
            capture="$root/eval/$arm-regress-v1"
            expected=16
        fi
        test -s "$capture/complete.utc"
        (cd "$treatment"; sha256sum --strict --quiet -c models.sha256)
        (cd "$capture"; sha256sum --strict --quiet -c readback.sha256)
        (cd "$capture/raw"; sha256sum --strict --quiet -c dispatch.sha256 raw.sha256)
        model="$treatment/ordered-all.d11"
        capture_rows="$capture/raw/rows.jsonl"
        model_sha=$(awk '$2=="ordered-all.d11"{print $1}' "$treatment/models.sha256")
        capture_sha=$(awk '$2=="./rows.jsonl" || $2=="rows.jsonl"{print $1}' "$capture/raw/raw.sha256")
        grep -Fqx "$model_sha  $model" "$capture/raw/dispatch.sha256"
        grep -Fqx "$client  $previous/build/target/release/uor-chat" "$capture/raw/dispatch.sha256"
        grep -q "^$codec  " "$capture/raw/dispatch.sha256"
        jq -s -e --arg model "$model_sha" --arg codec "$codec" --argjson n "$expected" '
            length==$n and (map(.id)|unique|length)==$n and
            all(.[]; .exit==0 and .record.artifact_sha256==$model and .record.tokenizer_sha256==$codec
                 and .record.completed_turns<=(.record.turns|length) and (.record.turns|length)<=.record.requested_turns)' "$capture_rows" >/dev/null
        model_bytes=$(stat -c %s "$model")
        prefix_bytes=$(( model_bytes - parent_bytes ))
        (( prefix_bytes > 16 && prefix_bytes < 1048576 ))
        cmp --ignore-initial="0:$prefix_bytes" parent.d11 "$model"
        head -c "$prefix_bytes" "$model" > "$cohort.prefix"
        ln "$capture_rows" "$cohort.jsonl"
        printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$cohort" "$model_sha" "$capture_sha" "$expected" "$prefix_bytes" "$model_bytes" >> cohorts.tsv
    done
done
test "$(wc -l <cohorts.tsv)" -eq 18
sha256sum parent.d11 tokenizer.json window-bridge window-device-int run.sh cohorts.tsv ./*.prefix ./*.jsonl > input.sha256
sha256sum --strict --quiet -c input.sha256
date -u +%FT%TZ > prepared.utc
