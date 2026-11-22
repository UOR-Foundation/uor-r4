#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick is-witness run}")
prior=$(realpath "${2:?sealed #4164 run}")
audit="$run/audit"
capture="$run/capture"
writer="$run/writer"
packet="$capture/home-writer-input.json"
predecessor="$prior/writer/target/release/job-copy-writer"
candidate="$writer/target/release/is-witness-writer"
d11=$(awk 'NR==3 {print $2}' "$prior/results/inputs.sha256")
cd "$audit"
test -s FIT.md
test ! -e FIT.sha256
test -s declaration-rivals-summary.json
test -s historical-all-passes-nothing.json
test -s historical-all-passes-home.json
grep -E "test .*is_witness::tests::.* [.][.][.] ok|test result: ok[.] [0-9]+ passed; 0 failed" "$writer/final-runtime-tests.log" > finite-tests.check
grep -q accepted_sole_event_clears_retry finite-tests.check
sha256sum "$writer/final-runtime-tests.log" "$writer/source/crates/uor-r4-discrete/src/"{conjunction,is_witness,job_is,persistent_cursor_diagnostic,retry}.rs "$writer/source/docs/labs/question-causal-state/is-witness/"{main.rs,Cargo.lock,Cargo.toml} > reviewed-source-and-tests.sha256
sha256sum -c reviewed-source-and-tests.sha256 > reviewed-source-and-tests.check
sha256sum -c calibration-inputs.sha256 > calibration-inputs.check
sha256sum -c calibration.sha256 > calibration-readback.check
(cd "$capture" && sha256sum -c frozen-inputs.sha256 PRESEAL.sha256 CAPTURE.sha256 QUESTION.sha256) > fresh-seals.check
sha256sum "$predecessor" "$candidate" "$d11" "$packet" > dispatch-inputs.sha256
sha256sum -c dispatch-inputs.sha256 > dispatch-inputs.check
date -u +%FT%TZ > FIT.utc
sha256sum FIT.md FIT.utc dispatch-inputs.{sha256,check} calibration-inputs.check calibration-readback.check fresh-seals.check \
  calibration.sha256 historical-all-passes-{nothing,home}.json declaration-rivals{-summary,}.json \
  reviewed-source-and-tests.{sha256,check} finite-tests.check \
  capture-independent.check physical-spans{,-summary}.json gold-cap-summary.json \
  "$capture"/{independent-calibration.sh,review-is-witness.jq,review-historical-passes.jq,review-declaration-rival.jq,seal-fit.sh} \
  "$capture"/{PRESEAL,CAPTURE,QUESTION,git-novelty}.sha256 > FIT.sha256
sha256sum -c FIT.sha256 > FIT.check
