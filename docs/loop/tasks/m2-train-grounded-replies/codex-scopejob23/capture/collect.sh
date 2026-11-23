#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"

run_root=/mnt/plexpool/uor-r4-corpus/runs
prior=$run_root/20261122-codex-pending-reader/capture
program=owned-capture-target/release/third-period-ordinary-capture

case "${1:?usage: collect.sh preflight|seal|collect|readback}" in
preflight)
    test ! -e BLIND.sha256
    (cd "$prior" && sha256sum -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 frozen-inputs.sha256) > predecessor-readback.txt
    if [[ -e frozen-inputs.sha256 ]]; then
        cmp "$prior/frozen-inputs.sha256" frozen-inputs.sha256
    else
        cp "$prior/frozen-inputs.sha256" .
    fi
    sha256sum -c frozen-inputs.sha256 > frozen-inputs-check.txt
    sha256sum "$prior/"{CAPTURE.sha256,manifest.json,reference-final.json,STOCK.sha256,frozen-inputs.sha256} > predecessor.sha256
    jq -ef design.jq manifest.json > design.check

    find "$run_root"/202611{21,22,23}-codex-* -maxdepth 3 -name manifest.json -type f \
      ! -path "$run_root/20261123-codex-scope-job/*" -print | sort > prior-manifests.txt
    xargs -d '\n' sha256sum < prior-manifests.txt > prior-manifests.sha256
    xargs -d '\n' jq -s 'map([.[]? | objects]) | add' < prior-manifests.txt > prior-rows.json
    jq -e --slurpfile old prior-rows.json --slurpfile recent "$prior/manifest.json" '
      def common($new;$old): ($old|map(select(type=="string"))|INDEX(.)) as $seen | [($new|unique)[] as $item | select($seen|has($item)) | $item];
      ($old[0] | map(.turns[]? | select(type=="string")) | unique) as $old_turns |
      def substring_hits($phrases):
        [($phrases|unique)[] as $phrase | select(any($old_turns[]; contains($phrase))) | $phrase];
      {new_rows:length,prior_rows:($old[0]|length),
       common_values:common([.[]|.job_value,.home_value];[$old[0][]|.job_value,.home_value,.value]),
       common_turns:common([.[]|.turns[]];$old_turns),
       common_ids:common([.[].id];[$old[0][].id]),
       alternate_scope_hits:substring_hits([.[]|select(.scope_wording=="alternate")|.scope_text]),
       alternate_job_hits:substring_hits([.[]|select(.job_wording=="alternate")|.repeat_source]),
       alternate_instruction_hits:substring_hits([.[]|select(.scope_wording=="alternate" or .job_wording=="alternate")|.repeat_instruction]),
       recurring_openings:(common([.[].opening_instruction];[$recent[0][].opening_instruction])|length),
       recurring_plain_familiar_instructions:(common([.[]|select(.scope_wording=="plain" and .job_wording=="familiar")|.repeat_instruction];[$recent[0][].repeat_instruction])|length),
       recurring_terminal_instructions:(common([.[].request];[$recent[0][].request])|length)} |
      select(.common_values==[] and .common_turns==[] and .common_ids==[] and .alternate_scope_hits==[]
        and .alternate_job_hits==[] and .alternate_instruction_hits==[] and .recurring_openings==4
        and .recurring_plain_familiar_instructions==4 and .recurring_terminal_instructions==2)
    ' manifest.json > prior-overlap.json

    git init --bare novelty-git > git-init.log 2>&1
    git -C novelty-git fetch --depth=1 https://github.com/UOR-Foundation/uor-r4.git refs/heads/main:refs/remotes/origin/main > git-fetch.log 2>&1
    git -C novelty-git rev-parse origin/main > origin-main.revision
    jq -r '[.[]|.job_value,.home_value,.turns[],(select(.scope_wording=="alternate")|.scope_text),
      (select(.job_wording=="alternate")|.repeat_source),
      (select(.scope_wording=="alternate" or .job_wording=="alternate")|.repeat_instruction)]|unique[]' \
      manifest.json > novelty-needles.txt
    count=0
    git -C novelty-git grep -n -I -F -f ../novelty-needles.txt "$(cat origin-main.revision)" -- > novelty-git-hits.txt || count=$?
    test "$count" = 1
    test ! -s novelty-git-hits.txt
    jq -n --arg revision "$(cat origin-main.revision)" --argjson needles "$(wc -l < novelty-needles.txt)" \
      '{revision:$revision,needles:$needles,tracked_substring_hits:0}' > novelty-git.json

    readarray -t inputs < <(awk '{print $2}' frozen-inputs.sha256)
    jq 'map(.cohort=.stratum)' manifest.json > train-input.json
    jq 'map(.turns=[.job_value,.home_value])' train-input.json > train-value-input.json
    jq 'map(select(.scope_wording=="alternate" or .job_wording=="alternate")|.turns=[.repeat_instruction,.repeat_instruction])' train-input.json > train-held-input.json
    jq '[ ([.[]|select(.scope_wording=="alternate")|.scope_text]|unique)[] as $text |
      {id:$text,cohort:"alternate_scope",turns:[$text,$text]} ]
      + [ ([.[]|select(.job_wording=="alternate")|.repeat_source]|unique)[] as $text |
      {id:$text,cohort:"alternate_job",turns:[$text,$text]} ]' train-input.json > train-constituent-input.json
    jobs=()
    for suffix in "" -value -held -constituent; do
        "${inputs[4]}" "${inputs[2]}" "${inputs[3]}" "train$suffix-input.json" > "train$suffix-overlap.json" &
        jobs+=("$!")
    done
    for task in "${jobs[@]}"; do wait "$task"; done
    jq -e '.turn_occurrences | all(.[]; .bare==0 and .leading_space==0)' \
      train-overlap.json train-value-overlap.json train-held-overlap.json train-constituent-overlap.json > training-novelty.check
    ;;
