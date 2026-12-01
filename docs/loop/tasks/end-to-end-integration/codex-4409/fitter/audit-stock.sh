#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 3 ]]; then
    printf 'usage: %s STOCK_CUBIN FITTER NEW_AUDIT_DIR\n' "$0" >&2
    exit 2
fi
cubin=$1
fitter=$2
out=$3
cuobjdump=${CUOBJDUMP:-/usr/local/cuda/bin/cuobjdump}
mkdir "$out"
sha256sum "$cubin" "$fitter" > "$out/objects.sha256"
[[ $(awk 'NR == 1 {print $1}' "$out/objects.sha256") == 35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47 ]]
readelf -h "$cubin" > "$out/header.txt"
readelf -SW "$cubin" > "$out/sections.txt" 2> "$out/readelf-warnings.txt"
rg -q 'Class:[[:space:]]+ELF64' "$out/header.txt"
rg -q 'Machine:[[:space:]]+NVIDIA CUDA architecture' "$out/header.txt"
"$cuobjdump" --list-ptx "$cubin" > "$out/ptx.txt" 2>&1 || true
rg -q 'No PTX file found to extract' "$out/ptx.txt"
if rg -qi '\.ptx|\bptx\b' "$out/sections.txt"; then exit 1; fi
"$cuobjdump" --dump-sass "$cubin" > "$out/sass.txt"
[[ $(rg -c 'code for sm_89' "$out/sass.txt") == 1 ]]
gawk '
    {
        sub(/^[[:space:]]*\[[[:space:]]*[[:digit:]]+\][[:space:]]*/, "")
        if ($7 ~ /X/) {
            if ($1 !~ /^\.text\./) exit 1
            print substr($1,7), $5
        }
    }
' "$out/sections.txt" > "$out/text-layout.txt"
awk '{print $1}' "$out/text-layout.txt" | sort > "$out/symbols.txt"
diff -u <(printf '%s\n' bfy_v4_adamw_update_kernel bfy_v4_batch_fwd_bwd_kernel bfy_v4_eval_records_kernel) "$out/symbols.txt"
gawk '
    NR == FNR { sizes[$1]=strtonum("0x" $2); next }
    /Function : / {
        name=$NF
        if (!(name in sizes) || seen[name]++) bad=1
    }
    /^[[:space:]]*\/\*[[:xdigit:]]+\*\// {
        line=$0
        match(line,/\/\*([[:xdigit:]]+)\*\//,address)
        if (strtonum("0x" address[1]) != 16 * count[name]++) bad=1
        sub(/^[[:space:]]*\/\*[[:xdigit:]]+\*\/[[:space:]]*/, "",line)
        sub(/^@!?[[:alnum:]]+[[:space:]]+/,"",line)
        if (!match(line,/^([[:upper:][:digit:]_.]+)([[:space:]]|;)/,decoded)) bad=1
        else print name, address[1], decoded[1]
    }
    END {
        for (name in sizes) if (sizes[name] != 16 * count[name]) bad=1
        if (bad) exit 1
    }
' "$out/text-layout.txt" "$out/sass.txt" > "$out/decoded.txt"
awk '{count[$3]++} END {for (form in count) print form,count[form]}' "$out/decoded.txt" | sort > "$out/opcodes.txt"
# Allowed SM89 families and their observed integer, register, memory and control modifiers.
# FLO.U32 is integer find-leading-one. CALL destinations remain inside the audited executable text.
awk '{print $1}' "$out/opcodes.txt" | rg -vx '(BAR\.SYNC\.DEFER_BLOCKING|BRA|BSSY|BSYNC|CALL\.REL\.NOINC|CS2R|EXIT|FLO\.U32|U?IADD3(\.X)?|U?IMAD(\.(IADD|MOV(\.U32)?|SHL\.U32|U32|WIDE(\.U32(\.X)?)?|X))?|IMNMX(\.U32)?|U?ISETP\.(EQ|GE|GT|LE|LT|NE)(\.U32)?\.(AND|OR)(\.EX)?|LDG\.E(\.(64|S16|U16|U8))?(\.CONSTANT)?|LDL(\.(128|64|LU\.64))?|LDS(\.(128|64))?|U?LEA(\.HI(\.X(\.SX32)?)?)?|U?LOP3\.LUT|NOP|P2R|PLOP3\.LUT|PRMT|R2UR|RED\.E\.ADD\.64\.STRONG\.GPU|S2R|S2UR|U?SEL|U?SHF\.(L\.(U32|U64\.HI)|R\.(S32\.HI|S64|U32\.HI|U64))|STG\.E(\.(64|U16))?|STL(\.(128|64))?|STS(\.(128|64))?|ULDC(\.64)?|UMOV|WARPSYNC|YIELD)' > "$out/rejected.txt" && result=0 || result=$?
[[ "$result" == 1 && ! -s "$out/rejected.txt" ]]
readelf -d "$fitter" > "$out/driver-dynamic.txt"
sed -nE 's/.*NEEDED.*\[(.*)\].*/\1/p' "$out/driver-dynamic.txt" | sort > "$out/driver-needed.txt"
diff -u <(printf '%s\n' ld-linux-x86-64.so.2 libc.so.6 libgcc_s.so.1) "$out/driver-needed.txt"
ldd "$fitter" > "$out/driver-ldd.txt"
if rg -qi 'not found|nvrtc|cudart|cublas|cudnn|cutlass' "$out/driver-ldd.txt"; then exit 1; fi
