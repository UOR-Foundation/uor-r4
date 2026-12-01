#!/usr/bin/env bash
root=/mnt/plexpool/uor-r4-corpus/runs
native_stage="$root/codex-4411-recurrent.zh5StPOb"
train="$native_stage/train-run-v1"
train_packet="$native_stage/train-v1"
gpu=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41
replay_sha=accd156723b15fe600231a89035f151cf26126fb521ac82d00dc35d615770e4d
train_go_sha=81b457d0a0473b5f404fb9e017a41dc83637e41f8c805b24af7642bb817297ba
train_fit_sha=b7d9ddb45a8f2b28075bec7fb6b9f06854a0992a9fc5a93b1ca352328a7b253c
train_packet_sha=e0981a016038053231a5818f27d6ac5c3b354c470d0435fe0e43041f30b6a9a1
native_arms=(frozen write query joint exchanged)
count_arms=(frozen aligned exchanged)

fail(){ printf '%s\n' "$*" >&2; exit 1; }
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
field(){ jq -er --arg k "$2" --arg f "$3" '.pins[$k][$f]' "$1"; }
under(){
    local path=$1
    [[ $path == "$(realpath -m -- "$path")" && $path == "$root/"* && ! $path =~ [[:space:]] ]] ||
        fail 'expected an absolute canonical Wick path'
}
regular(){
    under "$1"
    [[ -f $1 && ! -L $1 ]] || fail "missing or aliased receipt: $1"
}
member(){
    local directory=$1 relative=$2 manifest=${3:-$1/members.sha256}
    local file="$directory/$relative" digest
    regular "$file"
    digest=$(sha "$file")
    awk -v name="$relative" -v digest="$digest" '
      ($2==name||$2=="./"name){++seen; if($1==digest) ++match_count}
      END{exit !(seen==1&&match_count==1)}' "$manifest" ||
        fail "completed seal does not bind $relative"
    printf '%s\n' "$digest"
}
seal(){
    local dir=$1 manifest=$2 literal=$3 actual
    regular "$manifest"; regular "$dir/SEALED"
    actual=$(sha "$manifest")
    [[ $(< "$dir/SEALED") == "$actual  $literal" ]] || fail 'member-manifest seal differs'
}
finished(){
    local dir=$1 manifest=$2 label=$3
    regular "$dir/ENDED"; regular "$dir/exit-code"
    [[ -s $dir/ENDED && $(< "$dir/exit-code") == 0 ]] || fail "$label did not complete successfully"
    if [[ $manifest == "$dir/members.sha256" ]]; then
        seal "$dir" "$manifest" members.sha256
        member "$dir" ENDED >/dev/null
        member "$dir" exit-code >/dev/null
    else
        local raw
        raw=$(sha "$manifest")
        [[ -r $dir/SEALED && ( $(< "$dir/SEALED") == "$raw  $manifest" ||
            $(< "$dir/SEALED") == "$raw  $dir/../$(basename "$manifest")" ) ]] ||
            fail 'native TRAIN member-manifest seal differs'
    fi
}
fitted_go(){
    local directory=$1 fit="$1/authorization.fit.md" decision=$2
    local go_sha
    go_sha=$(member "$directory" authorization.go.json)
    member "$directory" authorization.fit.md >/dev/null
    grep -Fx "GO SHA-256 $go_sha" "$fit" >/dev/null
    grep -Fx "$decision" "$fit" >/dev/null
    printf '%s\n' "$go_sha"
}
fresh(){
    local path=$1 kind=$2
    under "$path"
    [[ -d $(dirname "$path") && -O $(dirname "$path") &&
       $(basename "$path") =~ ^count-transfer-$kind-[a-zA-Z0-9._-]+$ &&
       ! -e $path && ! -L $path && $(findmnt -rn -o FSTYPE --target "$(dirname "$path")") == zfs ]] ||
        fail 'expected fresh owned Wick ZFS destination'
}

