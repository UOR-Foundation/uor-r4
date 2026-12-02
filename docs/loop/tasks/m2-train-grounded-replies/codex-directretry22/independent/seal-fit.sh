#!/usr/bin/env bash
set -euo pipefail

run=$(realpath "${1:?direct retry run directory}")
prior=$(realpath "${2:?frozen #4167 run directory}")
artifact=$(realpath "${3:?D11 artifact}")
candidate=$(realpath "${4:?candidate writer directory}")
audit=$(realpath "${5:?independent audit directory}")
cd "$audit"
test ! -e FIT.sha256
test ! -e "$run/results"
test "$(sha256sum "$artifact" | cut -d ' ' -f1)" = 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
test "$(sha256sum "$prior/writer/target/release/entry-cursor-writer" | cut -d ' ' -f1)" = 21e4083c65d23dcc4db3196bbe39d77688785b96ae66601b2c49ca97c35ef483
mapfile -t reader_headers < <(LC_ALL=C grep -aob 'UORRDR04' "$artifact" | cut -d: -f1)
test "${#reader_headers[@]}" -eq 1
od -An -tu4 -N12 -j "$((reader_headers[0]+12))" "$artifact" | awk '{$1=$1; print}' > reader-context.check
test "$(cat reader-context.check)" = '192 0 1'
jq -e '.rows == 256 and .pairs == 128 and .endings == ["now","present"] and
  .first_reply_lengths == [13] and .second_stops == [{kind:"eos",rows:256}]' capture-independent.json >/dev/null
for state in nothing home; do
  jq -e '.initial_passes == 256 and .empty_read_passes == 256 and .checked_source_less_form_9_literals == 256 and
    .empty_read_offset_one_misses == 0 and .direct_passes == 512 and .direct_released == 512' "historical-$state.json" >/dev/null
done
(cd "$prior/audit" && sha256sum -c FIT.sha256 dispatch-inputs.sha256) > predecessor-fit.check
(cd "$prior/results" && sha256sum -c inputs.sha256 raw.sha256) > predecessor-raw.check
(cd "$prior/writer" && sha256sum -c source-and-binary.sha256) > predecessor-binary.check
(cd "$run/capture" && sha256sum -c CAPTURE-IDENTITIES.sha256 STOCK.sha256 CAPTURE.sha256 QUESTION.sha256 \
  PRESEAL.sha256 SUPPLEMENTARY.sha256 git-novelty.sha256) > capture-identity.check
(cd "$candidate" && sha256sum -c source-and-binary.sha256 source-tree.sha256) > candidate-source.check
test -s candidate-qualification.check

sha256sum "$prior/writer/target/release/entry-cursor-writer" "$candidate/target/release/direct-retry-writer" \
  "$artifact" "$run/capture/home-writer-input.json" > dispatch-inputs.sha256
test "$(wc -l < dispatch-inputs.sha256)" -eq 4
sha256sum -c dispatch-inputs.sha256 > dispatch-inputs.check
date -u +%FT%T.%NZ > FIT.utc
sha256sum FIT.md FIT.utc reviewed-order.md dispatch-inputs.sha256 dispatch-inputs.check \
  capture-independent.check capture-independent.json capture-identity.check historical-{nothing,home}.json \
  predecessor-{fit,raw,binary}.check candidate-source.check candidate-qualification.check reader-context.check \
  rolling-{nothing,home}/receipts.json \
  ../capture/{CAPTURE-IDENTITIES,STOCK,CAPTURE,QUESTION,PRESEAL}.sha256 \
  "$candidate"/{source-and-binary,source-tree,calibration/calibration}.sha256 \
  independent/{capture,compact,counts,historical,readback}.jq \
  independent/{seal-fit,verify-candidate,verify-capture,verify-fresh}.sh > FIT.sha256
sha256sum -c FIT.sha256
