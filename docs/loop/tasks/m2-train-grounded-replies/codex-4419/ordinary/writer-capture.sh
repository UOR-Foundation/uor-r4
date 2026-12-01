#!/usr/bin/env bash
set -euo pipefail
umask 077

runs=/mnt/plexpool/uor-r4-corpus/runs
[[ $# == 2 && "$2" =~ ^[0-9a-f]{64}$ && "$(hostname -s)" == wick ]]
go=$(realpath -e -- "$1")
[[ "$go" == "$runs"/codex-4419-ordinary-scope.*/GO.json ]]
printf '%s  %s\n' "$2" "$go" | sha256sum --strict --status -c -
jq -e '
 .schema=="uor-r4.4419-ordinary-writer-go/1" and .decision=="GO" and
 .unit=="codex-4419" and .endpoint=="wick" and (.author|type)=="string" and
 (.issued_by|type)=="string" and (.author|length)>0 and (.issued_by|length)>0' "$go" >/dev/null
scope=$(jq -er '.scope.path' "$go")
fit=$(jq -er '.fit.path' "$go")
[[ "$scope" == "${go%/*}/scope.json" && "$fit" == "${go%/*}/FIT.json" ]]
jq -r '[.scope,.fit][]| "\(.sha256)  \(.path)"' "$go" | sha256sum --strict --status -c -
jq -e --slurpfile go "$go" '
 .schema=="uor-r4.4419-ordinary-writer-fit/1" and .verdict=="FIT" and
 .scope_sha256==$go[0].scope.sha256 and (.reviewer|type)=="string" and (.reviewer|length)>0 and
 (.reviewer|ascii_downcase)!=($go[0].author|ascii_downcase) and
 (.reviewer|ascii_downcase)!=($go[0].issued_by|ascii_downcase)' "$fit" >/dev/null
path() { jq -er --arg key "$1" '.[$key].path' "$scope"; }

jq -e '
 .schema=="uor-r4.4419-ordinary-writer-scope/1" and .unit=="codex-4419" and
 .endpoint=="wick" and .rental_usd_per_hour==0 and .gpu_calls==0 and .training_updates==0 and
 .rows==16 and .expected_captures==64 and .cap==32 and .protocol==2 and .concurrency==1 and
 ([.bundles[]|[.seed,.train_arm,.serve_mode]]|sort)==
 [[441600,"exposed","masked"],[441600,"masked","exposed"],[441601,"exposed","masked"],[441601,"masked","exposed"]] and
 all(.bundles[]; (.weights_sha256|test("^[a-f0-9]{64}$"))) ' "$scope" >/dev/null
[[ "$(realpath -e "$0")" == "$(path script)" ]]
jq -r '
 ([.client,.artifact,.tokenizer,.blind,.script,.physical_fit_members,.bundle_inventory,.bundle_members,.prior_scope]+
  .bundles+[.bundles[]|{path:.parent_path,sha256:.parent_bundle_sha256}])[] | "\(.sha256)  \(.path)"' "$scope" |
  sha256sum --strict --status -c -
jq -e --slurpfile scope "$scope" '.bundles==$scope[0].bundles' "$(path bundle_inventory)" >/dev/null
jq -en --slurpfile current "$scope" --slurpfile prev "$(path prior_scope)" '
 [$current[0]|.client,.artifact,.tokenizer,.blind,.physical_fit_members]==
 [$prev[0]|.client,.artifact,.tokenizer,.blind,.physical_fit_members]' >/dev/null
jq -r '.bundles[]|[.path,.parent_path,.serve_mode,.weights_sha256]|@tsv' "$scope" |
while IFS=$'\t' read -r bundle parent serve weights; do
  [[ $(wc -c < "$bundle") == 66160 && $(wc -c < "$parent") == 66160 ]]
  cmp -s -n 72 "$parent" "$bundle"
  cmp -s -i 73 -n 66055 "$parent" "$bundle"
  mode=$(od -An -tu1 -j72 -N1 "$bundle" | xargs)
  upstream=$(od -An -tu1 -j72 -N1 "$parent" | xargs)
  [[ "$serve:$mode:$upstream" == "masked:0:1" || "$serve:$mode:$upstream" == "exposed:1:0" ]]
  cmp -s <(tail -c 32 "$bundle") <(head -c 66128 "$bundle" | openssl dgst -sha256 -binary)
  cmp -s <(tail -c 32 "$parent") <(head -c 66128 "$parent" | openssl dgst -sha256 -binary)
  [[ $(dd if="$bundle" iflag=skip_bytes,count_bytes skip=80 count=66048 status=none | sha256sum | cut -d' ' -f1) == "$weights" ]]
done
blind=$(path blind)
client=$(path client)
model=$(path artifact)
tokenizer=$(path tokenizer)
model_sha=$(jq -er .artifact.sha256 "$scope")
tokenizer_sha=$(jq -er .tokenizer.sha256 "$scope")
state_sha=368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778
jq -es 'length==16 and (map(.id)|unique|length)==16 and all(.[];
 keys==["id","messages"] and (.id|test("^[a-f0-9]{64}$")) and (.messages|length)==1 and
 (.messages[0]|keys)==["content","role"] and .messages[0].role=="user" and (.messages[0].content|type)=="string")' "$blind" >/dev/null

# A released scope can launch at most one capture at a time on this host.
exec 9>"${go%/*}/capture.lock"
flock -n 9
[[ ! -e "${go%/*}/run.path" ]]
out=$(mktemp -d "$runs/codex-4419-ordinary-capture.XXXXXXXX")
printf '%s\n' "$out" > "${go%/*}/run.path"
printf '%s\n' "$out"
cp "$go" "$out/GO.json"
cp "$scope" "$out/scope.json"
cp "$fit" "$out/FIT.json"
mkdir "$out/input"
jq -c . "$blind" | while IFS= read -r row; do
  id=$(jq -r .id <<< "$row")
  jq -c .messages <<< "$row" > "$out/input/$id.json"
done
while IFS= read -r arm; do
  seed=$(jq -er .seed <<< "$arm")
  train=$(jq -er .train_arm <<< "$arm")
  serve=$(jq -er .serve_mode <<< "$arm")
  bundle=$(jq -er .path <<< "$arm")
  metadata=$(jq -c '{seed,train_arm,serve_mode,parent_bundle_sha256,bundle_sha256:.sha256,weights_sha256}' <<< "$arm")
  dst="$out/$seed-train-$train-serve-$serve"
  mkdir "$dst"
  while IFS= read -r id; do
    "$client" --discrete "$model" --tokenizer "$tokenizer" --protocol 2 --p1-trace --max-tokens 32 \
      --messages "$out/input/$id.json" --p4-source-writer "$bundle" > "$dst/$id.stdout.json" 2> "$dst/$id.stderr"
    jq -cne --arg id "$id" --argjson m "$metadata" --slurpfile input "$out/input/$id.json" \
      --arg model "$model_sha" --arg tokenizer "$tokenizer_sha" --arg state "$state_sha" \
      --slurpfile result "$dst/$id.stdout.json" '
      $result[0] as $o |
      if ($result|length)==1 and $o.protocol=="uor-r4.literal-role-dialogue/2" and
         $o.artifact_sha256==$model and $o.p4_state_sha256==$state and $o.tokenizer_sha256==$tokenizer and
         $o.p4_source_writer.sha256==$m.bundle_sha256 and $o.p4_source_writer.mode==$m.serve_mode and
         ($o.generated_ids|length)>0 and ($o.generated_ids|length)<=32 and
         ($o.stop=="eos" or $o.stop=="max_tokens")
      then $m + {id:$id,messages:$input[0],ordinary:$o}
      else error("ordinary output or attachment identity differs")
      end' >> "$out/captures.jsonl"
  done < <(jq -r .id "$blind")
done < <(jq -c '.bundles[]' "$scope")
jq -es 'length==64 and (group_by([.seed,.train_arm,.serve_mode])|length)==4 and
 (group_by(.id)|length)==16 and (group_by(.id)|all(.[];length==4))' "$out/captures.jsonl" >/dev/null
(cd "$out" && find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z |
  xargs -0 sha256sum > members.sha256 && sha256sum --strict --status -c members.sha256 && sha256sum members.sha256)
