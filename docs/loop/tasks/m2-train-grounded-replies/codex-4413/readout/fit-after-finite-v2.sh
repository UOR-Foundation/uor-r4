#!/usr/bin/env bash
set -euo pipefail
umask 077
export LC_ALL=C
stage=$(dirname "$(realpath "$0")")
[[ $# == 8 && $(hostname -s) == wick ]] || {
    echo 'usage: fit-after-finite.sh CHECK|DISPATCH TRAIN_GO GO_SHA TRAIN_FIT FIT_SHA REVIEWED_CHAIN CHAIN_SHA REVIEWED_ADDENDUM_SHA' >&2
    exit 2
}
[[ "$1" == CHECK || "$1" == DISPATCH ]]
[[ $8 =~ ^[0-9a-f]{64}$ ]]
member_line=$(sha256sum -- "$stage/members.sha256")
[[ "${member_line%% *}" == "$8" ]]
(cd "$stage" && sha256sum --strict --quiet -c members.sha256)
reg=/mnt/plexpool/uor-r4-corpus/runs/private-73-real-kv-registration.p8g8TjBw
rp=95ff39930be35fb5e3fab83179c111ab73e69b737ba058ff09323af9d15bef40
reg_line=$(sha256sum -- "$reg/members.sha256")
[[ "${reg_line%% *}" == "$rp" ]]
(cd "$reg" && sha256sum --strict --quiet -c members.sha256)
source "$reg/release-common.sh"
READOUT_ROOT="$ROOT/private-kv-linear-five-arm-v2.oXAmoa8Z"
go=$(realpath -- "$2"); fit=$(realpath -- "$4"); chain=$(realpath -- "$6")
pin "$go" "$3"; pin "$fit" "$5"; pin "$chain" "$7"
jq -e --arg go "$go" --arg gh "$3" --arg fit "$fit" --arg fh "$5" --arg reg "$rp" --arg addendum "$8" --slurpfile f "$fit" '
  .schema=="uor-r4.73-real-kv-chain-review/1" and .issue==73 and .disposition=="PASS"
  and .registration_members_sha256==$reg and .addendum_members_sha256==$addendum and .train_go=={path:$go,sha256:$gh}
  and .train_fit=={path:$fit,sha256:$fh} and .reviewer==$f[0].reviewer
  and .sequential_members.path!=.gradient_members.path
' "$chain" >/dev/null
s=$(jq -er .sequential_members.path "$chain"); sh=$(jq -er .sequential_members.sha256 "$chain")
g=$(jq -er .gradient_members.path "$chain"); gh=$(jq -er .gradient_members.sha256 "$chain")
for f in "$s" "$g"; do [[ "$f" == "$ROOT/"* && "$(basename -- "$f")" == members.sha256 && "$(realpath -- "$f")" == "$f" ]]; done
sd=$(dirname -- "$s"); gd=$(dirname -- "$g")
check_seq "$sd" "$sh"
check_grad "$gd" "$gh" "$rp"
readout_members=$(jq -er .readout_members.path "$chain")
readout_manifest_sha=$(jq -er .readout_members.sha256 "$chain")
[[ "$readout_members" == "$READOUT_ROOT/members.sha256" && "$readout_manifest_sha" == 1dae1e78e482f0eaeff52e0d962711f6d71ab3391d63addbed9f44adbc71fdef ]]
sealed "$READOUT_ROOT" "$readout_manifest_sha"
[[ $(jq -er .finite.path "$go") == "$gd/physical-capture.json" &&
   $(jq -er .finite.sha256 "$go") == "$(hash "$gd/physical-capture.json")" ]]
sealed "$FITTER" "$FITTER_STAGE"
host="$FITTER/target/host/release/v4-real-kv-fitter"
bin="$FITTER/target/device/release/v4-real-kv-fitter"
pin "$host" 4f8c6761cd28f1b932d80ca0aa2e5358261d01a5b9e45e89df28a6342dbc67c5
"$host" check-release "$go" "$3" "$fit" "$5" "$bin" "$FITTER/dispatch.sh"
if [[ "$1" == CHECK ]]; then
    printf '%s\n' 'both finite captures, readout stage and all real FIT/GO pins verified; no device execution'
else
    exec "$FITTER/dispatch.sh" "$go" "$3" "$fit" "$5" "$FITTER_STAGE"
fi
