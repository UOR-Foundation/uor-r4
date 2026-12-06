#!/bin/bash
# claude-506 U3 scoring (PROTOCOL-U3). Usage: score-506-u3.sh NAME MODEL [EXPECT_FULL_SHA]
# One run each; no rerun or parameter change. Wick CPU cores 12-15, nice 10.
set -uo pipefail
N=$1; M=$2; EXP=${3:-}
R=/mnt/plexpool/uor-r4-archive/c506
O=$R/out/u3
C5=/mnt/plexpool/uor-r4-archive/c500/out
export TMPDIR=$R/tmp
mkdir -p "$O" "$TMPDIR"
ST=$O/score-$N.status
SC=$R/u3s-target/release/claude500-q0
B="nice -n 10 taskset -c 12-15 $SC"
T=$HOME/uor-codex/20261118-diagnostics/inputs/c420/train.tokens.u16
D=/mnt/plexpool/uor-r4-corpus/runs/20261120-pruned-r-fit-37/tune/c420
log() { echo "$(date -u +%FT%TZ) $*" >> "$ST"; }
log "start pid $$ model $M sha $(sha256sum $M | cut -c1-64) scorer $(sha256sum $SC | cut -c1-64)"
[ "$(sha256sum $SC | cut -c1-64)" = ed10de86e26527941c743f49c184ec6d6dfc4b756affaeac22967572bf0e074a ] || { log "STOP scorer sha"; exit 2; }
COMMON="--dev $D/dev-tune.tokens.u16 --limit-targets 2000 --gate 1"
$B scale --model $M --train $T --records 64 --threads 4 --out $O/scale-$N.json 2> $O/scale-$N.log || { log "STOP scale failed"; exit 3; }
K=$(jq -r .picked_k $O/scale-$N.json); log "picked_k $K"
for v in a:4 b:1 c:4; do
  $B v4 --model $M --k $K $COMMON --threads ${v#*:} --out-masses $O/gate-$N-${v%:*}.u64 --out $O/gate-$N-${v%:*}.json 2> $O/gate-$N-${v%:*}.log || { log "STOP gate ${v%:*} failed"; exit 4; }
done
SA=$(sha256sum $O/gate-$N-a.u64 | cut -c1-64); SB=$(sha256sum $O/gate-$N-b.u64 | cut -c1-64); SCC=$(sha256sum $O/gate-$N-c.u64 | cut -c1-64)
if [ "$SA" = "$SB" ] && [ "$SB" = "$SCC" ]; then log "gate (a) PASS $SA"; else log "gate (a) FAIL $SA $SB $SCC"; exit 5; fi
GB=$(jq -r '.gate_b.pass and .pre_gate.pass' $O/gate-$N-a.json); log "gate (b) $GB $(jq -c .gate_b $O/gate-$N-a.json)"
[ "$GB" = true ] || { log "STOP gate (b) not passed: no result"; exit 6; }
$B v4 --model $M --k $K --dev $D/dev-tune.tokens.u16 --threads 4 --out-masses $O/full-$N.u64 --out $O/full-$N.json 2> $O/full-$N.log || { log "STOP full failed"; exit 7; }
FS=$(sha256sum $O/full-$N.u64 | cut -c1-64); log "full $FS"
if [ -n "$EXP" ]; then [ "$FS" = "$EXP" ] && log "full sha matches expected" || { log "STOP full sha differs from $EXP"; exit 8; }; fi
log "done"; echo done > $O/score-$N.done