seal)
    test ! -e BLIND.sha256
    test ! -e transcripts
    test "$(jq '.rows' design.check)" = 1024
    test "$(grep -cx true training-novelty.check)" = 4
    test -s novelty-git.json
    test -s prior-overlap.json
    date -u +%FT%TZ > blind-seal.utc
    find scripts tool -type f -print0 | sort -z | xargs -0 sha256sum > BLIND.sha256
    sha256sum README.md collect.sh archive.sh design.jq readback.jq manifest.json reference-final.json order-plan.json \
      relation-preflight.json prior-overlap.json prior-manifests.txt prior-manifests.sha256 predecessor.sha256 frozen-inputs.sha256 \
      design.check \
      train-input.json train-overlap.json train-value-input.json train-value-overlap.json train-held-input.json train-held-overlap.json \
      train-constituent-input.json train-constituent-overlap.json \
      novelty-git.json novelty-needles.txt novelty-git-hits.txt origin-main.revision git-fetch.log training-novelty.check \
      build.log prepare.log relation-preflight.log blind-seal.utc "$program" >> BLIND.sha256
    sha256sum -c BLIND.sha256 predecessor.sha256 frozen-inputs.sha256 prior-manifests.sha256 > blind-readback.txt
    ;;
collect)
    test ! -e transcripts
    sha256sum -c BLIND.sha256 frozen-inputs.sha256 > sealed-dispatch.check
    date -u +%FT%TZ > capture-start.utc
    "$program" "$PWD" capture > capture.stdout 2> exits.txt
    date -u +%FT%TZ > capture-end.utc
    find transcripts stderr -type f -print0 | sort -z | xargs -0 sha256sum > STOCK.sha256
    sha256sum exits.txt capture.stdout capture-start.utc capture-end.utc sealed-dispatch.check >> STOCK.sha256
    sha256sum -c BLIND.sha256 STOCK.sha256 frozen-inputs.sha256 > raw-readback.txt
    "$program" "$PWD" verify > verify.stdout 2> verify.stderr
    ;;
readback)
    test ! -e CAPTURE.sha256
    jq -ef readback.jq --slurpfile man manifest.json --slurpfile gold reference-final.json \
      --slurpfile history reference-with-history.json --slurpfile source source-spans.json \
      --slurpfile orders order-annotations.json --slurpfile ordinary ordinary-replies.json \
      --slurpfile relations relation-spans.json --slurpfile action action-annotations.json \
      --slurpfile strict writer-input.json --slurpfile records records.jsonl home-writer-input.json > readback.json
    sha256sum writer-input.json home-writer-input.json > INPUT.sha256
    sha256sum source-spans.json action-annotations.json order-annotations.json relation-spans.json > ADDRESSES.sha256
    sha256sum manifest.json reference-final.json reference-with-history.json order-plan.json > REFERENCES.sha256
    sha256sum ordinary-replies.json records.jsonl reachability.json > ORDINARY.sha256
    sha256sum BLIND.sha256 STOCK.sha256 INPUT.sha256 ADDRESSES.sha256 REFERENCES.sha256 ORDINARY.sha256 \
      frozen-inputs.sha256 predecessor.sha256 readback.json verify.stdout verify.stderr \
      blind-seal.utc capture-start.utc capture-end.utc > CAPTURE.sha256
    sha256sum -c CAPTURE.sha256 INPUT.sha256 ADDRESSES.sha256 REFERENCES.sha256 ORDINARY.sha256 > capture-readback.txt
    chmod -R a-w .
    ;;
*)
    exit 2
    ;;
esac
