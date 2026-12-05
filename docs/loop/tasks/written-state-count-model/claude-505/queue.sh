#!/bin/bash
# claude-505: the nine full runs, seed by seed across arms, one at a time on GPU 0.
# A crashed run (rc != 0) is rerun once with the same seed under NAME-r2.
# While the queue lives it renews the claude-c505 lease to now + 2 h every 20 min, so the
# lease lapses on its own within 2 h if the queue dies.
set -u
W=/workspace/c505
renew() { python3 - <<'PY'
import json, datetime
p = "/root/leases/claude-c505.json"
d = json.load(open(p))
now = datetime.datetime.now(datetime.timezone.utc)
d["renewed"] = now.strftime("%Y-%m-%dT%H:%M:%SZ")
d["expires"] = (now + datetime.timedelta(hours=2)).strftime("%Y-%m-%dT%H:%M:%SZ")
json.dump(d, open(p, "w"), indent=2)
PY
}
( while true; do renew; sleep 1200; done ) &
RENEW=$!
trap 'kill $RENEW 2>/dev/null' EXIT
for SEED in 20261128 20261205 20261206; do
  for SK in 16 32 64; do
    NAME=s${SEED}-sk${SK}
    if [[ -f $W/runs/$NAME/train.log ]] && grep -q "RUN_DONE $NAME rc=0" $W/runs/$NAME/train.log; then continue; fi
    echo "START $NAME $(date -u +%FT%TZ)"
    $W/podrun.sh $NAME $SK $SEED 200000000 2 50000000
    if ! grep -q "RUN_DONE $NAME rc=0" $W/runs/$NAME/train.log; then
      echo "CRASH $NAME $(date -u +%FT%TZ); rerun once"
      $W/podrun.sh $NAME-r2 $SK $SEED 200000000 2 50000000
      grep -q "RUN_DONE $NAME-r2 rc=0" $W/runs/$NAME-r2/train.log || echo "CRASH_TWICE $NAME"
    fi
    echo "END $NAME $(date -u +%FT%TZ)"
  done
done
echo QUEUE_DONE
