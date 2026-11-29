#!/usr/bin/env bash
# [codex] Collect in a fresh private directory on Wick. The GO binds every executable and input.
set -euo pipefail
umask 077
[[ $# == 3 ]] || { echo 'usage: capture-wick.sh GO_JSON GO_SHA NEW_OUTPUT' >&2; exit 2; }
go=$1
out=$3
hash(){ sha256sum "$1" | cut -d' ' -f1; }
test "$(hash "$go")" = "$2"
jq -e '.lab=="codex" and .unit==4403 and (.phase=="finite" or .phase=="measure") and (.pins|length)>0' "$go" >/dev/null
jq -r '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$go" | sha256sum --strict --quiet -c -
path(){ jq -er --arg k "$1" '.pins[$k].path' "$go"; }
test "$(hash "$0")" = "$(hash "$(path dispatch)")"
test ! -e "$out"
mkdir "$out"
date -u +%FT%TZ > "$out/STARTED"
trap 'rc=$?; date -u +%FT%TZ > "$out/ENDED"; echo "$rc" > "$out/exit-code"' EXIT
stage=$(path stage)
gpu=$(path gpu)
tokenizer=$(path tokenizer)
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41
export CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
test -z "$(nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-gpu=uuid,name,driver_version --format=csv > "$out/device.csv"
if [[ $(jq -r .phase "$go") == finite ]]; then
  "$gpu" finite > "$out/device-finite.log"
  pair=$(path pair)
  "$stage" stage-train "$pair" "$(hash "$tokenizer")" "$out/planted-train"
  "$gpu" fit "$out/planted-train" "$out/planted-reader" > "$out/planted-fit.log"
  "$stage" stage-replay "$pair" "$out/planted-reader" "$out/planted-replay"
  "$gpu" replay "$out/planted-replay" "$out/planted-tape"
  "$stage" compare "$pair" "$out/planted-reader" "$out/planted-tape" > "$out/planted.json"
  jq -e '.rows==5 and .selected==4 and .exact_entry==4 and .exact_span==4' "$out/planted.json" >/dev/null
  jq -sc '. as $r | range(0;length) as $i | .[$i] | if $i<4 then .answer=$r[(if $i%2==0 then $i+1 else $i-1 end)].answer else . end' "$pair" > "$out/planted-swapped.jsonl"
  "$stage" compare "$out/planted-swapped.jsonl" "$out/planted-reader" "$out/planted-tape" > "$out/planted-swapped.json"
  jq -e '.rows==5 and .selected==4 and .exact_entry==0 and .exact_span==0' "$out/planted-swapped.json" >/dev/null
  test "$(wc -c < "$out/planted-reader")" -eq 200
  { head -c 136 "$out/planted-reader"; dd if=/dev/zero bs=64 count=1 status=none; } > "$out/zero-end.reader"
  "$stage" stage-replay "$pair" "$out/zero-end.reader" "$out/zero-end.packet"
  "$gpu" replay "$out/zero-end.packet" "$out/zero-end.tape"
  "$stage" compare "$pair" "$out/zero-end.reader" "$out/zero-end.tape" > "$out/zero-end.json"
  jq -e '.rows==5 and .selected==4 and .exact_entry==4 and .exact_span==2' "$out/zero-end.json" >/dev/null
  head -c 12 "$out/planted-reader" > "$out/truncated.reader"
  if "$stage" stage-replay "$pair" "$out/truncated.reader" "$out/refused.packet" 2>"$out/truncated.log"; then exit 1; fi
  test ! -e "$out/refused.packet"
  jq -n --arg go_sha256 "$2" --arg pos "$(hash "$out/planted.json")" --arg neg "$(hash "$out/planted-swapped.json")" --arg raw "$(hash "$out/planted-tape")" --arg zero "$(hash "$out/zero-end.json")" '{finite_go_sha256:$go_sha256,positive_sha256:$pos,exchanged_sha256:$neg,physical_tape_sha256:$raw,zero_end_sha256:$zero,truncated_refused:true}' > "$out/finite-pass.json"
else
  finite_go=$(path finite_go)
  jq -e --arg fg "$(hash "$finite_go")" --arg pos "$(hash "$(path finite)")" --arg neg "$(hash "$(path exchanged_finite)")" --arg raw "$(hash "$(path finite_tape)")" --arg zero "$(hash "$(path zero_end)")" '.truncated_refused==true and .finite_go_sha256==$fg and .positive_sha256==$pos and .exchanged_sha256==$neg and .physical_tape_sha256==$raw and .zero_end_sha256==$zero' "$(path finite_pass)" >/dev/null
  jq -e '.rows==5 and .selected==4 and .exact_entry==4 and .exact_span==4' "$(path finite)" >/dev/null
  jq -e '.rows==5 and .selected==4 and .exact_entry==0 and .exact_span==0' "$(path exchanged_finite)" >/dev/null
  jq -en --slurpfile f "$finite_go" --slurpfile m "$go" 'all("stage","gpu","tokenizer","dispatch"; . as $k|$f[0].pins[$k].sha256==$m[0].pins[$k].sha256)' >/dev/null
  data=$(dirname "$(path fit_prompts)")
  test "$(realpath "$(path truth)")" = "$(realpath "$data/truth.jsonl")"
  test "$(realpath "$(path data_manifest)")" = "$(realpath "$data/manifest.json")"
  for split in fit development; do
    for suffix in prompts aligned exchanged; do
      test "$(realpath "$(path "${split}_${suffix}")")" = "$(realpath "$data/$split-$suffix.jsonl")"
    done
  done
  jq -r '.members|to_entries[]|.value+"  "+.key' "$(path data_manifest)" | (cd "$data" && sha256sum --strict --quiet -c -)
  for fit in aligned exchanged; do
    train=$(path "fit_$fit")
    "$stage" stage-train "$train" "$(hash "$tokenizer")" "$out/$fit.train"
    "$gpu" fit "$out/$fit.train" "$out/$fit.reader" > "$out/$fit.fit.log"
    for split in fit development; do
      # Replay always uses original wording, targets only for grading the physical tape.
      original=$(path "${split}_aligned")
      "$stage" stage-replay "$original" "$out/$fit.reader" "$out/$fit.$split.packet"
      "$gpu" replay "$out/$fit.$split.packet" "$out/$fit.$split.tape"
      "$stage" compare "$original" "$out/$fit.reader" "$out/$fit.$split.tape" "$out/$fit.$split.sites.jsonl" > "$out/$fit.$split.physical.json"
    done
  done
  for split in fit development; do
    for arm in stock matched matched_eos exchanged exchanged_eos; do
      reader=()
      case "$arm" in
        matched*) reader=("$out/aligned.reader" "$(hash "$out/aligned.reader")");;
        exchanged*) reader=("$out/exchanged.reader" "$(hash "$out/exchanged.reader")");;
      esac
      "$(path collector)" "$(path chat)" "$(path manifest)" "$(hash "$(path manifest)")" "$(path checkpoint)" "$tokenizer" "$(path "${split}_prompts")" 32 "$arm" "$out/$arm.$split.capture.jsonl" "${reader[@]}"
      if [[ "$arm" != stock ]]; then
        fit=aligned
        if [[ "$arm" == exchanged* ]]; then fit=exchanged; fi
        jq -en --slurpfile ordinary "$out/$arm.$split.capture.jsonl" --slurpfile device "$out/$fit.$split.sites.jsonl" -f "$(path join)" > "$out/$arm.$split.join.json"
      fi
    done
    cat "$out/"*."$split".capture.jsonl > "$out/$split.all.jsonl"
    "$(path grade)" grade "$(dirname "$(path ${split}_prompts)")" "$tokenizer" "$split" "$out/$split.all.jsonl" > "$out/$split.grade.json"
    jq -en --slurpfile truth "$(path truth)" --slurpfile grade "$out/$split.grade.json" --slurpfile matched "$out/aligned.$split.sites.jsonl" --slurpfile exchanged "$out/exchanged.$split.sites.jsonl" -f "$(path pairs)" > "$out/$split.pairs.json"
  done
  "$(path replay)" "$(path checkpoint)" "$(path cubin)" "$tokenizer" "$(path projection)" "$out/fit.all.jsonl" "$out/development.all.jsonl" > "$out/physical-writer.json"
fi
(cd "$out"; find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256; sha256sum --strict --quiet -c members.sha256; sha256sum members.sha256 > SEALED)
