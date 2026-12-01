#!/usr/bin/env bash
# [codex] Bind the readback to the actual execution, including the expected (non-exchanged) labels.
set -euo pipefail
[[ $# == 3 ]] || { echo 'usage: verify-capture.sh GO GO_SHA OUTPUT' >&2; exit 2; }
go=$1
out=$3
hash(){ sha256sum "$1" | cut -d' ' -f1; }
test "$(hash "$go")" = "$2"
jq -r '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$go" | sha256sum --strict --quiet -c -
(cd "$out"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c members.sha256)
test "$(cat "$out/exit-code")" = 0
checkpoint=$(jq -er .pins.checkpoint.sha256 "$go")
manifest=$(jq -er .pins.manifest.sha256 "$go")
tokenizer=$(jq -er .pins.tokenizer.sha256 "$go")
for cohort in fit development; do
  base=0; if [[ $cohort == development ]]; then base=64; fi
  for arm in stock matched matched_eos exchanged exchanged_eos; do
    artifact=null
    training=null
    if [[ $arm != stock ]]; then
      study=aligned; if [[ $arm == exchanged* ]]; then study=exchanged; fi
      artifact=$(hash "$out/$study.reader")
      training=$(jq -er --arg k "fit_$study" '.pins[$k].sha256' "$go")
    fi
    jq -e -s --arg arm "$arm" --argjson base "$base" --arg artifact "$artifact" --arg training "$training" --arg cp "$checkpoint" --arg mf "$manifest" --arg tk "$tokenizer" '
     (map(.id)|sort)==[range($base;$base+64)] and all(.[]; .arm==$arm and .trace.checkpoint_sha256==$cp and .trace.manifest_sha256==$mf and .trace.tokenizer_sha256==$tk and
       (if $arm=="stock" then .trace.learned_source==null else .trace.learned_source.artifact_sha256==$artifact and .trace.learned_source.training_sha256==$training end))' "$out/$arm.$cohort.capture.jsonl" >/dev/null
  done
done
jq -e '.rows==640 and .ordinary_state_and_proposals_match==true' "$out/physical-writer.json" >/dev/null
echo 'verified 640 row, arm, prompt roster, model, reader, training, tokenizer and manifest identities'
