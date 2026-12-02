#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?owned run directory}")
cd "$root/grade"
test ! -e INSTRUMENT-REPAIR.sha256
test ! -e READBACK.sha256
sha256sum --strict --quiet -c FIT.sha256 dispatch-inputs.sha256
patch --fuzz=0 -o join-readback.jq join.jq join-readback.patch
jq -en '
  [[43,73],[74,89],[90,116],[117,128]] as $eligible |
  [43,73] as $span |
  ($eligible|index($span))==null and any($eligible[];.==$span) and
  (any($eligible[];.==[43,74])|not)
' > membership-repair.check
sha256sum INSTRUMENT-REPAIR.md grade-repair-wick.sh join-readback.patch join-readback.jq \
  membership-repair.check join-initial.stderr join-initial-example.json > INSTRUMENT-REPAIR.sha256
sha256sum --strict -c INSTRUMENT-REPAIR.sha256
sed 's/-escf join\.jq /-escf join-readback.jq /' grade-wick.sh | bash -s -- "$root"
