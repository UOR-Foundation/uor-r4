#!/usr/bin/env bash
set -euo pipefail

study=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$study/panel-input/predecessor-paths.sh"
native=$(realpath "${1:?sealed native capture}")
learned=$(realpath "${2:?sealed assembled capture}")
out=$(realpath -m "${3:?new cost readback directory}")
ids=
expected=0
if [[ -n ${4:-} ]]; then
    ids=$(realpath "$4")
    expected=$(LC_ALL=C sort -u "$ids" | wc -l)
    test "$expected" -gt 0
fi
on_wick
[[ $native == "$study"/capture-* && $learned == "$study"/capture-* && $out == "$study"/carrier-costs-* && ! -e $out ]]
captures=("$native")
if [[ $learned != "$native" ]]; then captures+=("$learned"); fi
for lane in "${captures[@]}"; do
    (cd "$lane" && sha256sum --strict --quiet -c SHA256SUMS)
    sha256sum --strict --quiet -c "$lane/artifacts.sha256"
done

mkdir "$out"
for arm in native learned; do
    capture=$native
    if [[ $arm == learned ]]; then capture=$learned; fi
    metadata=(--arg arm "$arm" --rawfile dispatch "$capture/dispatch.sha256"
        --rawfile host "$capture/host.txt" --rawfile workers "$capture/workers.txt")
    jq -Rn "${metadata[@]}" '
        ($dispatch | split("\n") | map(select(length>0) | split("  "))) as $d |
        {arm:$arm,client_sha256:$d[0][0],codec_sha256:$d[1][0],
         panel_manifest_sha256:$d[3][0],host:$host,
         concurrent_workers:($workers|gsub("[[:space:]]+";"")|tonumber)}' > "$out/$arm-capture.json"

    awk -F '\t' -v arm="$arm" '$1==arm {print $2 FS $3 FS $5}' "$capture/jobs.tsv" |
        LC_ALL=C sort -u |
        while IFS=$'\t' read -r cohort fold model; do
            digest=$(awk -v model="$model" '$2==model {print $1}' "$capture/artifacts.sha256")
            bytes=$(stat -c '%s' "$model")
            test -n "$digest"
            jq -nc --arg arm "$arm" --arg cohort "$cohort" --argjson fold "$fold" \
                --arg digest "$digest" --argjson bytes "$bytes" \
                '{arm:$arm,cohort:$cohort,fold:$fold,sha256:$digest,bytes:$bytes}'
        done > "$out/$arm-artifacts.jsonl"

    awk -F '\t' -v arm="$arm" '$1==arm {print $2 FS $4}' "$capture/jobs.tsv" |
        LC_ALL=C sort -u |
        while IFS=$'\t' read -r cohort id; do
            if [[ -n $ids ]] && { [[ $cohort != dev ]] || ! rg -xqF -- "$id" "$ids"; }; then
                continue
            fi
            trace="$capture/$arm/$cohort/trace/$id"
            test "$(cat "$trace.exit")" = 0
            jq -ce --arg arm "$arm" --arg cohort "$cohort" --arg id "$id" \
                --rawfile time "$trace.time" '
                ($time|gsub("[\r\n]";"")|split("\t")|map(tonumber)) as $t |
                if .protocol!="uor-r4.literal-role-dialogue/2" or ($t|length)!=4
                then error("unexpected traced client protocol or process receipt") else
                    {arm:$arm,cohort:$cohort,id:$id,first_prompt:.turns[0].prompt_ids,
                     first_reply:.turns[0].reply_ids, requested_turns,
                     issued_turns:(.turns|length),completed_turns,
                     tokens:([.turns[].reply_ids|length]|add),
                     elapsed_s:$t[0],user_s:$t[1],system_s:$t[2],rss_kib:$t[3]}
                end' "$trace.json"
        done > "$out/$arm-processes.jsonl"
done

jq -ne --slurpfile n "$out/native-processes.jsonl" --slurpfile l "$out/learned-processes.jsonl" \
    --slurpfile na "$out/native-artifacts.jsonl" --slurpfile la "$out/learned-artifacts.jsonl" \
    --slurpfile nc "$out/native-capture.json" --slurpfile lc "$out/learned-capture.json" \
    --argjson expected "$expected" '
    def key: [.cohort,.id]|join("/");
    def rate($count;$elapsed): if $elapsed>0 then $count/$elapsed else null end;
    def summary($rows):
        ($rows|map(.elapsed_s)|add) as $elapsed |
        ($rows|map(.issued_turns)|add) as $turns |
        ($rows|map(.tokens)|add) as $tokens |
        ($rows|map(.user_s)|add) as $user |
        ($rows|map(.system_s)|add) as $system |
        {processes:($rows|length),issued_turns:$turns,tokens_including_eos:$tokens,
         requested_turns:($rows|map(.requested_turns)|add),
         completed_turns:($rows|map(.completed_turns)|add),
         startup_inclusive_process_elapsed_sum_s:$elapsed,
         process_user_sum_s:$user,process_system_sum_s:$system,
         peak_process_rss_kib:($rows|map(.rss_kib)|max),
         process_cpu_s_per_issued_turn:rate(($user+$system);$turns),
         startup_inclusive_elapsed_s_per_issued_turn:rate($elapsed;$turns),
         startup_inclusive_turns_per_wall_s:rate($turns;$elapsed),
         startup_inclusive_tokens_per_wall_s:rate($tokens;$elapsed)};
    ($nc[0]) as $native_capture | ($lc[0]) as $learned_capture |
    if $native_capture.codec_sha256!=$learned_capture.codec_sha256 or
        $native_capture.panel_manifest_sha256!=$learned_capture.panel_manifest_sha256 or
        $native_capture.host!=$learned_capture.host or
        $native_capture.concurrent_workers!=$learned_capture.concurrent_workers
    then error("cost comparison inputs do not share codec, panel, host and worker count")
    else . end |
    ($n | INDEX(key)) as $native |
    [$l[] | . as $learned | $native[key] as $match |
        if $match==null or $match.first_prompt!=$learned.first_prompt or
            $match.first_reply!=$learned.first_reply
        then error("missing same-prompt and genuine-history native process for "+$learned.id)
        else {cohort:$learned.cohort,native:$match,learned:$learned} end] as $pairs |
    if ($pairs|length)==0 or ($expected>0 and ($pairs|length)!=$expected)
    then error("paired processes differ from the registered cost sample") else . end |
    {trace_mode:"question-reader-trace",native_capture:$native_capture,learned_capture:$learned_capture,
     same_client:($native_capture.client_sha256==$learned_capture.client_sha256),
     pure_decode_tokens_per_second:null,
     cohorts:($pairs|group_by(.cohort)|map({cohort:.[0].cohort,
        native:summary(map(.native)),learned:summary(map(.learned))})),
     artifact_bytes:($na+$la|group_by([.cohort,.fold])|map(
        {cohort:.[0].cohort,fold:.[0].fold,native:(map(select(.arm=="native"))|first),
         learned:(map(select(.arm=="learned"))|first)}|
         select(.native!=null and .learned!=null)|. + {learned_minus_native:(.learned.bytes-.native.bytes)}))}
    ' > "$out/costs.json"

sha256sum "$0" "$native/SHA256SUMS" "$learned/SHA256SUMS" > "$out/inputs.sha256"
if [[ -n $ids ]]; then sha256sum "$ids" >> "$out/inputs.sha256"; fi
(
    cd "$out"
    sha256sum costs.json inputs.sha256 ./*.jsonl ./*-capture.json > costs.sha256
)
