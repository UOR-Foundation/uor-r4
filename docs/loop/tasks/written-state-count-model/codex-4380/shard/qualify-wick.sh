#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ "$(hostname -s)" == wick ]]
cd -- "$(dirname -- "$(realpath -- "$0")")"
rustc -O --edition=2021 synthetic.rs -o shard-synthetic
./shard-synthetic fixture
for name in empty-cells partial-merge capacity mixed; do
    bash run-wick.sh "fixture/$name.input" "fixture/$name.cells" 2>"fixture/$name.log"
    cmp "fixture/$name.expected" "fixture/$name.cells"
    printf 'byte-identical %s %s bytes\n' "$name" "$(wc -c <"fixture/$name.cells")"
done
for name in empty-input partial-row bad-reset bad-mask missing-reset oversized; do
    if bash run-wick.sh "fixture/$name.input" "fixture/$name.cells" 2>"fixture/$name.log"; then
        printf 'malformed input accepted: %s\n' "$name" >&2
        exit 1
    fi
    grep -q '^shard: ' "fixture/$name.log"
    test ! -e "fixture/$name.cells"
    printf 'rejected %s\n' "$name"
done
if bash run-wick.sh fixture/empty-cells.input fixture/mixed.cells 2>fixture/no-overwrite.log; then
    printf 'existing output overwritten\n' >&2
    exit 1
fi
grep -q '^shard: cannot publish output: ' fixture/no-overwrite.log
cmp fixture/mixed.expected fixture/mixed.cells
printf 'preserved existing output\n'

# Supply all four function names so failures must come from the bad opcode.
for mnemonic in F2I.U32.FTZ I2F.U32 MUFU.RCP FADD DADD HMMA.16816 ATOMG.E.ADD.F32.FTZ.RN.STRONG.GPU; do
    if awk -f integer-sass.awk >"fixture/audit-${mnemonic}.log" 2>&1 <<SASS
Function : measure_depth
    /*0000*/ EXIT ;
Function : sort_tiles
    /*0000*/ EXIT ;
Function : merge_runs
    /*0000*/ @P0 $mnemonic R0, R1 ;
Function : count_runs
    /*0000*/ EXIT ;
SASS
    then
        printf 'SASS audit accepted %s\n' "$mnemonic" >&2
        exit 1
    fi
    grep -Fq "Unaudited opcode in merge_runs:" "fixture/audit-${mnemonic}.log"
    grep -Fq "$mnemonic" "fixture/audit-${mnemonic}.log"
    printf 'SASS audit rejected %s\n' "$mnemonic"
done
