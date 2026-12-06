#!/bin/bash
cd ~/work/claude/c508/out/bench
export TMPDIR=/mnt/plexpool/uor-r4-archive/c508/tmp; mkdir -p $TMPDIR
for pair in "ctx128 /mnt/plexpool/uor-r4-archive/c508/runs/s20261128-ctx/artifacts/s20261128-ctx.uorbfy04" "sk16s206 /mnt/plexpool/uor-r4-archive/c505/models/s20261206-sk16/artifacts/s20261206-sk16.uorbfy04" "ctx128b /mnt/plexpool/uor-r4-archive/c508/runs/s20261128-ctx/artifacts/s20261128-ctx.uorbfy04" "sk16s206b /mnt/plexpool/uor-r4-archive/c505/models/s20261206-sk16/artifacts/s20261206-sk16.uorbfy04"; do
 set -- $pair
 nice -n 10 taskset -c 12 ~/work/claude/c508/s-arm/docs/loop/tasks/written-state-count-model/claude-508/trainer/target/release/butterfly-v4 bench-cpu --ckpt $2 --out bench-$1.json > bench-$1.log 2>&1; echo "$1 rc=$?" >> status
done
echo ALL_DONE >> status
