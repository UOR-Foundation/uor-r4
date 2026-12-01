#!/usr/bin/env bash
set -euo pipefail
umask 077
export LC_ALL=C
stage=$(dirname "$(realpath "$0")")
origin=/mnt/plexpool/uor-r4-corpus/runs/private-real-kv-fitter-v2.1.FSQonpvR
members=a2713d5b00fea64365e4367ee39ebc6c3dfc1a878c3a377cf759fff78771dccc
base=/mnt/plexpool/uor-r4-corpus/runs
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
fail(){ printf '%s\n' "$*" >&2; exit 1; }
check(){ [[ -f $1 && $2 =~ ^[0-9a-f]{64}$ && $(sha "$1") == "$2" ]] || fail 'file digest differs'; }
[[ $(hostname -s) == wick && $# == 5 ]] || fail 'expected on Wick: READOUT_GO SHA READOUT_FIT SHA REVIEWED_MEMBERS_SHA'
readgo=$(realpath "$1"); readfit=$(realpath "$3")
check "$readgo" "$2"; check "$readfit" "$4"; check "$stage/members.sha256" "$5"
(cd "$stage" && sha256sum --strict --quiet -c members.sha256)
auth(){ jq -er "$1" "$readgo"; }
[[ $(auth '.schema') == uor-r4.kv-ordinary-readout-go/1 && $(auth '.decision') == GO && $(auth '.cap') == 32 ]] ||
    fail 'readout release contract differs'
jq -e --arg go "$readgo" --arg hash "$2" --arg members "$5" --arg issuer "$(auth '.issued_by')" '
    .schema=="uor-r4.kv-ordinary-readout-fit/1" and .disposition=="PASS"
    and .go=={path:$go,sha256:$hash} and .members_sha256==$members
    and (.reviewer | type=="string" and length>0 and ascii_downcase!=($issuer|ascii_downcase))' "$readfit" >/dev/null
[[ "$(auth '.members_sha256')" == "$5" ]] || fail 'readout stage mismatch'
check "$origin/members.sha256" "$members"
(cd "$origin" && sha256sum --strict --quiet -c members.sha256)
source "$origin/launch-checks.sh"
fit_go=$(auth '.fit_go.path'); gs=$(auth '.fit_go.sha256')
fit_fit=$(auth '.fit_fit.path'); fs=$(auth '.fit_fit.sha256')
verify_host "$origin" "$members" "$fit_go" "$gs" "$fit_fit" "$fs" "$origin/target/host/release/v4-real-kv-fitter"
"$origin/target/host/release/v4-real-kv-fitter" check-release "$fit_go" "$gs" "$fit_fit" "$fs"     "$origin/target/device/release/v4-real-kv-fitter" "$origin/dispatch.sh"
fitroot=$(jq -er .out "$fit_go")
[[ $(<"$fitroot/exit-code") == 0 ]] || fail 'fit origin failed'
check "$fitroot/authorization.go.json" "$gs"; check "$fitroot/authorization.fit.json" "$fs"
packet=$(dirname "$(jq -er .packet_members.path "$fit_go")")
parent=$(jq -er .parent.path "$fit_go")
tok=$(jq -er .tokenizer.path "$fit_go")
candidate=$(jq -er .candidates.path "$fit_go")
binary_sha=$(jq -er .binary.sha256 "$fit_go")
arms=(frozen stock-unmasked zero-redirection omit-asked omit-rival)
summary_args=()
for arm in "${arms[@]:1}"; do
    sum=$(auth ".summaries[\"$arm\"]")
    check "$fitroot/$arm/summary.json" "$sum"
    summary_args+=("$fitroot/$arm" "$sum")
done
verify="$stage/target/release/kv-ordinary-replay"
out=$(auth '.out')
[[ $(dirname "$out") == "$base" && ! -e "$out" ]] || fail 'expected fresh Wick result root'
check "$stage/native-pins.json" "$(auth '.native_pins_sha256')"
tool_path(){ jq -er --arg k "$1" '.[$k].path' "$stage/native-pins.json"; }
pin(){ jq -er --arg k "$1" '.[$k].sha256' "$stage/native-pins.json"; }
for name in client chat stock capture observer; do check "$(tool_path "$name")" "$(pin "$name")"; done
mkdir "$out"
trap 'code=$?; printf "%s\n" "$code" >"$out/exit-code"' EXIT
"$origin/target/host/release/v4-real-kv-fitter" compare "$packet" "$candidate" "$tok" "$gs" "$fs" "$binary_sha"     "${summary_args[@]}" >"$out/fit-compare.json"
cmp "$out/fit-compare.json" "$fitroot/cross-arm.json" || fail 'fit comparison differs'
jq -e '.stock_null_exact and .attributable_two_arm_weight_contrast' "$out/fit-compare.json" >/dev/null
cp "$readgo" "$out/authorization.go.json"; cp "$readfit" "$out/authorization.fit.json"
"$verify" projection "$packet" >"$out/projection.json"
proj=$(sha "$out/projection.json")
gpu=$(jq -er .device "$fit_go")
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
export CUDA_VISIBLE_DEVICES="$gpu" CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_JIT CUDA_FORCE_PTX_JIT
dev=$(nvidia-smi -i "$gpu" --query-gpu=uuid,name,compute_cap --format=csv,noheader,nounits)
[[ "$dev" == "$gpu, NVIDIA GeForce RTX 4090, 8.9" ]] || fail 'wrong device'
idle_compute_pids "$gpu"
for arm in "${arms[@]}"; do
    dir="$out/$arm"
    mkdir "$dir"
    model="$parent"; id=$(jq -er '.parent.sha256' "$fit_go")
    if [[ "$arm" != frozen ]]; then
        model="$fitroot/$arm/checkpoint.bin"
        id=$(jq -er .checkpoint_sha256 "$fitroot/$arm/summary.json")
    fi
    check "$model" "$id"
    export UOR_4406_VERIFIED_CHECKPOINT="$id"
    args=("$model" "$id" "$tok" "$out/projection.json" "$proj" 32)
    "$(tool_path client)" ordinary "${args[@]}" "$(tool_path chat)" "$dir/ordinary"
    ordinary="$dir/ordinary/capture.jsonl"
    "$(tool_path client)" parity "${args[@]}" "$(tool_path stock)" "$(pin stock)" "$ordinary" >"$dir/free-parity.json"
    "$verify" requests "$out/projection.json" "$proj" "$ordinary" "$(sha "$ordinary")" >"$dir/requests.jsonl"
    req_sha=$(sha "$dir/requests.jsonl")
    jq -n --arg driver "$(pin capture)" --arg cp "$id" --arg req "$req_sha" --arg stock "$(pin stock)" \
      --arg observer "$(pin observer)" --arg gpu "$gpu" \
      '{schema:"uor-r4.4409-tail-pkm-capture/1",source:"814b5012eee76def3496ff8a497fef5aa4d53c0e",driver_sha256:$driver,gpu_uuid:$gpu,requests_sha256:$req,checkpoint_sha256:$cp,stock_sha256:$stock,observer_sha256:$observer}' >"$dir/capture-go.json"
    "$(tool_path capture)" capture "$dir/capture-go.json" "$(sha "$dir/capture-go.json")" "$dir/requests.jsonl" \
      "$model" "$(tool_path stock)" "$(tool_path observer)" "$dir/device.jsonl"
    device_sha=$(sha "$dir/device.jsonl")
    "$(tool_path capture)" parity "$model" "$id" "$dir/requests.jsonl" "$req_sha" "$dir/device.jsonl" "$device_sha" >"$dir/portable.json"
    "$verify" verify "$out/projection.json" "$proj" "$ordinary" "$(sha "$ordinary")" "$dir/requests.jsonl" "$req_sha" \
      "$dir/device.jsonl" "$device_sha" "$dir/free-parity.json" "$(sha "$dir/free-parity.json")" \
      "$dir/portable.json" "$(sha "$dir/portable.json")" "$id" >"$dir/replay.json"
done
cmp "$out/stock-unmasked/ordinary/capture.jsonl" "$out/zero-redirection/ordinary/capture.jsonl" || fail "exact stock/null ordinary capture differs"
jq -s '{schema:"uor-r4.kv-five-arm-ordinary-replay/1", arms:.,full_native_parity_qualified:false}' \
    "$out/frozen/replay.json" "$out/stock-unmasked/replay.json" "$out/zero-redirection/replay.json" "$out/omit-asked/replay.json" "$out/omit-rival/replay.json" >"$out/replay.json"
