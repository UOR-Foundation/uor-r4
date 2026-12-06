#!/bin/bash
# claude-506 U1 run (PROTOCOL e28980a4). One run each; no rerun or parameter change.
set -uo pipefail
R=/mnt/plexpool/uor-r4-archive/c506
O=$R/out
C5=/mnt/plexpool/uor-r4-archive/c500/out
export TMPDIR=$R/tmp
mkdir -p "$TMPDIR"
ST=$O/run.status
SC=$HOME/work/claude/c506/u1/qgate/docs/loop/tasks/written-state-count-model/claude-500/q0/target/release/claude500-q0
B="nice -n 10 taskset -c 12-15 $SC"
D=/mnt/plexpool/uor-r4-corpus/runs/20261120-pruned-r-fit-37/tune/c420
MASK=$C5/disjoint-mask.u8
T="--dev $D/dev-tune.tokens.u16 --classes $D/dev-tune.novel.u8 --id-bytes $D/id-bytes.u8 --mask $MASK"
log() { echo "$(date -u +%FT%TZ) $*" >> "$ST"; }
run() { # name, cmd...
  local n=$1; shift
  local t0=$(date +%s)
  /usr/bin/time -v -o $O/$n.time "$@" 2> $O/$n.log
  local rc=$?
  log "$n rc=$rc wall=$(( $(date +%s) - t0 ))s maxrss_kb=$(grep 'Maximum resident' $O/$n.time | awk '{print $NF}')"
  return $rc
}
log "start pid $$ binary $(sha256sum $SC | cut -c1-64)"
[ "$(sha256sum $SC | cut -c1-64)" = 4906d28b5172c4a2371be6da00cd6bda1be6b22bbfde487fcc3b3a7b09875b6e ] || { log "STOP binary sha"; exit 2; }

# Tape and input checks (ORDER stop conditions)
chk() { [ "$(sha256sum $1 | cut -c1-64)" = "$2" ] || { log "STOP sha $1"; exit 3; }; }
chk $C5/full-f0.u64 783049fd7d1718e946f3e320af252c4a4e9499eac980113061e38bf7caf73211
chk $C5/full-c0.u64 41862131fe83152ca4efbdd34f94ba3a2e486e4d49e5c73ab6d6752d41efa7a0
chk $MASK 6d922051703cf2ad69d90e96cbd32a189eaa4417ccb6d83b322fa3848ba8b42b
chk $D/dev-tune.tokens.u16 75c6d1ac479bf120bac3aa60ac160536e8146f8052aa49c002209500799b7d0a
chk $O/S735.tokens.u16 6e23ac9d5cfaf87a05381473de8adb9a62df3106314da6890c74037ddb08bdb1
chk $O/S250.tokens.u16 afaf918132e6c93636b0014fadee6dd1125a9265959a86e811f0263cf54d9264
log "input shas ok"

# Gate I1: rebuilt binary reproduces claude-500's tallies
strip='walk(if type=="object" then with_entries(select(.key|test("path|binary|elapsed|wall|seconds|time")|not)) else . end)'
for m in f0 c0; do
  run i1-tally-$m $B tally $T --name $m --masses $C5/full-$m.u64 --paired T2=$C5/kn2.u64 --paired unigram=$C5/kn0.u64 --paired untrained=$C5/full-u0.u64 --out $O/i1-tally-$m.json || { log "STOP i1 $m failed"; exit 4; }
  if diff <(jq -S "$strip" $C5/tally-$m.json) <(jq -S "$strip" $O/i1-tally-$m.json) > $O/i1-$m.diff; then
    log "I1 $m PASS"
  else
    log "STOP I1 $m differs (see i1-$m.diff)"; exit 5
  fi
done

# Tables
for S in S250 S735; do
  for N in 0 1 2 3; do
    PRE=""
    [ $N = 3 ] && PRE="prlimit --as=14000000000"
    run $S-kn$N $PRE $B kn --train $O/$S.tokens.u16 --dev $D/dev-tune.tokens.u16 --classes $D/dev-tune.novel.u8 --id-bytes $D/id-bytes.u8 --highest $N --pieces 64 --threads 4 --out-masses $O/$S-kn$N.u64 --out $O/$S-kn$N.json
    if [ $? -ne 0 ]; then
      log "$S-kn$N FAILED"; [ $N = 3 ] && continue; exit 6
    fi
    log "$S-kn$N tape $(sha256sum $O/$S-kn$N.u64 | cut -c1-64) bytes $(stat -c %s $O/$S-kn$N.u64)"
    run tally-$S-kn$N $B tally $T --name $S-kn$N --masses $O/$S-kn$N.u64 --out $O/tally-$S-kn$N.json || log "tally-$S-kn$N FAILED"
  done
done

# Paired model tallies
run tally-c0-S250 $B tally $T --name c0 --masses $C5/full-c0.u64 --paired S250-kn1=$O/S250-kn1.u64 --paired S250-kn2=$O/S250-kn2.u64 --out $O/tally-c0-S250.json || log "tally-c0-S250 FAILED"
run tally-f0-S735 $B tally $T --name f0 --masses $C5/full-f0.u64 --paired S735-kn1=$O/S735-kn1.u64 --paired S735-kn2=$O/S735-kn2.u64 --out $O/tally-f0-S735.json || log "tally-f0-S735 FAILED"
log "done"
echo done > $O/run.done
