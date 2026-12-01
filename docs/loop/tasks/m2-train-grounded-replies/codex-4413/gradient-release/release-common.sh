#!/usr/bin/env bash
ROOT=/mnt/plexpool/uor-r4-corpus/runs
GPU=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41
STOCK=35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47
OBSERVER=169e40d4b6389c89b6976701ed57c213b79119747931d31f1245eb16624df071
OMIT=c650119d7b634992d6431d5f07d966c9d55ba49c2ea1684552a5a28eb1174e04
GRAD_ROOT="$ROOT/private-kv-omission-aot.VGc3lgec"
GRAD_DRIVER="$GRAD_ROOT/driver/target/release/v4-kv-omission-qualifier"
GRAD_SHA=f62d025ed05c934b3eb8394dcab42b11caf497dca341f032e3632086c48a8c53
GRAD_STAGE=bea418c2fd34c58969aec97202a743c082354ca7188885bcbcae5f8e680590a0
SEQ_ROOT="$ROOT/private-kv-sequential-finite.gJxe4don"
SEQ_STAGE=7896617fd3e3d3e5ad5b1898003e9b34053357bf19efa2f54e3b0bde57894ba8
SEQ_DRIVER="$SEQ_ROOT/target-device/release/kv-sequential-driver"
SEQ_BINARY=e0d027f9d2ee9c2733cd2d528d35356505929a385969e7c1e7307bbf899e7be5
FITTER="$ROOT/private-real-kv-fitter-v2.1.FSQonpvR"
FITTER_STAGE=a2713d5b00fea64365e4367ee39ebc6c3dfc1a878c3a377cf759fff78771dccc
READOUT_ROOT="$ROOT/private-kv-linear-five-arm.XNGhsNm8"
SEQ_RUN="$ROOT/codex-4412-synthetic-run-efkwTvJV"
SEQ_RUN_SHA=6ec88ab7c7719cc3ddd6833c38bb0acc5e243bf5564afb7e3e14c6f3aa407c6e
SEQ_RESULT_SHA=c883ae89d6a2b577ac4a70df0edc427062c73824bd784311bde556cc41fbaa8e

