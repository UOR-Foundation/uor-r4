#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"
test "$(hostname -s)" = wick
test ! -e members.sha256
r=/mnt/plexpool/uor-r4-corpus/runs
packet=$r/private-question-span-packet.QaSzyOHP
baseline=$r/private-question-span-baseline.4v58WmGj
baseline_sha=8e161b987ae834cba223f2174cf332fd9c962053360fb3fa962142ef28f280d0
features=$r/private-question-span-client.FaOeNP8p/fresh-keys.jsonl
tokenizer=$r/20261128-codex-lexical-transfer/portable/inputs/tokenizer.json
deps=$r/codex-4418-grading.nQsiDx9x/target/release/deps
printf '%s  %s\n' "$baseline_sha" "$baseline/members.sha256" \
    03480f2d797bbde8009820283c36c57832e7609b622cc19b23f230f8715e80c8 "$features" \
    a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tokenizer" > inputs.sha256
sha256sum --strict --status -c inputs.sha256
(cd "$baseline"; sha256sum --strict --status -c members.sha256)
rustc --edition 2021 -D warnings -C opt-level=2 -L "dependency=$deps" \
    --extern serde_json="$(ls "$deps"/libserde_json-*.rlib)" \
    --extern uor_r4_tokenizer="$(ls "$deps"/libuor_r4_tokenizer-*.rlib)" coverage.rs -o coverage
./coverage "$tokenizer" "$packet/fresh-grade.jsonl" "$features" "$baseline/fresh.jsonl" > coverage.private.jsonl
# Pass the same detached grade an empty pair of model files for incumbent-only readback.
jq -n --slurpfile fresh_labels "$packet/fresh-grade.jsonl" \
    --slurpfile retain_labels "$packet/retention-grade.jsonl" \
    --slurpfile old_f "$baseline/fresh.jsonl" --slurpfile old_r "$baseline/retention.jsonl" \
    --slurpfile judgments baseline-adjudication.jsonl --argjson new_f '[]' --argjson new_r '[]' \
    --argjson swap_f '[]' --argjson swap_r '[]' -f grade.jq > baseline-grade.json
jq '.incumbent|del(.turns,.retention,.question_switches,.passage_edits,.families)' baseline-grade.json
jq -s '{supported:map(select(.answer_supported))|length,
    reachable:map(select(.answer_supported and (.matching_spans|length)>0))|length,
    unreachable:map(select(.answer_supported and (.matching_spans|length)==0)|.case_id)}' coverage.private.jsonl
sha256sum read-baseline.sh coverage.rs coverage baseline-adjudication.jsonl grade.jq inputs.sha256 \
    coverage.private.jsonl baseline-grade.json > members.sha256
sha256sum --strict --status -c members.sha256
sha256sum members.sha256
