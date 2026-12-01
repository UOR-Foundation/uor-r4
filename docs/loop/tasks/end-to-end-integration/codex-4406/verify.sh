#!/usr/bin/env bash
# [codex] Recheck released physical captures and derive numeric-only public evidence.
set -euo pipefail
umask 077
if [[ $# != 5 ]]; then echo 'usage: verify.sh GO GO_SHA CAPTURE REBUILT_GRADER NEW_SUMMARY' >&2; exit 2; fi
go=$1
run=$3
grade=$4
dest=$5
unit=$(cd "$(dirname "$0")" && pwd)
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
pin(){ jq -er --arg k "$1" '.pins[$k].sha256' "$go"; }
path(){ jq -er --arg k "$1" '.pins[$k].path' "$go"; }
test "$(sha "$go")" = "$2"
jq -r '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$go" | sha256sum --strict --quiet -c -
(cd "$run"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c members.sha256)
test "$(cat "$run/exit-code")" = 0
mkdir "$dest"
base_words=$(jq -c '[.id,.h_coarse,.h_fine,.carry_i32le_sha256,.shift_hist_i32le_sha256]' "$run/frozen/features.jsonl" | sha256sum | cut -d' ' -f1)
for arm in frozen aligned swapped; do
 d=$run/$arm
 m=$(pin parent)
 if [[ $arm != frozen ]]; then
   m=$(sha "$d/fit/checkpoint.bin")
   test "$(jq -er '.checkpoint_sha256' "$d/weights.json")" = "$m"
   test "$(jq -er '.output_sha256' "$d/fit/summary.json")" = "$m"
   test "$(jq -er '.labels_sha256' "$d/fit/summary.json")" = "$(pin "$arm")"
   test "$(jq -er '.cubin_sha256' "$d/fit/summary.json")" = "$(pin trainer_cubin)"
   jq -s -f "$unit/sweeps.jq" "$d/fit/sweeps.jsonl" > "$dest/$arm-sweeps.json"
   jq -e '.only_readout_words_changed and .bytes==21734468' "$d/weights.json" >/dev/null
 fi
 test "$(jq -er '.checkpoint_sha256' "$d/ordinary/manifest.json")" = "$m"
 jq -e --arg m "$m" --arg q "$(pin projection)" --arg c "$(sha "$d/ordinary/capture.jsonl")" --arg cube "$(pin stock)" '.checkpoint_sha256==$m and .projection_sha256==$q and .ordinary_capture_sha256==$c and .stock_cubin_sha256==$cube and .rows==72 and .stock_self_fed_cuda_matches' "$d/parity.json" >/dev/null
 test "$(jq -c '[.id,.h_coarse,.h_fine,.carry_i32le_sha256,.shift_hist_i32le_sha256]' "$d/features.jsonl" | sha256sum | cut -d' ' -f1)" = "$base_words"
 jq -e --arg m "$m" --arg f "$(sha "$d/features.jsonl")" '.all_gpu_feature_words_state_and_winners_match and .checkpoint_sha256==$m and .feature_tape_sha256==$f and .prefixes==40 and (.teacher|length)==44' "$d/teacher.json" >/dev/null
 jq -s -e 'map(.id)==[range(72)]' "$d/ordinary/capture.jsonl" >/dev/null
done
"$grade" grade "$(dirname "$(path projection)")" 32 "$run/frozen/ordinary" "$run/aligned/ordinary" "$run/swapped/ordinary" "$dest/regraded.json"
cmp "$dest/regraded.json" "$run/grade.json"
jq -f "$unit/summary.jq" "$dest/regraded.json" > "$dest/ordinary.json"
jq -s --arg hash "$base_words" '{frozen_feature_word_and_state_sha256:$hash,teacher:[.[]|{checkpoint_sha256,physical_matches_portable:.all_gpu_feature_words_state_and_winners_match,assignments:(.teacher|group_by(.assignment)|map({assignment:.[0].assignment,positions:length,actual_elections:map(select(.rank==1))|length,positive_coarse_margin:map(select(.coarse_gap>0))|length,positive_fine_margin:map(select(.fine_gap>0))|length,eos_winners:map(select(.target==1 and .rank==1))|length}))}]}' "$run"/{frozen,aligned,swapped}/teacher.json > "$dest/teacher.json"
jq -n --slurpfile finite "$run/plant-result.json" --slurpfile a "$run/aligned/fit/summary.json" --slurpfile s "$run/swapped/fit/summary.json" --slurpfile aw "$run/aligned/weights.json" --slurpfile sw "$run/swapped/weights.json" '{planted:$finite[0],aligned:{fit:$a[0],weights:$aw[0]},swapped:{fit:$s[0],weights:$sw[0]}}' > "$dest/fit.json"
jq -s '{arms:.}' "$run"/{frozen,aligned,swapped}/parity.json > "$dest/parity.json"