hash(){ local h; h=$(sha256sum -- "$1") || return; printf '%s\n' "${h%% *}"; }
pin(){
    [[ "$2" =~ ^[0-9a-f]{64}$ && -f "$1" && "$1" == "$(realpath -- "$1")" && "$(hash "$1")" == "$2" ]]
}
sealed(){
    pin "$1/members.sha256" "$2" &&
    (cd "$1" && sha256sum --strict --quiet -c members.sha256)
}
member(){ local digest; digest=$(hash "$1/$2") || return; grep -Fxq "$digest  ./$2" "$1/members.sha256"; }
require_new_out(){ [[ "$1" == "$ROOT/"* && "$(dirname -- "$1")" == "$ROOT" && "$(realpath -m -- "$1")" == "$1" && ! -e "$1" ]]; }
check_gpu(){
    local device pids
    device=$(nvidia-smi -i "$GPU" --query-gpu=uuid,name,compute_cap --format=csv,noheader,nounits) || return
    [[ "$device" == "$GPU, NVIDIA GeForce RTX 4090, 8.9" ]] || return 1
    pids=$(nvidia-smi -i "$GPU" --query-compute-apps=pid --format=csv,noheader,nounits) || return
    [[ -z "$pids" ]] || return 1
    printf '%s\n' "$device"
}
check_gradient_stdout(){
    jq -e -s --arg gpu "$GPU" --arg stock "$STOCK" --arg obs "$OBSERVER" --arg omit "$OMIT" --arg drv "$GRAD_SHA" '
      length==1 and (.[0] |
        .schema=="uor-r4.synthetic-kv-omission-device/1" and .device==$gpu and .driver_sha256==$drv
        and .stock_cubin==$stock and .observer_cubin==$obs and .omission_cubin==$omit
        and .lane_lengths==[21,22,21,20] and .stride==24 and .source_a==[1,2,3,4]
        and .source_b==[9,10,11,12] and .decoy==[5,6,7,8] and .stock_supervised==24
        and .stock_group_words>18432 and .stock_group_words==(.stock_group_words|floor)
        and [.arms[].arm]==["null","asked","rival","explicit_synthetic_decoy"]
        and [.arms[].sink_nonzero][0]==0
        and all(.arms[1:][]; .sink_nonzero>0 and .sink_nonzero<=49152 and .sink_nonzero==(.sink_nonzero|floor))
        and all(.arms[]; .full_signed_flat_parity==true and .carry_shift_loss_count_parity==true
                         and .joint_weights_and_moments_parity==true))
    ' "$1" >/dev/null
}
write_capture(){
    local output=$1 receipt="$1/physical-capture.json"
    [[ $(cat "$output/exit-code") == 0 ]] || return 1
    pin "$GRAD_DRIVER" "$GRAD_SHA" || return
    check_gradient_stdout "$output/synthetic-device.stdout.json" || return
    local stdout_sha
    stdout_sha=$(hash "$output/synthetic-device.stdout.json") || return
    (set -o noclobber; jq -n --arg gpu "$GPU" --arg driver "$GRAD_DRIVER" --arg drv "$GRAD_SHA" \
       --arg stdout "$output/synthetic-device.stdout.json" --arg sha "$stdout_sha" '
       {schema:"uor-r4.kv-finite-physical-capture/1",scope:"real-wick-device",exit_code:0,command:"synthetic-device",device:$gpu,sm:[8,9],
        stdout:{path:$stdout,sha256:$sha},driver:{path:$driver,sha256:$drv}}' > "$receipt")
}

check_seq(){
    local result=$1 manifest_sha=$2
    local fixture=4819d50248b33d681ab60343e75cdd6add0248f5636273b86ea4e95eec6a3553
    local observer=5563858dbc7502572fc2bfa9ae8961fdb8a78bba8ca10d5f816ff5363dac0e74
    sealed "$SEQ_ROOT" "$SEQ_STAGE" && sealed "$result" "$manifest_sha" || return
    [[ "$result" == "$SEQ_RUN" && "$manifest_sha" == "$SEQ_RUN_SHA" ]] && pin "$result/result.json" "$SEQ_RESULT_SHA" || return
    local name; for name in result.json exit-code cost.txt device.txt stage-members.sha256 authorization.go.json authorization.fit.json; do member "$result" "$name" || return; done
    [[ $(cat "$result/exit-code") == 0 && $(cat "$result/stage-members.sha256") == "$SEQ_STAGE" ]] || return 1
    local seq_go seq_fit
    seq_go=$(hash "$result/authorization.go.json") || return
    seq_fit=$(hash "$result/authorization.fit.json") || return
    jq -e --arg h "$seq_go" --arg p "$result" --arg bin "$SEQ_BINARY" --arg driver "$SEQ_DRIVER"       --arg stage "$SEQ_STAGE" --slurpfile g "$result/authorization.go.json" '
       .schema=="uor-r4.kv-sequential-finite-fit/1" and .scope=="synthetic-finite-wick-device"
       and .disposition=="PASS" and .go.sha256==$h and .members_sha256==$stage and .binary=={path:$driver,sha256:$bin}
       and (.reviewer|type=="string" and length>0) and .reviewer!=$g[0].issuer and .reviewer!=$g[0].author
       and $g[0].schema=="uor-r4.kv-sequential-finite-go/1" and $g[0].issue==73 and $g[0].decision=="GO"
       and $g[0].out==$p and $g[0].binary==.binary and $g[0].members_sha256==$stage
    ' "$result/authorization.fit.json" >/dev/null || return
    [[ "$seq_fit" =~ ^[0-9a-f]{64}$ ]] || return 1
    jq -e --arg gpu "$GPU" --arg stock "$STOCK" --arg obs "$observer" --arg fixture "$fixture"       --arg path "$SEQ_DRIVER" --arg bin "$SEQ_BINARY" '
       .schema=="uor-r4.kv-sequential-finite-result/1" and .gpu_uuid==$gpu and .stock_sha256==$stock
       and .observer_sha256==$obs and .fixture_sha256==$fixture and .binary=={path:$path,sha256:$bin}
       and (.finite | .semantic_words_match and .reachable_stock_nonzero_continuation and .consumed==19
          and .stock_input_transitions==28 and .sequential_input_transitions==19
          and .warmup_carry_nonzero_words>0 and .warmup_shift_nonzero_words>0 and (.corruption_refusals|length)==4)
    ' "$result/result.json" >/dev/null
}
check_grad(){
    local result=$1 manifest_sha=$2 registration=$3
    sealed "$result" "$manifest_sha" || return
    local name; for name in synthetic-device.stdout.json physical-capture.json exit-code cost.txt device.txt stage-members.sha256 authorization.go.json authorization.fit.json; do member "$result" "$name" || return; done
    [[ $(cat "$result/exit-code") == 0 && $(cat "$result/stage-members.sha256") == "$registration" ]] || return 1
    local go_sha
    go_sha=$(hash "$result/authorization.go.json") || return
    jq -e --arg h "$go_sha" --arg p "$result" --arg reg "$registration"        --arg driver "$GRAD_DRIVER" --arg bin "$GRAD_SHA" --slurpfile g "$result/authorization.go.json" '
       .schema=="uor-r4.73-kv-gradient-finite-fit/1" and .issue==73 and .scope=="synthetic-kv-gradient-wick"
       and .disposition=="PASS" and .go.sha256==$h and .registration_members_sha256==$reg
       and .driver=={path:$driver,sha256:$bin} and (.reviewer|type=="string" and length>0)
       and (.reviewer|ascii_downcase)!=($g[0].author|ascii_downcase) and (.reviewer|ascii_downcase)!=($g[0].issuer|ascii_downcase)
       and $g[0].schema=="uor-r4.73-kv-gradient-finite-go/1" and $g[0].issue==73 and $g[0].decision=="GO"
       and $g[0].out==$p and $g[0].driver==.driver and $g[0].registration_members_sha256==$reg
    ' "$result/authorization.fit.json" >/dev/null || return
    check_gradient_stdout "$result/synthetic-device.stdout.json" || return
    local raw_sha
    raw_sha=$(hash "$result/synthetic-device.stdout.json") || return
    jq -e --arg gpu "$GPU" --arg path "$GRAD_DRIVER" --arg dh "$GRAD_SHA" --arg raw "$result/synthetic-device.stdout.json" --arg h "$raw_sha" '
       .=={schema:"uor-r4.kv-finite-physical-capture/1",scope:"real-wick-device",exit_code:0,command:"synthetic-device",device:$gpu,sm:[8,9],
          stdout:{path:$raw,sha256:$h},driver:{path:$path,sha256:$dh}}
    ' "$result/physical-capture.json" >/dev/null
}
