#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?completed stock capture directory}")
cd "$root"
test -s capture-end.utc
test ! -e COUNT-RECOVERY.sha256
rg -Fq 'pair count' finalize.log
sha256sum -c PRESEAL.sha256 > recovery-predispatch-readback.txt

# The presealed checks still bind the exact input and collector bytes. The
# inherited post-collection readback filter expected the previous panel size.
sed -E 's/length == 256/length == 512/g; s/length == 128/length == 256/g;
  s/length == 4 and all\(length == 64\)/length == 8 and all(length == 64)/;
  s/length == 16 and all\(length == 16\)/length == 16 and all(length == 32)/g' \
  tool/dispatch.jq > dispatch-expanded.jq
if test ! -e checked-dispatch-rejected.json; then
  mv checked-dispatch.json checked-dispatch-rejected.json
  sha256sum records.jsonl > original-records.sha256
fi
sha256sum -c original-records.sha256
sed 's/pairs:64/pairs:128/g' check-reference-crossing.jq > check-reference-crossing-expanded.jq
sed -e 's|tool/dispatch.jq|dispatch-expanded.jq|' \
  -e 's|PRESEAL.sha256 finalize-capture.sh|PRESEAL.sha256 finalize-capture-expanded.sh dispatch-expanded.jq|' \
  finalize-capture.sh > finalize-capture-expanded.sh
sed -e 's|check-reference-crossing.jq|check-reference-crossing-expanded.jq|g' \
  -e 's|^./dispatch-stock.sh "\$root"$|test -s capture-end.utc|' \
  -e 's|finalize-capture.sh "\$root" > finalize.log|finalize-capture-expanded.sh "$root" > finalize-expanded.log|' \
  capture-wick.sh > finalize-stock-expanded.sh
chmod u+x finalize-capture-expanded.sh finalize-stock-expanded.sh
./finalize-stock-expanded.sh "$root"
sha256sum -c original-records.sha256
sha256sum recover-stock-count.sh original-records.sha256 \
  recovery-predispatch-readback.txt finalize.log checked-dispatch-rejected.json \
  finalize-stock-expanded.sh finalize-expanded.log > COUNT-RECOVERY.sha256
sha256sum COUNT-RECOVERY.sha256 >> CAPTURE-IDENTITIES.sha256
