#!/bin/bash
# claude-506 U3 pod watcher: at z0 RUN_DONE, or at the 6 h deadline, copy runs/z0 to Wick,
# verify every file's sha256 on both sides, then destroy the pod. Prints one line per event.
POD=vast-64314681
UP=$HOME/uor-r4/scripts/pod/uor-pod
DEADLINE=$(date -j -u -f %Y-%m-%dT%H:%M:%SZ 2026-12-06T05:40:00Z +%s)
DST=/mnt/plexpool/uor-r4-archive/c506/out/u3/pod
fetch_and_down() {
  ssh wick "mkdir -p $DST"
  $UP ssh $POD 'test -d /workspace/c506/runs/z0 && tar -C /workspace/c506/runs -cf - z0' | ssh wick "tar -C $DST -xf -"
  A=$($UP ssh $POD 'cd /workspace/c506/runs && find z0 -type f | sort | xargs sha256sum' 2>/dev/null)
  B=$(ssh wick "cd $DST && find z0 -type f | sort | xargs sha256sum")
  if [ -n "$A" ] && [ "$A" = "$B" ]; then echo "COPIED_OK $(echo "$A" | wc -l) files"; else echo "COPY_MISMATCH ($1)"; [ "$1" = deadline ] || return 1; fi
  echo y | $UP down $POD --confirm-archived > $SCRATCH/u3-down.log 2>&1
  echo "DOWN rc=$? ($1)"
}
while true; do
  now=$(date -u +%s)
  if [ "$now" -ge "$DEADLINE" ]; then echo "DEADLINE reached"; fetch_and_down deadline; exit 0; fi
  L=$($UP ssh $POD 'grep -h RUN_DONE /workspace/c506/runs/z0/train.log 2>/dev/null' 2>/dev/null)
  if [ -n "$L" ]; then echo "RUN_END $L"; fetch_and_down run-end && exit 0; sleep 300; continue; fi
  sleep 120
done
