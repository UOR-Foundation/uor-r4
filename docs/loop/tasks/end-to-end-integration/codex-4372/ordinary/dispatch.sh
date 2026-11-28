#!/usr/bin/env bash
set -euo pipefail
umask 077

check_hash() {
  printf '%s  %s\n' "$1" "$2" | sha256sum --check --status
}

endpoint_paths() {
  local endpoint=$1
  manifest="$TRAIN_ROOT/$endpoint/cold/manifest.json"
  checkpoint="$TRAIN_ROOT/$endpoint/progress/0089/train/steps/0089/model.uorbfy03"
  case "$endpoint" in
    zero)
      manifest_pin=275321d073696f4714af442a00175790e10047b9273fa66e2bc674f8a584f84f
      checkpoint_pin=16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add
      ;;
    paired)
      manifest_pin=b52d9fe331324f2c1d2acc97fe28d1da4fd4e4d7d789ce2feb39a840e5bfbdeb
      checkpoint_pin=1aaffb4589501cc1b8a58d6a04a6c7eb40a264d73508240d73d9d1ac7c46cc2e
      ;;
    *) return 1 ;;
  esac
}

if [[ ${1:-} == --row ]]; then
  shift
  endpoint=$1
  id=$2
  condition=$3
  pin=$4
  cap=$5
  spec=$condition
  if [[ $condition == cap_* ]]; then spec=true; fi
  endpoint_paths "$endpoint"
  printf -v row '%04d' "$id"
  src="$CASES/$row"
  out="$CAPTURE/$endpoint/$row/$condition"
  mkdir -p -- "$CAPTURE/$endpoint/$row"
  mkdir -- "$out"
  args=(--butterfly-v3 "$manifest" "$manifest_pin" "$checkpoint"
    "$TOKENIZER" "$src/messages.json" "$cap" --trace "$out/trace.json")
  if [[ $condition != baseline ]]; then
    args+=(--source-action "$src/$spec.json" "$pin")
  fi
  printf '%s\0' "$CHAT" "${args[@]}" > "$out/argv.nul"
  status=0
  timeout 180 "$CHAT" "${args[@]}" > "$out/response.bytes" 2> "$out/stderr" || status=$?
  echo "$status" > "$out/status"
  if [[ ! -s $out/trace.json ]] ||
     [[ $status -ne 0 ]] && ! { [[ $status -eq 1 ]] &&
       jq -e '.stop == "invalid_bos"' "$out/trace.json" >/dev/null; }; then
    printf '%s/%s/%s exited %s\n' "$endpoint" "$row" "$condition" "$status" >&2
    exit 1
  fi
  exit
fi

export CHAT=$(realpath -- "${1:?uor-chat executable}")
chat_pin=${2:?trusted executable SHA256}
export CASES=$(realpath -- "${3:?frozen prepared cases}")
cases_pin=${4:?trusted case manifest SHA256}
export TRAIN_ROOT=$(realpath -- "${5:?archived endpoint root}")
export TOKENIZER=$(realpath -- "${6:?tokenizer}")
export CAPTURE=$(realpath -m -- "${7:?new capture directory}")
workers=${8:-6}
[[ "$workers" =~ ^[4-8]$ ]]
check_hash "$chat_pin" "$CHAT"
check_hash "$cases_pin" "$CASES/members.sha256"
(cd -- "$CASES" && sha256sum --check members.sha256 >/dev/null)
check_hash a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$TOKENIZER"
for endpoint in zero paired; do
  endpoint_paths "$endpoint"
  check_hash "$manifest_pin" "$manifest"
  check_hash "$checkpoint_pin" "$checkpoint"
done
mkdir -- "$CAPTURE"
sha256sum "$CHAT" "$CASES/members.sha256" "$TOKENIZER" > "$CAPTURE/intake.sha256"
for endpoint in zero paired; do
  endpoint_paths "$endpoint"
  sha256sum "$manifest" "$checkpoint" >> "$CAPTURE/intake.sha256"
done
jq -r '. as $row | ["zero","paired"][] as $endpoint |
  ["baseline","true","missing","mismatch","coherent_wrong"][] as $condition |
  [$endpoint, $row.id, $condition, ($row[$condition].pin // "-"), 128] | @tsv' \
  "$CASES/cases.jsonl" > "$CAPTURE/schedule.tsv"
jq -r 'select(.id == 1 or .id == 6) | . as $row |
  ($row.true.emitted_ids|length) as $n | ["zero","paired"][] as $endpoint |
  [["cap_before_release",$n-1],["cap_at_release",$n]][] |
  [$endpoint,$row.id,.[0],$row.true.pin,.[1]] | @tsv' \
  "$CASES/cases.jsonl" >> "$CAPTURE/schedule.tsv"
[[ $(wc -l < "$CAPTURE/schedule.tsv") -eq 1788 ]]
script=$(realpath -- "$0")
status=0
xargs -P "$workers" -n 5 -- bash "$script" --row < "$CAPTURE/schedule.tsv" || status=$?
echo "$status" > "$CAPTURE/status"
(cd -- "$CAPTURE" && find . -type f -print0 | sort -z | xargs -0 sha256sum) > "$CAPTURE.members.sha256"
exit "$status"
