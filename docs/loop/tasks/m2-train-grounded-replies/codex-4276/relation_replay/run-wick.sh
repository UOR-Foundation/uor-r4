#!/usr/bin/env bash
# Run through the established Wick GPU lease after relation readback is authorized.
set -euo pipefail
build=$(realpath "${1:?audited replay build directory}")
models=$(realpath "${2:?sealed relation models directory}")
ordinary=$(realpath "${3:?sealed genuine ordinary captures}")
codec=$(realpath "${4:?bound tokenizer}")
out=$(realpath -m "${5:?unused replay output}")
test "$(hostname -s)" = wick
test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
mkdir "$out"
export CUDA_DISABLE_PTX_JIT=1

device="$build/relation-replay-device"
bridge="$build/target/release/clause-replay"
cuda=/usr/local/cuda/bin
"$cuda/cuobjdump" --list-elf "$device" > "$out/elf.txt"
grep -q '^ELF file .*sm_89.cubin$' "$out/elf.txt"
test "$(grep -c '^ELF file .*sm_89.cubin$' "$out/elf.txt")" -eq "$(wc -l < "$out/elf.txt")"
"$cuda/cuobjdump" --list-ptx "$device" > "$out/ptx.txt" 2> "$out/ptx-diagnostic.txt" || :
test ! -s "$out/ptx.txt"
grep -Fq 'No PTX file found' "$out/ptx-diagnostic.txt"
"$cuda/cuobjdump" --dump-sass "$device" > "$out/device.sass"
awk '$1 ~ /^\/\*[[:xdigit:]]+\*\/$/ { op = $2 ~ /^@/ ? $3 : $2; sub(/[.;].*$/, "", op); print op }' \
    "$out/device.sass" | sort -u > "$out/opcodes.txt"
grep -q '^EXIT$' "$out/opcodes.txt"
allowed='BAR|BRA|BREAK|BRX|BSSY|BSYNC|CALL|CS2R|EXIT|IABS|IADD3|IMAD|IMNMX|ISETP|LDC|LDG|LDL|LDS|LEA|LOP3|MOV|NOP|PLOP3|PRMT|R2UR|S2R|SEL|SHF|STG|STL|STS|UIADD3|UIMAD|UISETP|ULDC|ULEA|UMOV|UPRMT|USEL|USHF|WARPSYNC'
if grep -vEx "$allowed" "$out/opcodes.txt" > "$out/opcodes-unreviewed.txt"; then
    cat "$out/opcodes-unreviewed.txt" >&2
    exit 1
fi
nvidia-smi -i 0 --query-gpu=name,compute_cap,uuid,driver_version --format=csv,noheader > "$out/device.csv"
grep -q '^NVIDIA GeForce RTX 4090, 8\.9, GPU-' "$out/device.csv"
date -u +%FT%T.%NZ > "$out/start.utc"
"$device" finite | tee "$out/finite.log"
(cd "$models" && sha256sum --strict --quiet -c models.sha256)
sha256sum "$device" "$bridge" "$codec" "$models/models.sha256" "$0" > "$out/input.sha256"
for arm in matched displaced; do
    for cohort in dev regress; do
        lane="$ordinary/$arm/$cohort"
        test -s "$lane/complete.utc"
        (cd "$lane" && sha256sum --strict --quiet -c lane.sha256)
        sha256sum --strict --quiet -c "$lane/inputs.sha256"
        sha256sum "$lane/lane.sha256" "$lane/inputs.sha256" >> "$out/input.sha256"
    done
    for fold in {0..8}; do
        cohort=dev
        count=64
        if [[ $fold == 8 ]]; then cohort=regress; count=16; fi
        model="$models/$arm/fold-$fold/ordered-all.d11"
        input="$ordinary/$arm/$cohort/fold-$fold"
        capture="$input/raw/rows.jsonl"
        leg="$out/$arm-fold-$fold"
        test -s "$input/complete.utc"
        sha256sum --strict --quiet -c "$input/readback.sha256"
        (cd "$input/raw" && sha256sum --strict --quiet -c dispatch.sha256 raw.sha256)
        test "$(wc -l < "$capture")" -eq "$count"
        sha256sum "$model" "$capture" >> "$out/input.sha256"
        /usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$leg.time" \
            "$bridge" "$model" "$codec" "$capture" "$device" "$leg" > "$leg.log"
        jq -e --arg arm "$arm" --argjson expected "$count" --slurpfile writer "$leg/writer/verify.json" '
          .attachment==$arm and .integer_distance_and_slot_match and .turns==$writer[0].reached_turns and
          (.no_binding + .supported_tie + .explicit_defer + .admit)==.turns and $writer[0].captured==$expected
        ' "$leg/clause-parity.json" >/dev/null
        printf '%s fold %s bit-identical\n' "$arm" "$fold"
    done
done
jq -se 'select(length==18 and all(.[];.integer_distance_and_slot_match)) | group_by(.attachment) | map({
  attachment:.[0].attachment,cohorts:length,turns:(map(.turns)|add),no_binding:(map(.no_binding)|add),
  supported_tie:(map(.supported_tie)|add),explicit_defer:(map(.explicit_defer)|add),
  admit:(map(.admit)|add),ordinary_parent_reply_tokens:(map(.ordinary_parent_reply_tokens)|add)
})' "$out"/*-fold-*/clause-parity.json > "$out/clause-summary.json"
jq -se 'select(length==18) | {
  cohorts:length,captured:(map(.captured)|add),reached_turns:(map(.reached_turns)|add),
  unreached_turns:(map(.unreached_turns)|add),learned_steps:(map(.learned_steps)|add),
  fallback_turns:(map(.fallback_turns)|add),release_reached:(map(.release_reached)|add)
}' "$out"/*-fold-*/writer/verify.json > "$out/writer-summary.json"
sha256sum --strict --quiet -c "$out/input.sha256"
date -u +%FT%T.%NZ > "$out/complete.utc"
(cd "$out" && find . -type f ! -name receipt.sha256 -print0 | sort -z | xargs -0 sha256sum) > "$out/receipt.sha256"
(cd "$out" && sha256sum --strict --quiet -c receipt.sha256)
