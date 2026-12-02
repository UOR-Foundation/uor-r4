#!/usr/bin/env bash
set -euo pipefail

study=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$study/panel-input/predecessor-paths.sh"
client=$(realpath "${1:?sealed protocol-2 client}")
model=$(realpath "${2:?learned fold artifact}")
script=$(realpath "${3:?held two-turn script}")
observed=$(realpath "${4:?traced held two-turn transcript}")
out=$(realpath -m "${5:?new entry readback directory}")
on_wick
[[ $out == "$study"/carrier-entry-* && ! -e $out ]]
check_hash "$codec_sha" "$codec"
model_sha=$(digest "$model")
jq -e --arg model_sha "$model_sha" '.artifact_sha256==$model_sha and
    .protocol=="uor-r4.literal-role-dialogue/2" and
    .turns[1].role_action_trace.bound_instruction.origin=="learned" and
    .turns[1].role_action_trace.bound_instruction.status=="take" and
    .turns[1].role_action_trace.bound_instruction.verified_first_copy!=null' "$observed" >/dev/null
mkdir "$out"
jq -e '{schema,turns:[.turns[1]]}' "$script" > "$out/standalone.json"
jq -ne --slurpfile s "$out/standalone.json" --slurpfile r "$observed" \
    '$s[0].turns[0].user==$r[0].turns[1].user' >/dev/null
common=(--discrete "$model" --tokenizer "$codec" --protocol 2 --max-tokens 48 --question-reader-trace)
"$client" "${common[@]}" --script "$out/standalone.json" > "$out/script.json"
"$client" "${common[@]}" --say "$(jq -r '.turns[0].user' "$out/standalone.json")" > "$out/say.json"

jq -ne --slurpfile o "$observed" --slurpfile s "$out/script.json" --slurpfile p "$out/say.json" '
    def local_span($start): {start:(.start-$start),end:(.end-$start)};
    def local_copy($start): if .==null then null else
        . + {source:(.source-$start),period:(.period-$start)} end;
    def witness($ids;$r):
        $r.user_start as $start |
        $r.bound_instruction as $b |
        {origin:$b.origin,status:$b.status,scope:$b.scope,
         first_role:$b.first_role,pending:$b.pending,
         sources:[$b.binding.affirmed,$b.binding.excluded,$b.binding.referenced |
                    {bytes,tokens:(.tokens|local_span($start))}],
         original_first_copy:($b.original_first_copy|local_copy($start)),
         verified_first_copy:($b.verified_first_copy|local_copy($start)),
         released_copy:($b.released_copy|local_copy($start)),
         release_status:$b.release_status,initial_route:$b.initial_route,
         released_route:$b.released_route,stop:$r.stop,reply_ids:$ids,
         copy_steps:[$r.steps[].candidate | select(.action.kind==2 or .action.kind==4) | local_copy($start)]};
    $o[0].turns[1] as $issued |
    $s[0].turns[0] as $single |
    $p[0] as $say |
    witness($issued.reply_ids;$issued.role_action_trace) as $expected |
    witness($single.reply_ids;$single.role_action_trace) as $standalone |
    witness($say.generated_ids;$say.role_action_trace) as $plain |
    if $expected!=$standalone or $expected!=$plain or
        $o[0].artifact_sha256!=$s[0].artifact_sha256 or $o[0].artifact_sha256!=$say.artifact_sha256
    then error("ACT05 entry paths disagree on source-relative bound decisions or reply IDs")
    else {matching_ordinary_paths:3,absolute_user_starts:
        [$issued.role_action_trace.user_start,$single.role_action_trace.user_start,$say.role_action_trace.user_start],
        artifact_sha256:$o[0].artifact_sha256,relative_witness:$expected} end' > "$out/entry.json"
sha256sum "$0" "$client" "$model" "$codec" "$script" "$observed" > "$out/inputs.sha256"
(
    cd "$out"
    sha256sum entry.json inputs.sha256 say.json script.json standalone.json > entry.sha256
)
