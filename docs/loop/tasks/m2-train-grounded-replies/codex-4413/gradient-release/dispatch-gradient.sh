#!/usr/bin/env bash
set -euo pipefail
umask 077
export LC_ALL=C
stage=$(dirname "$(realpath "$0")")
[[ $# == 5 && $(hostname -s) == wick ]] || { echo 'usage: dispatch-gradient.sh GO GO_SHA FIT FIT_SHA REVIEWED_MEMBERS_SHA' >&2; exit 2; }
[[ $5 =~ ^[0-9a-f]{64}$ ]]
member_line=$(sha256sum -- "$stage/members.sha256")
[[ "${member_line%% *}" == "$5" ]]
(cd "$stage" && sha256sum --strict --quiet -c members.sha256)
source "$stage/release-common.sh"
go=$(realpath -- "$1"); fit=$(realpath -- "$3")
pin "$go" "$2"; pin "$fit" "$4"
sealed "$GRAD_ROOT" "$GRAD_STAGE"; pin "$GRAD_DRIVER" "$GRAD_SHA"
jq -e --arg stage "$5" --arg dev "$GPU" --arg path "$GRAD_DRIVER" --arg bin "$GRAD_SHA" '
  .schema=="uor-r4.73-kv-gradient-finite-go/1" and .issue==73 and .scope=="synthetic-kv-gradient-wick"
  and .decision=="GO" and .gpu_uuid==$dev and .registration_members_sha256==$stage
  and .driver=={path:$path,sha256:$bin} and (.author|type=="string" and length>0) and (.issuer|type=="string" and length>0)
' "$go" >/dev/null
jq -e --arg go "$go" --arg sha "$2" --arg stage "$5" --slurpfile g "$go" '
  .schema=="uor-r4.73-kv-gradient-finite-fit/1" and .issue==73 and .scope=="synthetic-kv-gradient-wick"
  and .disposition=="PASS" and .registration_members_sha256==$stage and .go=={path:$go,sha256:$sha}
  and .driver==$g[0].driver and (.reviewer|type=="string" and length>0)
  and (.reviewer|ascii_downcase)!=($g[0].author|ascii_downcase) and (.reviewer|ascii_downcase)!=($g[0].issuer|ascii_downcase)
' "$fit" >/dev/null
out=$(jq -er .out "$go")
require_new_out "$out"
mkdir "$out"
finish(){
    local code=$?
    trap - EXIT
    printf '%s\n' "$code" > "$out/exit-code"
    (cd "$out"; find . -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum > members.sha256; sha256sum --strict --quiet -c members.sha256) || exit 70
    exit "$code"
}
trap finish EXIT
cp -- "$go" "$out/authorization.go.json"; cp -- "$fit" "$out/authorization.fit.json"
pin "$out/authorization.go.json" "$2"; pin "$out/authorization.fit.json" "$4"
printf '%s\n' "$5" > "$out/stage-members.sha256"
"$GRAD_DRIVER" host-controls > "$out/host-controls.json"
cmp -- "$out/host-controls.json" "$GRAD_ROOT/driver-host-controls.json"
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
check_gpu > "$out/device.txt"
export CUDA_VISIBLE_DEVICES="$GPU" CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
nvidia-smi -i "$GPU" --query-gpu=timestamp,power.draw,memory.used --format=csv > "$out/before-device.csv"
/usr/bin/time -f 'elapsed_seconds=%e\npeak_host_rss_kib=%M\nchild_exit=%x' -o "$out/cost.txt" \
    "$GRAD_DRIVER" synthetic-device > "$out/synthetic-device.stdout.json" 2> "$out/stderr.txt"
nvidia-smi -i "$GPU" --query-gpu=timestamp,power.draw,memory.used --format=csv > "$out/after-device.csv"
printf '0\n' > "$out/exit-code"
write_capture "$out"
