#!/bin/bash
S=out/u3/score-c0.status
until grep -qE "done|STOP|FAIL" $S; do sleep 30; done
if grep -q "^.* done$" $S && grep -q "full sha matches expected" $S; then
  ./score-506-u3.sh z0 /mnt/plexpool/uor-r4-archive/c506/out/u3/pod/z0/artifacts/z0.uorbfy04
else
  echo "$(date -u +%FT%TZ) STOP: c0 did not reproduce; z0 not scored" >> out/u3/score-z0.status
fi
