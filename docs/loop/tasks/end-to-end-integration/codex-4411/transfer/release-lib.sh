#!/usr/bin/env bash
# Shared custody and origin checks for the conditional 4411 transfer.
runs=/mnt/plexpool/uor-r4-corpus/runs
stage="$runs/codex-4411-recurrent.zh5StPOb"
train="$stage/train-run-v1"
train_go="$stage/release-v2/GO.json"
train_go_sha=81b457d0a0473b5f404fb9e017a41dc83637e41f8c805b24af7642bb817297ba
train_fit="$stage/fit-review-v2.md"
train_fit_sha=b7d9ddb45a8f2b28075bec7fb6b9f06854a0992a9fc5a93b1ca352328a7b253c
held="$runs/codex-4411-supply.ZvBSyBP4/TRANSFER-SEALED-v1"
held_members_sha=253039d78889b72ce724dc90304c0c86f9096eda25df285bcdf0a75099bf2be9
gpu=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41
arms=(frozen write query joint exchanged)
tools=(projection truth packet_members packet_seal order sheet parent panel client chat tokenizer stock
  capture observer portable stock_scan observer_scan finite_ordinary)

fail(){ printf '%s\n' "$*" >&2; exit 1; }
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
field(){ jq -er --arg k "$2" --arg f "$3" '.pins[$k][$f]' "$1"; }
path(){ field "$go" "$1" path; }
pin(){ field "$go" "$1" sha256; }

fresh_child(){
    local key=$1 candidate
    candidate=$(realpath -m -- "$2")
    [[ $(dirname "$candidate") == "$stage" && $(basename "$candidate") =~ ^transfer-$key-[a-zA-Z0-9._-]+$ &&
       ! -e $candidate && ! -L $2 ]] || fail 'expected fresh transfer path under the registered Wick stage'
    printf '%s\n' "$candidate"
}

require_gate(){
    jq -e '.schema=="uor-r4.4411-recurrent-transfer-grade/1" and .cohort=="train" and
           .article_groups==24 and .cap==32 and .train_transfer_gate==true and
           (.joint_vs_frozen.net_complete_groups|type=="number" and .>=2) and
           (.joint_vs_exchanged.net_complete_groups|type=="number" and .>=2)' "$1" >/dev/null ||
        fail 'registered TRAIN gate did not qualify transfer'
}

verify_transfer_custody(){
    local declared
    [[ $(sha "$held/members.sha256") == "$held_members_sha" &&
       $(cat "$held/SEALED") == "$held_members_sha  members.sha256" ]] ||
        fail 'transfer custody manifest differs from the registered seal'
    declared=$(awk '$2=="./transfer.jsonl" {print $1}' "$held/members.sha256")
    [[ $declared =~ ^[0-9a-f]{64}$ && -f "$held/transfer.jsonl" && ! -L "$held/transfer.jsonl" ]] ||
        fail 'transfer member is absent or aliases another path'
    local audited
    audited=$(awk '$2=="./verified.json" {print $1}' "$held/members.sha256")
    [[ $audited =~ ^[0-9a-f]{64}$ && $(sha "$held/verified.json") == "$audited" ]] ||
        fail 'transfer verification receipt differs from its pin'
    jq -e '.train_groups==24 and .transfer_groups==50 and .transfer_replies==200 and
           .early_late_transfer==[25,25]' "$held/verified.json" >/dev/null
    printf '%s\n' "$declared"
}

