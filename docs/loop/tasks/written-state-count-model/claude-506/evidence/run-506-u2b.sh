#!/bin/bash
# claude-506 U2 top1 relaunch with --name (first launch exited on "missing --name" before writing; bins already done). One run each; no rerun or parameter change.
set -uo pipefail
R=/mnt/plexpool/uor-r4-archive/c506
O=$R/out
C5=/mnt/plexpool/uor-r4-archive/c500/out
D=/mnt/plexpool/uor-r4-corpus/runs/20261120-pruned-r-fit-37/tune/c420
F0=/mnt/plexpool/uor-r4-corpus/runs/20261129-claude-448-full-f0-fa-r2/artifacts/v4f_d1024_l6_h8sk16_band0_sorted.uorbfy04
C0=/mnt/plexpool/uor-r4-corpus/runs/20261130-claude-454-run2/artifacts/v4k_d1024_l6_h8sk16_lookback0.uorbfy04
export TMPDIR=$R/tmp
ST=$O/u2.status
U2=$R/u2-target/release/claude506-u2
B="nice -n 10 taskset -c 12-15 $U2"
log() { echo "$(date -u +%FT%TZ) $*" >> "$ST"; }
run() { local n=$1; shift; local t0=$(date +%s)
  /usr/bin/time -v -o $O/$n.time "$@" 2> $O/$n.log; local rc=$?
  log "$n rc=$rc wall=$(( $(date +%s) - t0 ))s maxrss_kb=$(grep 'Maximum resident' $O/$n.time | awk '{print $NF}')"; return $rc; }
log "start pid $$ binary $(sha256sum $U2 | cut -c1-64) f0 $(sha256sum $F0 | cut -c1-64) c0 $(sha256sum $C0 | cut -c1-64)"
: skip run u2-bins-f0 $B bins --slice $O/S735.tokens.u16 --dev $D/dev-tune.tokens.u16 --id-bytes $D/id-bytes.u8 --model-masses $C5/full-f0.u64 --table-masses $O/S735-kn2.u64 --name f0-vs-S735-kn2 --out $O/u2-bins-f0.json
: skip run u2-bins-c0 $B bins --slice $O/S250.tokens.u16 --dev $D/dev-tune.tokens.u16 --id-bytes $D/id-bytes.u8 --model-masses $C5/full-c0.u64 --table-masses $O/S250-kn2.u64 --name c0-vs-S250-kn2 --out $O/u2-bins-c0.json
for spec in "S735 1 $F0" "S735 2 $F0" "S250 1 $C0" "S250 2 $C0"; do
  set -- $spec
  run u2-top1-$1-kn$2 $B top1 --slice $O/$1.tokens.u16 --highest $2 --tape $O/$1-kn$2.u64 --dev $D/dev-tune.tokens.u16 --threads 4 --model $3 --name $1-kn$2 --out $O/u2-top1-$1-kn$2.json || { log "STOP u2-top1-$1-kn$2 nonzero"; exit 7; }
done
log done; echo done > $O/u2.done
