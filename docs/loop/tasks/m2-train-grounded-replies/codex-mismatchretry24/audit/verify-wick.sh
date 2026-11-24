#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed original run}")
out=$(realpath -m "${2:?new output directory}")
recipe=$(realpath "$(dirname "$0")")
mkdir "$out"
cd "$out"
mkdir derived mutants compact
check_original() {
 printf '%s  %s\n' \
  0b676766ab2d1bc98eadb505ee5a5320e10eb0346453294c39803fe6f12bdff6 "$r/grade/FIT.sha256" \
  8d608ed1832cab195a466ce91852f9c4fd77111c8502c60c3da506e7dd4858c9 "$r/grade/results/READBACK.sha256" \
  d1461f85b65e6df3e58f05697003bc5e8f6baf8da4fadf163282ca9c16dfb4aa "$r/results/raw.sha256" | sha256sum --strict --quiet -c -
 (cd "$r/grade" && sha256sum --strict --quiet -c FIT.sha256 dispatch-inputs.sha256 inherited.sha256 seals.sha256)
 (cd "$r/results" && sha256sum --strict --quiet -c inputs.sha256 raw.sha256)
 (cd "$r/grade/results" && sha256sum --strict --quiet -c READBACK.sha256)
}
check_original
cp "$r/grade"/{mismatch.jq,receipts.jq,score-wick.sh,report.jq} derived/
(cd derived && patch --batch --forward --fuzz=0 -p1 -i "$recipe/grade.patch" > ../patch.log)
sha256sum derived/* > compact/derived.sha256
id=$(jq -er 'first(.[]|select(.owed and .terminal=="stop" and .oracle_present and .attempts[1].swapped and .attempts[1].check=="mismatch")).id' "$r/grade/results/persistent-on.rows.json")
for arm in prior-clean prior-transient prior-fallback transient-on persistent-on; do
 jq -ce --arg id "$id" 'map(select(.id==$id))|select(length==1)' "$r/results/$arm.json" > "mutants/$arm.json"
done
jq -ce --arg id "$id" 'map(select(.id==$id))|select(length==1)' "$r/grade/packet.json" > mutants/packet.json
jq -ce '.[0].baseline.passes[1] |= (
 .terminal_check |= (.reread_plan |= (.copy.verb as $copy|.copy.verb=.finish.verb|.finish.verb=$copy|.order="copy_then_finish")|
 .requested="home"|.status="match") |
 .mismatch_retry |= (.check_status="match"|.verified_mismatch=false|.causes-= ["mismatch"]))' mutants/persistent-on.json > mutants/reversed-roles.json
jq -ce '.[0].baseline.passes[1] |= (del(.terminal_check,.terminal_swap) |
 .mismatch_retry |= (.check_status="unavailable"|.verified_mismatch=false|.causes-= ["mismatch"]))' mutants/persistent-on.json > mutants/erased-site.json
# Keep the apparent request and result intact, but make the copy/object locators
# cover the wrong literal or byte extent. The spelling checks must matter alone.
jq -ce '.[0].baseline.passes[1].terminal_check.reread_plan.copy.object=.[0].baseline.passes[1].terminal_check.reread_plan.copy.verb' mutants/persistent-on.json > mutants/wrong-object.json
jq -ce '.[0].baseline.passes[1].terminal_check.reread_plan.copy.verb.byte_start+=1' mutants/persistent-on.json > mutants/shifted-byte.json
score_one() {
 local program=$1 variant=$2 prefix=$3
 bash "$program" "$r" mutants/packet.json mutants/prior-clean.json mutants/prior-transient.json mutants/prior-fallback.json mutants/transient-on.json \
  "mutants/$variant.json" persistent-on "$prefix"
}
score_one "$out/derived/score-wick.sh" persistent-on mutants/actual
for variant in reversed-roles erased-site wrong-object shifted-byte; do
 score_one "$r/grade/score-wick.sh" "$variant" "mutants/$variant-original"
 if score_one "$out/derived/score-wick.sh" "$variant" "mutants/$variant-hardened" 2>"mutants/$variant.stderr"; then exit 1; fi
 if [[ $variant == erased-site ]]; then marker='missing check or expected swap at independently reached terminal row'
 else marker='checker disagrees with actual row, bounded source copy or emitted EOS'; fi
 rg -Fq -- "$marker $id" "mutants/$variant.stderr"
 jq -nc --arg variant "$variant" --arg reason "$marker" --arg id "$id" \
   '{case:$variant,id:$id,original:"accepted",hardened:"rejected",reason:$reason}'
done > compact/mutations.jsonl
(cd mutants && sha256sum persistent-on.json reversed-roles.json erased-site.json wrong-object.json shifted-byte.json) > compact/mutants.sha256
for scope in original replay; do
 if [[ $scope == original ]]; then raw="$r/results"; else
   bash "$r/analysis/replay-wick.sh" "$r" "$out/replay" > replay.log
   raw="$out/replay/results"
 fi
 dest="$out/scored-$scope"
 mkdir "$dest"
 for arm in clean-off clean-on transient-off transient-on persistent-off persistent-on; do
  bash derived/score-wick.sh "$r" "$r/grade/packet.json" "$raw/prior-clean.json" "$raw/prior-transient.json" "$raw/prior-fallback.json" \
    "$raw/transient-on.json" "$raw/$arm.json" "$arm" "$dest/$arm"
  cmp "$r/grade/results/$arm.rows.json" "$dest/$arm.rows.json"
 done
 jq -n -f derived/report.jq "$dest"/*.rows.json > "$dest/report.json"
 cmp "$r/grade/results/report.json" "$dest/report.json"
 (cd "$dest" && sha256sum *.rows.json report.json > READBACK.sha256 && sha256sum --strict --quiet -c "$r/grade/results/READBACK.sha256")
 cmp "$r/grade/results/READBACK.sha256" "$dest/READBACK.sha256"
done
check_original
cp scored-original/READBACK.sha256 compact/
jq -n --slurpfile tests compact/mutations.jsonl --arg fit "$(sha256sum "$r/grade/FIT.sha256"|cut -c1-64)" \
 --arg report "$(sha256sum scored-replay/report.json|cut -c1-64)" --arg raw "$(sha256sum "$r/results/raw.sha256"|cut -c1-64)" \
 '{review:"post-dispatch grading audit",original_fit_sha256:$fit,original_raw_manifest_sha256:$raw,identical_report_sha256:$report,
 sealed_original_verified_before_and_after:true,writer_executables_replayed:2,raw_streams_identical:9,
 arms_identical_original:6,arms_identical_replay:6,rows_per_arm:128,mutations:$tests}' > compact/audit.json
