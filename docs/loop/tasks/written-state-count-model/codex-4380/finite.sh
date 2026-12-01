#!/usr/bin/env bash
set -euo pipefail
umask 077
unit=$(dirname "$(realpath "$0")")
b=$(realpath "${1:?built programs}")
out=$(realpath -m "${2:?new output dir}")
mkdir "$out"; cd "$out"
(cd "$b" && sha256sum --strict --status -c binaries.sha256)
source "$unit/../codex-4379/gpu/wick-lease.sh"
"$b/oracle" fixture prior
"$b/reference" fixture prior/input.tsv data
for f in shard-0 shard-1 joined; do
    "$b/shard" "data/$f.bin" "$f.cells" 2> "$f.log"
    "$b/reference" exact "data/$f.bin" "$f.cells" > "$f.counts"
done
printf '%s\n' "$PWD/shard-0.cells" "$PWD/shard-1.cells" > shards.list
printf '%s\n' "$PWD/shard-1.cells" "$PWD/shard-0.cells" > reversed.list
printf '%s\n' "$PWD/joined.cells" > joined.list
"$b/reference" tsv data/joined.bin joined.tsv
"$b/emit" joined.tsv events.tsv
for budget in 400 100000; do
    "$b/table" pack joined.tsv events.tsv "$budget" "reference-$budget.bin"
    for shape in shards reversed joined; do
        "$b/merge" "$budget" "$shape-$budget.bin" "$shape.list" "$shape-$budget.cells" 2> "$shape-$budget.log"
        cmp "$shape-$budget.cells" joined.cells
        cmp "$shape-$budget.bin" "reference-$budget.bin"
    done
done
printf '%s\n' "$PWD/shard-0.cells" > left.list
printf '%s\n' "$PWD/shard-1.cells" > right.list
for side in left right; do
    "$b/merge" 100000 "$side.bin" "$side.list" 2> "$side.log"
done
for arm in left right shards-100000; do
    "$b/table" read "$arm.bin" 3 1 1540 > "$arm.cold"
    "$b/replay" read "$arm.bin" 3 1 1540 > "$arm.cuda"
    cmp "$arm.cold" "$arm.cuda"
done
printf '0\t1\t60000\t6\n1\t2\t1\t6\nstop\teos\n' > global.expected
cmp global.expected shards-100000.cuda
grep -Fxq $'0\t1\t50000\t4' left.cuda
grep -Fxq $'0\t1\t50001\t4' right.cuda
sha256sum joined.cells reference-{400,100000}.bin shards-100000.cuda > verified.sha256
