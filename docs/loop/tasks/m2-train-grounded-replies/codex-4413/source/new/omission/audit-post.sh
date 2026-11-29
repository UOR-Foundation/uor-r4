#!/usr/bin/env bash
set -euo pipefail
[[ "$#" == 3 ]] || exit 2
stock=$1
candidate=$2
audit=$3
gawk '
    NR==FNR { sizes[$1]=strtonum("0x" $2); next }
    /Function : / { function_name=$NF }
    /CALL\.REL\.NOINC/ {
        if (!match($0,/CALL\.REL\.NOINC[[:space:]]+(0x[[:xdigit:]]+)/,call)) bad=1
        else {
            target=strtonum(call[1])
            if (!(function_name in sizes) || target%16 != 0 || target >= sizes[function_name]) bad=1
            print function_name, call[1]
        }
    }
    END { if (bad) exit 1 }
' "$audit/text-layout.txt" "$audit/sass.txt" > "$audit/direct-calls.txt"
test -s "$audit/direct-calls.txt"
for section in \
    .text.bfy_v4_eval_records_kernel .nv.constant0.bfy_v4_eval_records_kernel \
    .nv.constant2.bfy_v4_eval_records_kernel .nv.info.bfy_v4_eval_records_kernel \
    .text.bfy_v4_adamw_update_kernel .nv.constant0.bfy_v4_adamw_update_kernel \
    .nv.info.bfy_v4_adamw_update_kernel; do
    for object in "$stock" "$candidate"; do
        readelf -x "$section" "$object" | awk '/^[[:space:]]+0x/ {print $1,$2,$3,$4,$5}' > "$audit/${object##*/}$section.hex"
        test -s "$audit/${object##*/}$section.hex"
    done
    cmp "$audit/${stock##*/}$section.hex" "$audit/${candidate##*/}$section.hex"
done
sha256sum "$audit"/*.hex > "$audit/unchanged-sections.sha256"
