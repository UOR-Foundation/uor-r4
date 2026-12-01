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
[[ $(auth '.schema') == uor-r4.kv-linear-ordinary-go/1 && $(auth '.decision') == GO && $(auth '.scope') == two-article-natural-train-only && $(auth '.cap') == 32 ]] ||
    fail 'readout release contract differs'
jq -e --arg go "$readgo" --arg hash "$2" --arg members "$5" --arg issuer "$(auth '.issued_by')" --arg author "$(auth '.author')" '
    .schema=="uor-r4.kv-linear-ordinary-fit/1" and .scope=="two-article-natural-train-only" and .disposition=="PASS"
    and .go=={path:$go,sha256:$hash} and .members_sha256==$members
    and ($author|length>0) and ($issuer|length>0)
    and (.reviewer | type=="string" and length>0 and ascii_downcase!=($issuer|ascii_downcase)
         and ascii_downcase!=($author|ascii_downcase))' "$readfit" >/dev/null
[[ "$(auth '.members_sha256')" == "$5" ]] || fail 'readout stage mismatch'
source "$stage/finite-origin.sh"
finite_origin "$readgo" "$base" "$stage/finite-pin.json"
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
verify="$stage/target-host/release/kv-sequential-driver"
play="$stage/target-device/release/kv-sequential-driver"
projection_tool="$base/private-kv-ordinary-replay.JKoF8ryQ/target/release/kv-ordinary-replay"
check "$projection_tool" 0b5178beb2c3cab562e0a124ab1d8521ac165feafa790995911624c805ee0da5
[[ $(auth '.binary.path') == "$play" ]]
check "$play" "$(auth '.binary.sha256')"
declare -A model_by_arm id_by_arm
for arm in "${arms[@]}"; do
    model="$parent"; id=$(jq -er '.parent.sha256' "$fit_go")
    if [[ "$arm" != frozen ]]; then
        model="$fitroot/$arm/checkpoint.bin"
        id=$(jq -er .checkpoint_sha256 "$fitroot/$arm/summary.json")
    fi
    [[ $(auth ".checkpoints[\"$arm\"].path") == "$model" && $(auth ".checkpoints[\"$arm\"].sha256") == "$id" ]]
    check "$model" "$id"
    model_by_arm[$arm]=$model
    id_by_arm[$arm]=$id
done
out=$(auth '.out')
[[ $(dirname "$out") == "$base" && ! -e "$out" ]] || fail 'expected fresh Wick result root'
check "$stage/native-pins.json" "$(auth '.native_pins_sha256')"
tool_path(){ jq -er --arg k "$1" '.[$k].path' "$stage/native-pins.json"; }
pin(){ jq -er --arg k "$1" '.[$k].sha256' "$stage/native-pins.json"; }
for name in client chat stock; do check "$(tool_path "$name")" "$(pin "$name")"; done
mkdir "$out"
finish(){
    local code=$?
    trap - EXIT
    printf '%s\n' "$code" >"$out/exit-code"
    (cd "$out" && find . -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum >members.sha256 &&
        sha256sum --strict --quiet -c members.sha256) || exit 70
    exit "$code"
}
trap finish EXIT
"$origin/target/host/release/v4-real-kv-fitter" compare "$packet" "$candidate" "$tok" "$gs" "$fs" "$binary_sha"     "${summary_args[@]}" >"$out/fit-compare.json"
cmp "$out/fit-compare.json" "$fitroot/cross-arm.json" || fail 'fit comparison differs'
jq -e -f "$stage/fit-readout-gate.jq" "$out/fit-compare.json" >"$out/fit-readout-scope.json"
cp "$readgo" "$out/authorization.go.json"; cp "$readfit" "$out/authorization.fit.json"
check "$out/authorization.go.json" "$2"; check "$out/authorization.fit.json" "$4"
"$projection_tool" projection "$packet" >"$out/projection.json"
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
    model="${model_by_arm[$arm]}"; id="${id_by_arm[$arm]}"
    export UOR_4406_VERIFIED_CHECKPOINT="$id"
    args=("$model" "$id" "$tok" "$out/projection.json" "$proj" 32)
    "$(tool_path client)" ordinary "${args[@]}" "$(tool_path chat)" "$dir/ordinary"
    ordinary="$dir/ordinary/capture.jsonl"
    "$(tool_path client)" parity "${args[@]}" "$(tool_path stock)" "$(pin stock)" "$ordinary" >"$dir/free-parity.json"
    captured=$(sha "$ordinary")
    n_boundaries=$(jq -es 'map(.state_boundaries|length)|add' "$ordinary")
    jq -e --arg model "$id" --arg proj "$proj" --arg capture "$captured" --arg stock "$(pin stock)" --argjson boundaries "$n_boundaries" '
       .rows==12 and .state_boundaries==$boundaries and .checkpoint_sha256==$model and .projection_sha256==$proj
       and .ordinary_capture_sha256==$capture and .stock_cubin_sha256==$stock
       and .stock_self_fed_cuda_matches==true' "$dir/free-parity.json" >/dev/null
    "$verify" dry-plan "$out/projection.json" "$proj" "$ordinary" "$captured" >"$dir/dry-plan.json"
    /usr/bin/time -f '%e %M' -o "$dir/playback.time" \
        "$play" device-playback "$out/projection.json" "$proj" "$ordinary" "$captured" "$model" "$id" \
        "$(tool_path stock)" "$(pin stock)" "$readgo" "$2" "$arm" >"$dir/replay.json"
    jq -e --arg id "$id" --arg arm "$arm" --arg capture "$captured" --arg proj "$proj" --arg go "$2" '
       .arm==$arm and .checkpoint_sha256==$id and .ordinary_capture_sha256==$capture
       and .projection_sha256==$proj and .go_sha256==$go and .ordinary_boundary_and_trace_match==true
       and (.rows|length==12)' "$dir/replay.json" >/dev/null
done
cmp "$out/stock-unmasked/ordinary/capture.jsonl" "$out/zero-redirection/ordinary/capture.jsonl" || fail "exact stock/null ordinary capture differs"
jq -s --slurpfile fit_scope "$out/fit-readout-scope.json" '
    {schema:"uor-r4.kv-linear-five-arm-ordinary/1", arms:.,full_native_parity_qualified:false,fit_scope:$fit_scope[0]}'  \
    "$out/frozen/replay.json" "$out/stock-unmasked/replay.json" "$out/zero-redirection/replay.json" "$out/omit-asked/replay.json" "$out/omit-rival/replay.json" >"$out/replay.json"
