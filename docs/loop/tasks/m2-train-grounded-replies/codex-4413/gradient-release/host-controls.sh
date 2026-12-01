#!/usr/bin/env bash
set -euo pipefail
umask 077
stage=$(dirname "$(realpath "$0")")
source "$stage/release-common.sh"
tmp=$(mktemp -d /tmp/kv-v2.1-host-only.XXXXXXXX)
trap 'rm -r -- "$tmp"' EXIT
name="$tmp/synthetic-device.stdout.json"
jq -n --arg gpu "$GPU" --arg osc "$OBSERVER" --arg sc "$STOCK" --arg omit "$OMIT" --arg drv "$GRAD_SHA" '
  {schema:"uor-r4.synthetic-kv-omission-device/1",device:$gpu,driver_sha256:$drv,stock_cubin:$sc,observer_cubin:$osc,
   omission_cubin:$omit,lane_lengths:[21,22,21,20],stride:24,source_a:[1,2,3,4],source_b:[9,10,11,12],
   decoy:[5,6,7,8],stock_supervised:24,stock_group_words:100000,
   arms:[["null",0],["asked",11],["rival",22],["explicit_synthetic_decoy",33]]|map({
       arm:.[0],sink_nonzero:.[1],full_signed_flat_parity:true,carry_shift_loss_count_parity:true,joint_weights_and_moments_parity:true})}
' > "$name"
check_gradient_stdout "$name"
for changed in '.device="other"' '.observer_cubin=.omission_cubin' '.source_b=[8,9,10,11]' '.arms[0].sink_nonzero=1'     '.arms[2].sink_nonzero=0' '.arms[2].full_signed_flat_parity=false' '.arms|=reverse'; do
    jq "$changed" "$name" > "$tmp/bad"
    if check_gradient_stdout "$tmp/bad"; then exit 1; fi
done
printf '25\n' > "$tmp/exit-code"
if write_capture "$tmp"; then exit 1; fi
test ! -e "$tmp/physical-capture.json"
printf '0\n' > "$tmp/exit-code"
write_capture "$tmp"
jq -e --arg driver "$GRAD_DRIVER" --arg drv "$GRAD_SHA" --arg sha "$(hash "$name")" --arg path "$name"   '.driver=={path:$driver,sha256:$drv} and .stdout=={path:$path,sha256:$sha}
   and .schema=="uor-r4.kv-finite-physical-capture/1" and keys==["command","device","driver","exit_code","schema","scope","sm","stdout"]'   "$tmp/physical-capture.json" >/dev/null
test "$(dirname "$tmp")" != "$ROOT"
if write_capture "$tmp" 2>/dev/null; then exit 1; fi
check_seq "$SEQ_RUN" "$SEQ_RUN_SHA"
if check_seq "$SEQ_RUN" "$SEQ_RESULT_SHA"; then exit 1; fi
printf '%s\n' 'PASS synthetic stdout and exact wrapper, seven corruptions, unsuccessful status, no overwrite; separate sealed sequential PASS verified and wrong manifest refused'
base='{"instrument_pass":true,"attributable_two_arm_weight_contrast":true,"articles":{"frozen":0,"omit-asked":1,"omit-rival":2,"stock-unmasked":1,"zero-redirection":1}}'
decision(){ jq -f "$stage/threshold.jq" | jq -er .decision; }
[[ $(decision <<< "$base") == eligible_to_propose_new_train_repeat ]]
[[ $(jq '.articles.frozen=2' <<< "$base" | decision) == descriptive_only ]]
[[ $(jq '.articles["omit-asked"]=2' <<< "$base" | decision) == descriptive_only ]]
[[ $(jq '.articles["omit-rival"]=1' <<< "$base" | decision) == descriptive_only ]]
[[ $(jq '.articles["zero-redirection"]=0' <<< "$base" | decision) == instrument_failed_stock_null ]]
[[ $(jq '.articles["stock-unmasked"]=2 | .articles["zero-redirection"]=2' <<< "$base" | decision) == stock_suffices_on_train ]]
[[ $(jq '.attributable_two_arm_weight_contrast=false' <<< "$base" | decision) == ineffective_or_aliased_treatment ]]
[[ $(jq '.instrument_pass=false' <<< "$base" | decision) == instrument_failed_or_incomplete ]]
printf '%s\n' 'PASS prospective decision controls: directional, tied/frozen, one article, stock/null mismatch, stock saturation, inert, and instrument failure'