# No source article tape is opened. Only the output packet of an already
# authorized and scored native transfer can supply data for this release.
inputs(){
    local native=$1 count=$2 ng cg fit native_grade train_grade packet grade_path
    local native_manifest="$native/members.sha256" count_manifest="$count/members.sha256"
    local train_members="$native_stage/train-run-v1-members.sha256"
    local projection_sha truth_sha packet_sha native_capture adapter client replay arm deploy manifests
    [[ -s $train/grade.json && -s $train/SEALED && -s $train/ENDED && -f $train/exit-code ]] ||
        fail 'completed qualifying native TRAIN is required'
    finished "$train" "$train_members" 'native TRAIN'
    train_grade=$(member "$train" grade.json "$train_members")
    jq -e '.schema=="uor-r4.4411-recurrent-transfer-grade/1" and .cohort=="train" and
        .article_groups==24 and .cap==32 and .train_transfer_gate and
        .joint_vs_frozen.net_complete_groups>=2 and .joint_vs_exchanged.net_complete_groups>=2'         "$train/grade.json" >/dev/null || fail 'registered native TRAIN gate did not qualify'
    grep -Fx "$train_go_sha  $native_stage/release-v2/GO.json" "$train/authorization.sha256" >/dev/null
    grep -Fx "$train_fit_sha  $native_stage/fit-review-v2.md" "$train/authorization.sha256" >/dev/null
    sha256sum --strict --quiet -c "$train/authorization.sha256"
    [[ $(sha "$train_packet/members.sha256") == "$train_packet_sha" ]]
    seal "$train_packet" "$train_packet/members.sha256" members.sha256
    under "$native"; under "$count"
    [[ $(dirname "$native") == "$native_stage" && $(basename "$native") =~ ^transfer-run-[a-zA-Z0-9._-]+$ &&
       $(dirname "$(dirname "$count")") == "$root" && $(basename "$(dirname "$count")") =~ ^codex-4411-count-dispatch-v2\. &&
       $(basename "$count") == train-run ]] || fail 'unexpected native or count run origin'
    finished "$native" "$native_manifest" 'native transfer'
    finished "$count" "$count_manifest" 'count TRAIN'
    ng="$native/authorization.go.json"
    cg="$count/authorization.go.json"
    fitted_go "$native" 'Disposition: PASS for the 4411 ordinary transfer scoring.' >/dev/null
    fit=$(fitted_go "$count" 'Disposition: PASS for the 4411 count TRAIN fit and ordinary TRAIN scoring.')
    jq -e --arg r "$native" --arg g "$gpu" --arg t "$train_grade" '.schema=="uor-r4.4411-transfer-go/1" and
        .run_root==$r and .cohort=="transfer" and .groups==50 and .replies==200 and .cap==32 and
        .gpu==$g and .pins.train_grade.sha256==$t and .pins.train_regrade.sha256==$t' "$ng" >/dev/null
    jq -e --arg r "$count" --arg g "$gpu" --arg m "$train_packet_sha" '
        .schema=="uor-r4.4411-count-go/1" and .run_root==$r and .phase=="train" and .gpu_uuid==$g
        and .pins.packet_members.sha256==$m' "$cg" >/dev/null
    grep -Fx "TRAIN GRADE SHA-256 $train_grade" "$native/authorization.fit.md" >/dev/null
    native_grade=$(member "$native" grade.json)
    packet="$native/packet"
    packet_sha=$(member "$native" packet/members.sha256)
    member "$native" packet/SEALED >/dev/null
    seal "$packet" "$packet/members.sha256" members.sha256
    projection_sha=$(member "$native" packet/projection.json)
    [[ $(member "$packet" projection.json) == "$projection_sha" ]]
    truth_sha=$(member "$native" packet/truth.json)
    [[ $(member "$packet" truth.json) == "$truth_sha" ]]
    member "$native" packet/census.json >/dev/null
    jq -e --arg p "$projection_sha" --arg t "$truth_sha" --argjson arms "$(printf '%s\n' "${native_arms[@]}" | jq -R . | jq -sc .)" '
        .schema=="uor-r4.4411-recurrent-transfer-grade/1" and .cohort=="transfer" and
        .article_groups==50 and .cap==32 and .projection_sha256==$p and .truth_sha256==$t and
        (.transfer_pass|type=="boolean") and (.arms|map(.arm))==$arms' "$native/grade.json" >/dev/null
    native_capture=$(member "$native" frozen/ordinary/capture.jsonl)
    for arm in "${native_arms[@]}"; do
        member "$native" "$arm/free-parity.json" >/dev/null
        local capture_sha checkpoint
        capture_sha=$(member "$native" "$arm/ordinary/capture.jsonl")
        checkpoint=$(field "$ng" "$arm" sha256)
        jq -e --arg p "$projection_sha" --arg c "$capture_sha" --arg cp "$checkpoint" \
            --arg stock "$(field "$ng" stock sha256)" '
            .rows==200 and .projection_sha256==$p and .ordinary_capture_sha256==$c and
            .checkpoint_sha256==$cp and .stock_cubin_sha256==$stock and
            .stock_self_fed_cuda_matches' "$native/$arm/free-parity.json" >/dev/null
        jq -e --arg a "$arm" --arg c "$capture_sha" --arg cp "$checkpoint" '
            [.arms[]|select(.arm==$a and .receipt.capture_sha256==$c and .receipt.checkpoint_sha256==$cp)]
            |length==1' "$native/grade.json" >/dev/null
    done
    grade_path="$count/grade.json"
    member "$count" grade.json >/dev/null
    member "$count" parity.json >/dev/null
    member "$count" ordinary.go.json >/dev/null
    jq -e --argjson a "$(printf '%s\n' "${count_arms[@]}" | jq -R . | jq -sc .)" '
        .schema=="uor-r4.4411-count-grade/1" and .cohort=="train" and .cap==32 and
        (.arms|map(.arm))==$a' "$grade_path" >/dev/null
    jq -e '.schema=="uor-r4.4411-count-cuda-parity/1" and .compared==288 and
        (.arms|length)==3 and all(.arms[];.rows==96 and .all_equal)' "$count/parity.json" >/dev/null
    adapter=$(field "$cg" adapter path); client=$(field "$cg" client path); replay=$(field "$cg" replay path)
    for tool in "$adapter" "$client" "$replay"; do regular "$tool"; [[ -x $tool ]]; done
    [[ $(sha "$adapter") == "$(field "$cg" adapter sha256)" &&
       $(sha "$client") == "$(field "$cg" client sha256)" &&
       $(sha "$replay") == "$replay_sha" && $(field "$cg" replay sha256) == "$replay_sha" ]]
    manifests=$(
        for arm in "${count_arms[@]}"; do
            deploy="$count/$arm/deployed"
            local m table tokenizer
            m=$(member "$count" "$arm/deployed/manifest.json")
            table=$(member "$count" "$arm/deployed/table.bin")
            tokenizer=$(member "$count" "$arm/deployed/tokenizer.json")
            [[ $(stat -c %s "$deploy/table.bin") == 21734384 &&
               $(stat -c %s "$deploy/tokenizer.json") == 265393 &&
               $(stat -c %s "$deploy/manifest.json") == 358 ]]
            jq -e --arg table "$table" --arg tok "$tokenizer" --arg train "$fit" '
                .format=="UORESC01" and .table=="table.bin" and .tokenizer=="tokenizer.json" and
                .table_sha256==$table and .tokenizer_sha256==$tok and .train_manifest_sha256==$train and
                .order_limit==64 and .eos_id==1' "$deploy/manifest.json" >/dev/null
            jq -e --arg a "$arm" --arg p "$deploy" --arg s "$m" --arg t "$fit" '
                [.deployments[]|select(.arm==$a and .directory==$p and .manifest_sha256==$s and .training_manifest_sha256==$t)]
                |length==1' "$count/ordinary.go.json" >/dev/null
            jq -n --arg a "$arm" --arg p "$deploy" --arg m "$m" --arg t "$fit" '
                {arm:$a,directory:$p,manifest_sha256:$m,training_manifest_sha256:$t}'
        done | jq -s .
    )
    jq -n --arg n "$native" --arg c "$count" --arg ns "$(sha "$native/SEALED")" --arg cs "$(sha "$count/SEALED")" \
        --arg g "$native_grade" --arg tg "$train_grade" --arg cp "$native_capture" --arg p "$projection_sha" \
        --arg m "$packet_sha" --arg t "$truth_sha" --arg ad "$adapter" --arg cl "$client" --arg r "$replay" \
        --arg ah "$(sha "$adapter")" --arg ch "$(sha "$client")" --arg rh "$replay_sha" --argjson deployments "$manifests" '
        {native_run:$n,count_run:$c,native_seal_sha256:$ns,count_seal_sha256:$cs,native_grade_sha256:$g,
         native_train_grade_sha256:$tg,native_frozen_capture_sha256:$cp,projection_sha256:$p,
         packet_members_sha256:$m,truth_sha256:$t,adapter:{path:$ad,sha256:$ah},
         client:{path:$cl,sha256:$ch},replay:{path:$r,sha256:$rh},deployments:$deployments}'
}
