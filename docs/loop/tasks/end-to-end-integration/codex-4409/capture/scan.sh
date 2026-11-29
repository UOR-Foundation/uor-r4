#!/usr/bin/env bash
set -euo pipefail
[[ $# == 3 ]] || { echo 'usage: scan.sh CUBIN {stock,observer} NEW_EVIDENCE_DIRECTORY' >&2; exit 2; }
cubin=$1
kind=$2
out=$3
cuobjdump=${CUOBJDUMP:-/usr/local/cuda/bin/cuobjdump}
allowlist=$(dirname "$(realpath "$0")")/sm89-allowed.txt
case "$kind" in
    stock) want=3 ;;
    observer) want=1 ;;
    *) exit 2 ;;
esac
mkdir "$out"
sha256sum "$cubin" "$allowlist" > "$out/inputs.sha256"
readelf -h "$cubin" > "$out/header.txt"
readelf -SW "$cubin" > "$out/sections.txt" 2> "$out/readelf-warnings.txt"
rg -q 'Class:[[:space:]]+ELF64' "$out/header.txt"
rg -q 'Machine:[[:space:]]+NVIDIA CUDA architecture' "$out/header.txt"
"$cuobjdump" --list-ptx "$cubin" > "$out/ptx.txt" 2>&1 || true
rg -q 'No PTX file found to extract' "$out/ptx.txt"
! rg -qi '\.ptx|\bptx\b' "$out/sections.txt"
"$cuobjdump" --dump-sass "$cubin" > "$out/sass.txt"
[[ $(rg -c 'code for sm_89' "$out/sass.txt") == 1 ]]
awk '
    {
        sub(/^[[:space:]]*\[[[:space:]]*[[:digit:]]+\][[:space:]]*/, "")
        if ($7 ~ /X/) {
            if ($1 !~ /^\.text\./) exit 1
            print substr($1,7), $5
        }
    }
' "$out/sections.txt" > "$out/text-layout.txt"
[[ $(wc -l < "$out/text-layout.txt") == "$want" ]]
gawk '
    NR == FNR { sizes[$1]=strtonum("0x" $2); next }
    /Function : / {
        function_name=$NF
        if (!(function_name in sizes) || seen[function_name]++) bad=1
    }
    /^[[:space:]]*\/\*[[:xdigit:]]+\*\// {
        line=$0
        match(line,/\/\*([[:xdigit:]]+)\*\//,address)
        if (strtonum("0x" address[1]) != 16 * instructions[function_name]++) bad=1
        sub(/^[[:space:]]*\/\*[[:xdigit:]]+\*\/[[:space:]]*/, "",line)
        sub(/^@!?[[:alnum:]]+[[:space:]]+/,"",line)
        if (!match(line,/^([[:upper:][:digit:]_.]+)([[:space:]]|;)/,decoded)) bad=1
        else print function_name, address[1], decoded[1]
    }
    END {
        for (name in sizes) if (sizes[name] != 16 * instructions[name] || !seen[name]) bad=1
        if (bad) exit 1
    }
' "$out/text-layout.txt" "$out/sass.txt" > "$out/decoded.txt"
LC_ALL=C awk '{print $3}' "$out/decoded.txt" | LC_ALL=C sort -u > "$out/forms.txt"
LC_ALL=C comm -23 "$out/forms.txt" "$allowlist" > "$out/rejected.txt"
test ! -s "$out/rejected.txt"
printf 'PASS: %s executable sections, %s integer/memory/control instruction slots; no PTX\n' \
    "$want" "$(wc -l < "$out/decoded.txt")" | tee "$out/PASS"
