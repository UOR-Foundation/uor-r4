#!/usr/bin/env bash
# Run under codex-4267/device-wick.sh after the unit's FIT and pre-run.
set -euo pipefail
device=$(realpath "${1:?audited SM89 executable}")
prior=$(realpath "${2:?predecessor physical Wick receipt}")
groups=$(realpath "${3:?audited four-prompt groups}")
out=$(realpath -m "${4:?new output directory}")
test "$(hostname -s)" = wick
test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
mkdir "$out"
mkdir "$out"/{capped,uncapped}

export CUDA_DISABLE_PTX_JIT=1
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
allowed='BAR|BRA|BSSY|BSYNC|CALL|CS2R|EXIT|IABS|IADD3|IMAD|IMNMX|ISETP|LDG|LDL|LDS|LEA|LOP3|MOV|NOP|PLOP3|PRMT|R2UR|S2R|SEL|SHF|STG|STL|STS|UIADD3|UIMAD|UISETP|ULDC|UMOV|USEL|USHF'
if grep -vEx "$allowed" "$out/opcodes.txt" > "$out/opcodes-unreviewed.txt"; then
    cat "$out/opcodes-unreviewed.txt" >&2
    exit 1
fi

matched="$prior/matched"
fit="$prior/fit"
sha256sum "$device" "$groups" "$matched"/{pair.bin,ending.bin,pairs.tsv,order.json,rows.tsv} \
    "$fit"/{objectives.tsv,candidate-pools.tsv} "$fit/joint"/{origins.tsv,scores.tsv,train-full-scores.tsv,*banks.json} \
    > "$out/input.sha256"
nvidia-smi -i 0 --query-gpu=name,compute_cap,uuid,driver_version --format=csv,noheader > "$out/device.csv"
grep -q '^NVIDIA GeForce RTX 4090, 8\.9, GPU-' "$out/device.csv"
date -u +%FT%T.%NZ > "$out/start.utc"
"$device" layout "$matched/pair.bin" "$matched/ending.bin" "$matched/pairs.tsv" "$groups" "$fit" > "$out/layout.tsv"
test "$(grep -c 'held relabel kept training inputs identical' "$out/layout.tsv")" -eq 8
/usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$out/search.time" \
    "$device" run "$matched/pair.bin" "$matched/ending.bin" "$matched/pairs.tsv" "$groups" "$fit" "$out" \
    | tee "$out/search.log"
for ranks in scores.tsv train-full-scores.tsv; do
    awk -F '\t' '$3 == 0' "$fit/joint/$ranks" | cmp "$out/prior-$ranks" -
done
for fold in 0 1 2 3 4 5 6 7 8; do
    prefix=
    if [[ $fold != 8 ]]; then prefix="fold-$fold-"; fi
    for arm in capped uncapped; do
        jq -cer '.admission.points | map({target, votes})' "$fit/joint/${prefix}banks.json" \
            | cmp - <(jq -cer '.points | map({target, votes})' "$out/$arm/${prefix}admission.json")
    done
done
printf '%s\n' 'Frozen admission ranks, distance/tie slots and both fitting arms’ target/vote fields matched.' \
    > "$out/predecessor-parity.txt"
sha256sum --strict --quiet -c "$out/input.sha256"
date -u +%FT%T.%NZ > "$out/complete.utc"
(cd "$out" && find . -type f ! -name receipt.sha256 -print0 | sort -z | xargs -0 sha256sum) > "$out/receipt.sha256"
(cd "$out" && sha256sum --strict --quiet -c receipt.sha256)
