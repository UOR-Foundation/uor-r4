#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 1 ]] || { echo 'usage: build.sh NEW_DIRECTORY' >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd)
base=$(cd "$here/../.." && pwd)
out=$1
mkdir -m 700 "$out"
cd "$out"
pin() { printf '%s  %s\n' "$1" "$2" | sha256sum --strict --status -c -; }

original=$base/antigravity-5/butterfly-v3/src
legacy=$base/codex-4364/train
pin d703e9b224bdf005e447ca318a330eaccff299b768511a331593443fab69f939 "$original/butterfly_kernels_v3.cu"
pin 9822da970dc304fd0d13979667d515475a75b27e0e527fcbf845218500ac2ad2 "$original/cuda_backend.rs"
pin 1dbdd60223eda9a6d89637ae43b1821c992f40a1096a1c69ce9f27a7a457ee98 "$legacy/opening.patch"
pin dffcddd5c09a077d4e839f0053c8256fe35d07550430f8f83d991cc45e5217c9 "$legacy/opening_margin.cuh"
cp "$original"/{butterfly_kernels_v3.cu,cuda_backend.rs} .
cp "$legacy/opening_margin.cuh" .
patch --fuzz=0 -f -p1 -i "$legacy/opening.patch"
pin 112b82a31c59924d9ba60e2c1a77e615f24a7a1db7f121b0946808a2872df2a6 butterfly_kernels_v3.cu
cp butterfly_kernels_v3.cu legacy.cu
cp "$here/paired_opening.cuh" .
patch --fuzz=0 -f -p1 -i "$here/paired.patch"
binary=${NVCC:-nvcc}
objdump=${CUOBJDUMP:-cuobjdump}
"$binary" --version > nvcc.version
sha256sum "$(command -v "$binary")" "$(command -v "$objdump")" > toolkit.sha256
"$binary" -cubin -arch=sm_89 -O3 butterfly_kernels_v3.cu -o paired.sm89.cubin
"$binary" -cubin -arch=sm_89 -O3 legacy.cu -o legacy.sm89.cubin
for arm in paired legacy; do
    "$objdump" --dump-sass "$arm.sm89.cubin" > "$arm.sass"
    "$objdump" --dump-elf-symbols "$arm.sm89.cubin" > "$arm.symbols"
    grep -Eq 'code for sm_89' "$arm.sass"
    [[ $(grep -Ec 'Function : bfy_v3_' "$arm.sass") -eq 3 ]]
    awk '
        $1 ~ /^\/\*[[:xdigit:]]+\*\/$/ && NF > 2 {
            op = $2 ~ /^@/ ? $3 : $2
            sub(/[.;].*$/, "", op)
            print op
        }
    ' "$arm.sass" | LC_ALL=C sort -u > "$arm.opcodes"
    [[ $(wc -l < "$arm.opcodes") -ge 35 ]]
    if grep -Ev '^(BAR|BRA|BSSY|BSYNC|CALL|CS2R|EXIT|FLO|IADD3|IMAD|IMNMX|ISETP|LDG|LDL|LDS|LEA|LOP3|NOP|P2R|PLOP3|PRMT|R2UR|RED|S2R|S2UR|SEL|SHF|STG|STL|STS|UIADD3|UIMAD|UISETP|ULDC|ULEA|ULOP3|UMOV|USEL|USHF|WARPSYNC|YIELD)$' "$arm.opcodes" > "$arm.forbidden"; then
        cat "$arm.forbidden" >&2
        exit 1
    fi
    # FLO is integer find-leading-one. RED must use the integer global gradient ABI.
    grep -E '^[[:space:]]*/\*[[:xdigit:]]+\*/.*[[:space:]](FLO|RED)\.' "$arm.sass" > "$arm.integer-variants"
    if grep -Ev ' (FLO\.U32|RED\.E\.ADD\.64\.STRONG\.GPU) ' "$arm.integer-variants" > "$arm.unexpected-variants"; then
        cat "$arm.unexpected-variants" >&2
        exit 1
    fi
done
grep -Fq 'bfy_v3_pair_batch_fwd_bwd_kernel' paired.sass
grep -Fq 'bfy_v3_batch_fwd_bwd_kernel' legacy.sass
sha256sum paired.sm89.cubin legacy.sm89.cubin butterfly_kernels_v3.cu legacy.cu paired_opening.cuh opening_margin.cuh paired.sass legacy.sass > built.sha256
for function in bfy_v3_eval_records_kernel bfy_v3_adamw_update_kernel; do
    for arm in paired legacy; do
        awk -v fn="$function" '/Function : / {take=($NF==fn)} take' "$arm.sass" > "$arm.$function.sass"
        test -s "$arm.$function.sass"
    done
    cmp "paired.$function.sass" "legacy.$function.sass"
    sha256sum "paired.$function.sass" >> built.sha256
done
