#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick root}"); e="$r/evidence"; cd "$e"
test -s "$r/build/final.utc"
(cd "$r/build/source" && sha256sum --strict --quiet -c "$e/source.sha256")
sha256sum --strict --quiet -c "$r/build/BINARY.sha256"
echo '3c1c08729f99752060240a845ce373d92e84cc355d3deb2aa6aae11f296bbf27  ../panel/frozen/freeze.sha256' | sha256sum --strict --quiet -c -
echo 'ee143021b6a0a79508241c75d11a686ed6cd435d0c909e753e4b820886d53818  fit-review.md' | sha256sum --strict --quiet -c -
(cd "$r/panel/frozen" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
(cd "$r/smoke" && sha256sum --strict --quiet -c smoke.sha256)
for log in tokenizer runtime client carrier; do rg 'test result: ok\. [1-9]' "$r/build/$log-test.log" >/dev/null; done
test -s "$r/build/no-reader.log"
rg -q 'Finished' "$r/build/no-reader.log"
test ! -e FIT.sha256
date -u +%FT%T.%NZ > FIT.utc
sha256sum FIT.utc fit-review.md pre-run.md source.sha256 build-wick.sh seal-wick.sh dispatch-wick.sh smoke-wick.sh \
  recount-wick.sh recount.jq old-baseline-wick.sh "$r/build/BINARY.sha256" "$r/build/target/release/uor-chat" "$r/build/final.utc" \
  "$r/panel/frozen/freeze.sha256" "$r/review-fit/grader-controls/"*.sha256 "$r/smoke/smoke.sha256" "$r/cursor/freeze.sha256" "$r/role/archived-summary.json" > FIT.sha256
sha256sum --strict --quiet -c FIT.sha256; sha256sum FIT.sha256
