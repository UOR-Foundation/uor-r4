#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"

run_root=/mnt/plexpool/uor-r4-corpus/runs
prior_root=$run_root/20261122-codex-role-slot
prior=$prior_root/capture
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
    sha256sum "$prior/"{CAPTURE.sha256,manifest.json,reference-final.json} \
      "$prior_root/grade/rows.jsonl" "$prior_root/writer/"{CANDIDATE.sha256,target/release/direct-retry-writer} > predecessor.sha256
    awk '$2=="target/release/direct-retry-writer" {print $1}' "$prior_root/writer/CANDIDATE.sha256" > predecessor-executable.expected
    awk '/\/target\/release\/direct-retry-writer$/ {print $1}' predecessor.sha256 > predecessor-executable.observed
    test -s predecessor-executable.expected
    cmp predecessor-executable.expected predecessor-executable.observed
    jq -Ssc '[.[]|select(.wording=="historical_give" or .wording=="role_then_assignment")]
      |group_by([.wording,.order])|map({opening:.[0].wording,order:.[0].order,n:length,
        opener_correct:map(select(.arms.bound[0].opener_ok))|length,
        first_two_correct:map(select(.arms.bound[0].first_two))|length})' "$prior_root/grade/rows.jsonl" > predecessor-openers-wick.json
    cmp <(jq -Sc . predecessor-openers.json) predecessor-openers-wick.json
    jq -e 'length==4 and all(.[]; .n==64 and .opener_correct==64 and .first_two_correct==64)' predecessor-openers-wick.json >/dev/null
    jq -ef design.jq manifest.json > design.check

    find "$run_root"/202611{21,22}-codex-* -maxdepth 3 -name manifest.json -type f \
      ! -path "$run_root/20261122-codex-restate-pending/*" -print | sort > prior-manifests.txt
    xargs -d '\n' sha256sum < prior-manifests.txt > prior-manifests.sha256
    xargs -d '\n' jq -s 'map([.[]? | objects]) | add' < prior-manifests.txt > prior-rows.json
    jq -e --slurpfile old prior-rows.json --slurpfile recent "$prior/manifest.json" '
      def common($new;$old): ($old|map(select(type=="string"))|INDEX(.)) as $seen | [($new|unique)[] as $item | select($seen|has($item)) | $item];
      {new_rows:length,prior_rows:($old[0]|length),
       common_values:common([.[]|.job_value,.home_value];[$old[0][]|.job_value,.home_value,.value]),
       common_turns:common([.[]|.turns[]];[$old[0][]|.turns[]?]),
       common_ids:common([.[].id];[$old[0][].id]),
       common_held_repeat_instructions:common([.[]|select(.stratum=="held_transfer")|.repeat_instruction];[$old[0][].repeat_instruction]),
       recurring_openings:(common([.[].opening_instruction];[$recent[0][].opening_instruction])|length),
       recurring_repeat_instructions:(common([.[].repeat_instruction];[$recent[0][].repeat_instruction])|length),
       recurring_terminal_instructions:(common([.[].request];[$recent[0][].request])|length)} |
      select(.common_values==[] and .common_turns==[] and .common_ids==[] and .common_held_repeat_instructions==[]
        and .recurring_openings==4 and .recurring_repeat_instructions==4 and .recurring_terminal_instructions==2)
    ' manifest.json > prior-overlap.json

    git init --bare novelty-git > git-init.log 2>&1
    git -C novelty-git fetch --depth=1 https://github.com/UOR-Foundation/uor-r4.git refs/heads/main:refs/remotes/origin/main > git-fetch.log 2>&1
    git -C novelty-git rev-parse origin/main > origin-main.revision
    jq -r '[.[]|.job_value,.home_value,.turns[],(select(.stratum=="held_transfer")|.repeat_instruction)]|unique[]' \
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
    jq 'map(select(.stratum=="held_transfer")|.turns=[.repeat_instruction,.repeat_instruction])' train-input.json > train-held-input.json
    jobs=()
    for suffix in "" -value -held; do
        "${inputs[4]}" "${inputs[2]}" "${inputs[3]}" "train$suffix-input.json" > "train$suffix-overlap.json" &
        jobs+=("$!")
    done
    for task in "${jobs[@]}"; do wait "$task"; done
    jq -e '.turn_occurrences | all(.[]; .bare==0 and .leading_space==0)' \
      train-overlap.json train-value-overlap.json train-held-overlap.json > training-novelty.check
    ;;
seal)
    test ! -e BLIND.sha256
    test ! -e transcripts
    test "$(jq '.rows' design.check)" = 512
    test "$(grep -cx true training-novelty.check)" = 3
    test -s novelty-git.json
    test -s prior-overlap.json
    date -u +%FT%TZ > blind-seal.utc
    find scripts tool rejected-design -type f -print0 | sort -z | xargs -0 sha256sum > BLIND.sha256
    sha256sum collect.sh design.jq readback.jq manifest.json reference-final.json order-plan.json \
      relation-preflight.json prior-overlap.json prior-manifests.txt prior-manifests.sha256 predecessor.sha256 frozen-inputs.sha256 \
      predecessor-executable.expected predecessor-executable.observed predecessor-openers.json predecessor-openers-wick.json design.check \
      train-input.json train-overlap.json train-value-input.json train-value-overlap.json train-held-input.json train-held-overlap.json \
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
