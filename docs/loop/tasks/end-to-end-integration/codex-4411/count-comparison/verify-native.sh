#!/usr/bin/env bash
# Authenticate native deployed bytes and the measured 4411 fit ledger.
set -euo pipefail
shopt -s inherit_errexit
umask 077

train_go_pin=81b457d0a0473b5f404fb9e017a41dc83637e41f8c805b24af7642bb817297ba
train_fit_pin=b7d9ddb45a8f2b28075bec7fb6b9f06854a0992a9fc5a93b1ca352328a7b253c
arms=(frozen write query joint exchanged)
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
fail(){ printf '%s\n' "$*" >&2; exit 1; }
path(){ jq -er --arg k "$1" '.pins[$k].path' "$go"; }
pin(){ jq -er --arg k "$1" '.pins[$k].sha256' "$go"; }

check_file(){
    local file=$1 size=$2 digest=$3 actual
    [[ -f $file && ! -L $file ]] || fail "deployed file size or type differs: $file"
    actual=$(stat -c %s -- "$file")
    [[ $actual == "$size" ]] || fail "deployed file size or type differs: $file"
    [[ $(sha "$file") == "$digest" ]] || fail "deployed file digest differs: $file"
    printf '%s\n' "$actual"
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

ready(){
    local dir="$run/$1"
    [[ -f "$dir/checkpoint.sha256" && -f "$dir/ordinary/manifest.json" &&
       -f "$dir/ordinary/capture.jsonl" && -f "$dir/free-parity.json" ]] || return 1
    [[ $1 == frozen || ( -f "$dir/fit/checkpoint.bin" && -f "$dir/fit/summary.json" &&
                         -f "$dir/fit/steps.jsonl" ) ]]
}

fit_ledger(){
    local dir=$1 tape=$2 model=$3 mask=$4 schedule
    schedule=$(jq -cs '
        map({id:.group_id, targets:([.lanes[].response_mask[]|select(.==1)]|length),
            eos:([.lanes[]|. as $l|range(0; .input_ids|length) as $i|
                   select($l.response_mask[$i]==1 and $l.input_ids[$i]==1)]|length)})
        | select(length==24 and ([.[].targets]|add)==654 and all(.[];.eos==4))
        ' "$tape")
    [[ -n $schedule ]] || fail 'registered masked tape census differs'
    jq -es --argjson schedule "$schedule" '
        length==768 and (map(.supervised_ids)|add)==20928 and
        all(to_entries[]; .key as $i |
            $schedule[(($i % 24) + (($i / 24)|floor)) % 24] as $g |
            .value.step==$i+1 and .value.group==$g.id and .value.supervised_ids==$g.targets)
        ' "$dir/fit/steps.jsonl" >/dev/null || fail 'measured fit steps differ from the registered tape order'
    jq -e --arg model "$model" --arg mask "$mask" --arg parent "$(pin parent)" '
        .arm==$mask and .finite==false and .checkpoint_sha256==$model and .parent_sha256==$parent and
        .steps==768 and .supervised_ids==20928 and .artifact_bytes==21734468 and
        .protected_bytes_and_moments_verified==true
        ' "$dir/fit/summary.json" >/dev/null || fail 'native fit summary differs from the measured ledger'
    jq -nc --arg steps "$(sha "$dir/fit/steps.jsonl")" --arg summary "$(sha "$dir/fit/summary.json")" '
        {measured_steps:768,measured_supervised_original_ids:20928,eos_events_from_pinned_masks:3072,
         steps_sha256:$steps,summary_sha256:$summary}'
}

verify_arm(){
    local arm=$1 dir="$run/$1" model ck manifest capture fitted=null tape mask model_bytes manifest_bytes i
    ck=$(cat "$dir/checkpoint.sha256")
    [[ $ck =~ ^[0-9a-f]{64}$ ]] || fail 'invalid native checkpoint digest'
    model="$dir/fit/checkpoint.bin"
    if [[ $arm == frozen ]]; then
        model=$(path parent)
        [[ $ck == "$(pin parent)" ]] || fail 'frozen checkpoint differs from the released parent'
    fi
    model_bytes=$(check_file "$model" 21734468 "$ck")
    manifest=$(sha "$dir/ordinary/manifest.json")
    manifest_bytes=$(check_file "$dir/ordinary/manifest.json" 274 "$manifest")
    jq -e --arg ck "$ck" --arg tok "$(pin tokenizer)" '
        .schema=="uor-r4.butterfly-v4-chat/1" and .checkpoint_sha256==$ck and .tokenizer_sha256==$tok and
        .dialogue_protocol==2 and .bos_id==0 and .eos_id==1 and .vocab_size==4096
        ' "$dir/ordinary/manifest.json" >/dev/null || fail 'ordinary manifest bindings differ'
    local traces=()
    for ((i=0; i<96; i++)); do traces+=("$dir/ordinary/$i.trace.json"); done
    jq -es --arg ck "$ck" --arg mf "$manifest" --arg tok "$(pin tokenizer)" '
        length==96 and all(.[];.manifest_sha256==$mf and .checkpoint_sha256==$ck and
            .tokenizer_sha256==$tok and .max_tokens==32)
        ' "${traces[@]}" >/dev/null || fail 'raw ordinary traces do not bind this deployed manifest'
    capture=$(sha "$dir/ordinary/capture.jsonl")
    jq -e --arg ck "$ck" --arg proj "$(pin projection)" --arg stock "$(pin stock)" --arg capture "$capture" '
        .rows==96 and .checkpoint_sha256==$ck and .projection_sha256==$proj and .stock_cubin_sha256==$stock and
        .ordinary_capture_sha256==$capture and .stock_self_fed_cuda_matches==true
        ' "$dir/free-parity.json" >/dev/null || fail 'native ordinary capture differs from the physical parity receipt'
    if [[ $mode == complete ]]; then
        jq -e --arg arm "$arm" --arg ck "$ck" --arg mf "$manifest" --arg raw "$capture" '
            [.arms[]|select(.arm==$arm)|.receipt]==[{checkpoint_sha256:$ck,manifest_sha256:$mf,capture_sha256:$raw}]
            ' "$run/grade.json" >/dev/null || fail 'native grade does not bind the measured package and capture'
    fi
    if [[ $arm != frozen ]]; then
        tape=aligned; mask=$arm
        if [[ $arm == exchanged ]]; then tape=exchanged; mask=joint; fi
        fitted=$(fit_ledger "$dir" "$(path "$tape")" "$ck" "$mask")
    fi
    jq -nc --arg arm "$arm" --arg ck "$ck" --arg mf "$manifest" --arg raw "$capture" \
        --arg tok "$(pin tokenizer)" --argjson fit "$fitted" --argjson model_bytes "$model_bytes" \
        --argjson manifest_bytes "$manifest_bytes" --argjson tokenizer_bytes "$tokenizer_bytes" '
        {arm:$arm,bytes:{checkpoint:$model_bytes,tokenizer:$tokenizer_bytes,manifest:$manifest_bytes,
                       total:($model_bytes+$tokenizer_bytes+$manifest_bytes)},
         checkpoint_sha256:$ck,tokenizer_sha256:$tok,manifest_sha256:$mf,ordinary_capture_sha256:$raw,fit:$fit}'
}

main(){
    mode=${1:-}
    case "$mode:$#" in
        partial:4|complete:7) ;;
        *) fail 'usage: verify-native.sh partial RUN GO FIT | complete RUN GO FIT GRADE_SHA SEALED_SHA NEW_RECEIPT';;
    esac
    run=$(realpath "$2"); go=$(realpath "$3"); fit=$(realpath "$4")
    [[ $(sha "$go") == "$train_go_pin" && $(sha "$fit") == "$train_fit_pin" ]] ||
        fail 'wrong 4411 native TRAIN GO or FIT'
    grep -Fx "$train_go_pin  $go" "$run/authorization.sha256" >/dev/null
    grep -Fx "$train_fit_pin  $fit" "$run/authorization.sha256" >/dev/null
    for key in aligned exchanged preflight trainer source_build_members; do
        [[ $(sha "$(path "$key")") == "$(pin "$key")" ]] || fail "native TRAIN input differs: $key"
    done
    sha256sum --strict --quiet -c "$(path source_build_members)"
    cmp "$run/preflight.json" "$(path preflight)"
    tokenizer_bytes=$(check_file "$(path tokenizer)" 265393 "$(pin tokenizer)")
    if [[ $mode == complete ]]; then
        [[ -s "$run/SEALED" && -f "$run/exit-code" && -f "$run/grade.json" ]] ||
            fail 'native TRAIN is unfinished; full comparison is unavailable'
        local members
        members="$(dirname "$run")/$(basename "$run")-members.sha256"
        verify_native_run_seal "$run" "$members" "$6"
        [[ $(cat "$run/exit-code") == 0 && $(sha "$run/grade.json") == "$5" ]] ||
            fail 'native run exit or grade digest differs'
        grep -Fx "$5  ./grade.json" "$members" >/dev/null || fail 'native grade is absent from the run seal'
        (cd "$run"; sha256sum --strict --quiet -c "$members")
        jq -e --arg proj "$(pin projection)" '
            .schema=="uor-r4.4411-recurrent-transfer-grade/1" and .cohort=="train" and .cap==32 and
            .article_groups==24 and .projection_sha256==$proj and
            [.arms[].arm]==["frozen","write","query","joint","exchanged"]
            ' "$run/grade.json" >/dev/null
    fi
    local statuses=() arm result
    for arm in "${arms[@]}"; do
        if ready "$arm"; then
            result=$(verify_arm "$arm")
        else
            [[ $mode == partial ]] || fail "native TRAIN is unfinished for $arm"
            result=$(jq -nc --arg arm "$arm" '{arm:$arm,status:"UNFINISHED"}')
        fi
        statuses+=("$result")
    done
    result=$(printf '%s\n' "${statuses[@]}" | jq -s --arg mode "$mode" --arg go "$train_go_pin" \
        --arg trainer "$(pin trainer)" --arg source "$(pin source_build_members)" \
        --arg grade "${5:-}" --arg seal "${6:-}" '
        {schema:"uor-r4.4411-native-deployment-exposure/1",mode:$mode,cohort:"train",complete_grade_authenticated:($mode=="complete"),
         native_train_go_sha256:$go,native_trainer_sha256:$trainer,native_source_members_sha256:$source,
         native_grade_sha256:(if $grade=="" then null else $grade end),
         native_train_seal_sha256:(if $seal=="" then null else $seal end),native_base_stage_3_sft_eos_loss_multiplier:4,
         native_4411_increment_eos_loss_multiplier:1,count_votes_per_supervised_original_id:1,arms:.}')
    if [[ $mode == partial ]]; then
        printf '%s\n' "$result"
    else
        (set -o noclobber; printf '%s\n' "$result" > "$7")
    fi
}

if [[ ${BASH_SOURCE[0]} == "$0" ]]; then main "$@"; fi
