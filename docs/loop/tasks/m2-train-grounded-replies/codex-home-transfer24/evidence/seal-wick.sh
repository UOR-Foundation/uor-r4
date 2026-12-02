#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?root}")
p="$(dirname "$r")/20261124-codex-thirdjobaction"
cd "$r/grade"
sha256sum --strict --quiet -c GRADING.sha256
(cd "$r/ordinary/panel" && sha256sum --strict --quiet -c freeze.sha256)
(cd "$r/ordinary/panel/long" && sha256sum --strict --quiet -c long.sha256)
(cd "$r/ordinary/fit" && sha256sum --strict --quiet -c fit.sha256)
(cd "$r/ordinary/reader/build" && sha256sum --strict --quiet -c executable.sha256)
(cd "$r/capture/primary" && sha256sum --strict --quiet -c CAPTURE.sha256)
g="$r/ordinary/reader/stock-trace/example-candidate-observed.json"
jq -e '.turns[1].question_reader_trace.retry[2] | .agreement and .held_before_agreement.source==120 and .held_before_agreement.token==602 and .words[21]==36 and .words[22]==435' "$g" >/dev/null
echo '26aaf8e18a5a4423fa3c4e4e0c0550dae1a04e8420f959f47c7996c367e4198a  ../writer/target/release/statement-release' | sha256sum -c -
echo '1235a17c5a9f89a36491204bc2569f9b4bf00594aadff3498ee9a26566589ff7  ../ordinary/reader/build/target/release/uor-chat' | sha256sum -c -
test ! -e FIT.sha256
date -u +%FT%T.%NZ > FIT.utc
sha256sum FIT.utc FIT.md GRADING.sha256 "$r/ordinary/reader/build"/{source,executable}.sha256 \
 "$r"/{writer/target/release/statement-release,ordinary/reader/build/target/release/uor-chat} \
 "$r"/evidence/{pre-run.md,seal-wick.sh,dispatch-wick.sh,recount.jq,recount-wick.sh,ordinary-grade-wick.sh,ordinary-trace.jq,ordinary-trace-wick.sh} \
 "$r"/ordinary/{fit/fit.sha256,panel/freeze.sha256,panel/long/long.sha256} "$r/capture/primary"/{CAPTURE.sha256,blind.json,spans.json,first-home.json,pending.json,rival.json,successor-rival.json} "$p/results/runtime.sha256" > FIT.sha256
sha256sum --strict --quiet -c FIT.sha256
sha256sum FIT.sha256
