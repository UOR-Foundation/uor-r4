#!/usr/bin/env bash
# Run on Wick. One independent ordinary process per case and treatment.
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
path() { jq -er --arg k "$1" '.[$k].path' "$go"; }
call_client() {
  local arm=$1 id=$2
  local -a head=()
  if [[ $arm != frozen ]]; then
    head=(--p4-source-entry "$(jq -er --arg arm "$arm" '.heads[$arm].path' "$go")")
  fi
  if ! "$(path client)" --discrete "$(path artifact)" --tokenizer "$(path tokenizer)" \
    --messages "$out/input/$id.json" --protocol 2 --max-tokens 32 --p1-trace "${head[@]}" \
    > "$out/$arm/$id.stdout.json" 2> "$out/$arm/$id.stderr"; then
    printf 'ordinary process failed for %s %s\n' "$arm" "$id" >&2
    return 1
  fi
}
[[ $# == 2 ]] || { echo 'capture.sh GO.json EXPECTED_GO_SHA256' >&2; exit 2; }
go=$(realpath "$1")
export go
[[ $2 =~ ^[0-9a-f]{64}$ ]]
printf '%s  %s\n' "$2" "$go" | sha256sum --strict --status -c -
jq -e '
  .schema=="uor-r4.4416-ordinary-go/1" and .decision=="GO" and .lab=="codex" and
  .cap==32 and .concurrency==2 and
  (.heads|keys)==["aligned-441600","aligned-441601","exchanged-441600","exchanged-441601","zero"] and
  all(([.script,.review,.client,.artifact,.tokenizer,.blind]+[.heads[]])[];
    (.sha256|test("^[0-9a-f]{64}$")) and (.path|test("^/mnt/plexpool/uor-r4-corpus/runs/[A-Za-z0-9_./-]+$")) and
    (.path|contains("/../")|not))' "$go" >/dev/null
[[ $(realpath "$(path script)") == "$here/capture.sh" ]]
jq -r '([.script,.review,.client,.artifact,.tokenizer,.blind]+[.heads[]])[] | "\(.sha256)  \(.path)"' "$go" | sha256sum --strict --status -c -
jq -e --slurpfile go "$go" '
  .schema=="uor-r4.4416-ordinary-fit/1" and .disposition=="PASS" and
  (.reviewer|type=="string" and length>0 and .!="codex-top-session") and
  .scope==($go[0]|{script,client,artifact,tokenizer,blind,heads,cap,concurrency,out})' "$(path review)" >/dev/null
blind=$(path blind)
jq -es '
 length==12 and (map(.id)|unique|length)==12 and all(.[];
 (keys==["id","messages"]) and (.id|test("^[a-f0-9]{64}$")) and (.messages|length)==1 and
 (.messages[0]|keys)==["content","role"] and .messages[0].role=="user" and
 (.messages[0].content|type)=="string")' "$blind" >/dev/null
out=$(jq -er '.out' "$go"); export out
[[ $out =~ ^/mnt/plexpool/uor-r4-corpus/runs/codex-4416-cold-[a-zA-Z0-9]+$ ]]
mkdir -m 700 "$out"
mkdir "$out/input"
cp "$go" "$out/GO.json"
while IFS= read -r row; do
  id=$(jq -er '.id' <<<"$row")
  jq -c '.messages' <<<"$row" > "$out/input/$id.json"
done < "$blind"
for arm in frozen zero aligned-441600 exchanged-441600 aligned-441601 exchanged-441601; do
  mkdir "$out/$arm"
  mapfile -t ids < <(jq -r '.id' "$blind")
  i=0
  while ((i < ${#ids[@]})); do
    available=$(awk '/^MemAvailable:/ {print $2}' /proc/meminfo)
    [[ $available =~ ^[0-9]+$ ]]
    if ((available < 6291456)); then
      sleep 10
      continue
    fi
    call_client "$arm" "${ids[i]}" &
    first=$!
    i=$((i+1))
    second=
    if ((available >= 12582912 && i < ${#ids[@]})); then
      call_client "$arm" "${ids[i]}" &
      second=$!
      i=$((i+1))
    fi
    rc=0
    wait "$first" || rc=1
    if [[ -n $second ]]; then wait "$second" || rc=1; fi
    [[ $rc == 0 ]] || exit 1
  done
done
(cd "$out" && find . -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum > members.sha256 && sha256sum --strict --status -c members.sha256)
sha256sum "$out/members.sha256"