verify_native_run_seal(){
    local run=$1 manifest=$2 seal_pin=$3 digest declared pattern
    local records=()
    [[ $(sha "$run/SEALED") == "$seal_pin" ]] || fail 'native run seal digest differs'
    mapfile -t records < "$run/SEALED"
    pattern='^([0-9a-f]{64})  (/[^[:cntrl:]]+)$'
    [[ ${#records[@]} == 1 && ${records[0]} =~ $pattern ]] || fail 'expected one native run seal record'
    digest=${BASH_REMATCH[1]}; declared=${BASH_REMATCH[2]}
    [[ $(realpath -e -- "$declared") == "$(realpath -e -- "$manifest")" &&
       $(sha "$manifest") == "$digest" ]] || fail 'native run seal points to the wrong member manifest'
    awk '
        {
            digest=substr($0,1,64)
            name=substr($0,69)
            if (length(digest)!=64 || digest~/[^0-9a-f]/ || substr($0,65,4)!="  ./" ||
                name=="" || name~/^\/|\/\/|(^|\/)\.\.?($|\/)/ || seen[name]++) exit 1
        }
        END { if (NR==0) exit 1 }
    ' "$manifest" || fail 'invalid or duplicate native run member destination'
}

verify_train_origin(){
    local seal_sha=$1 members="$stage/train-run-v1-members.sha256"
    local arm key checkpoint identity fit_mask
    [[ $(sha "$train_go") == "$train_go_sha" && $(sha "$train_fit") == "$train_fit_sha" ]]
    [[ -r "$train/SEALED" && -r "$train/exit-code" && -s "$train/ENDED" ]] ||
        fail 'TRAIN has no successful completed origin to qualify'
    [[ $(cat "$train/exit-code") == 0 ]] || fail 'TRAIN origin did not complete successfully'
    verify_native_run_seal "$train" "$members" "$seal_sha"
    (cd "$train"; sha256sum --strict --quiet -c "$members")
    grep -Fx "$train_go_sha  $train_go" "$train/authorization.sha256" >/dev/null
    grep -Fx "$train_fit_sha  $train_fit" "$train/authorization.sha256" >/dev/null
    for key in "${tools[@]}"; do
        [[ $(sha "$(field "$train_go" "$key" path)") == "$(field "$train_go" "$key" sha256)" ]]
    done
    require_gate "$train/grade.json"
    for arm in "${arms[@]}"; do
        if [[ $arm == frozen ]]; then
            checkpoint=$(field "$train_go" parent path)
        else
            checkpoint="$train/$arm/fit/checkpoint.bin"
        fi
        identity=$(sha "$checkpoint")
        [[ $(stat -c '%s' "$checkpoint") == 21734468 && $(cat "$train/$arm/checkpoint.sha256") == "$identity" ]]
        jq -e --arg arm "$arm" --arg cp "$identity" --argjson index "$(arm_index "$arm")" '
            .arms[$index].arm==$arm and .arms[$index].receipt.checkpoint_sha256==$cp' "$train/grade.json" >/dev/null
        jq -e --arg cp "$identity" --arg proj "$(field "$train_go" projection sha256)" '
            .rows==96 and .checkpoint_sha256==$cp and .projection_sha256==$proj and
            .stock_self_fed_cuda_matches==true' "$train/$arm/free-parity.json" >/dev/null
        jq -e --arg cp "$identity" --arg req "$(field "$train_go" probes sha256)" '
            .rows==96 and .checkpoint_sha256==$cp and .requests_sha256==$req and
            .original_id_carry_shift_match==true' "$train/$arm/recurrent-parity.json" >/dev/null
        if [[ $arm != frozen ]]; then
            fit_mask=$arm
            if [[ $arm == exchanged ]]; then fit_mask=joint; fi
            jq -e --arg cp "$identity" --arg arm "$fit_mask" --arg parent "$(field "$train_go" parent sha256)" '
                .checkpoint_sha256==$cp and .arm==$arm and .parent_sha256==$parent and .steps==768 and
                .supervised_ids==20928 and .protected_bytes_and_moments_verified==true and .finite==false
                ' "$train/$arm/fit/summary.json" >/dev/null
        fi
    done
}

arm_index(){
    case "$1" in
        frozen) echo 0;; write) echo 1;; query) echo 2;; joint) echo 3;; exchanged) echo 4;;
        *) fail 'unknown 4411 arm';;
    esac
}

verify_go_pins(){
    jq -er '.pins|to_entries[]|select(.key!="held_source")|.value.sha256+"  "+.value.path' "$go" |
        sha256sum --strict --quiet -c -
}

verify_train_bindings(){
    local key arm
    for key in "${tools[@]}"; do
        [[ $(path "$key") == "$(field "$train_go" "$key" path)" &&
           $(pin "$key") == "$(field "$train_go" "$key" sha256)" ]]
    done
    for arm in "${arms[@]}"; do
        [[ $(pin "$arm") == "$(cat "$train/$arm/checkpoint.sha256")" ]]
    done
}
