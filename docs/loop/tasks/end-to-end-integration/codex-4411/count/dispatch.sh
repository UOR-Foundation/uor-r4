#!/usr/bin/env bash
set -euo pipefail
umask 077
export LC_ALL=C
script=$(dirname "$(realpath "$0")")
source "$script/release-lib.sh"
short_host
[[ $# == 4 ]] || fail 'usage: dispatch.sh GO GO_SHA INDEPENDENT_FIT FIT_SHA'
go=$(realpath "$1"); go_sha=$2; fit=$(realpath "$3"); fit_sha=$4
[[ $(sha "$go") == "$go_sha" && $(sha "$fit") == "$fit_sha" ]]
phase=$(jq -er '.phase' "$go")
case "$phase" in
    finite) decision='Disposition: PASS for the 4411 count physical synthetic qualifier.';;
    train) decision='Disposition: PASS for the 4411 count TRAIN fit and ordinary TRAIN scoring.';;
    *) fail 'unexpected release phase';;
esac
jq -e --arg gpu "$gpu" '.schema=="uor-r4.4411-count-go/1" and .gpu_uuid==$gpu' "$go" >/dev/null
[[ $(sha "$0") == "$(pin dispatch)" && $(sha "$script/release-lib.sh") == "$(pin lib)" ]]
grep -Fx "GO SHA-256 $go_sha" "$fit" >/dev/null
grep -Fx "SHEET SHA-256 $(pin sheet)" "$fit" >/dev/null
grep -Fx "$decision" "$fit" >/dev/null
out=$(owned_new "$(jq -er .run_root "$go")")
verify_go_pins
(cd "$(dirname "$(path dispatch_members)")"; sha256sum --strict --quiet -c "$(path dispatch_members)")
need=268435456
if [[ $phase == train ]]; then
    need=$((4 * 60072266299))
    [[ $(pin base) == "$base_sha" && $(pin projection) == "$projection_sha" &&
       $(pin packet_members) == "$train_members_sha" && $(pin tokenizer) == "$tokenizer_sha" ]]
    verify_seal "$(dirname "$(path packet_members)")"
    verify_seal "$(dirname "$(path previous_finite_members)")"
fi
free=$(df -PB1 "$(dirname "$out")" | awk 'END{print $4}')
[[ $free =~ ^[0-9]+$ && $free -ge $need ]] || fail 'insufficient available Wick ZFS capacity'
# Never block on the owner of the currently running native experiment.
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9 || fail 'Wick GPU lock is held'
export CUDA_VISIBLE_DEVICES="$gpu" CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
device=$(nvidia-smi -i "$gpu" --query-gpu=uuid,name,compute_cap --format=csv,noheader,nounits)
[[ $device == "$gpu, NVIDIA GeForce RTX 4090, 8.9" ]] || fail 'unexpected physical GPU'
busy=$(nvidia-smi -i "$gpu" --query-compute-apps=pid --format=csv,noheader,nounits)
[[ -z $busy ]] || fail 'Wick GPU has an active compute process'
mkdir "$out"
date -u +%FT%TZ > "$out/STARTED"
trap 'rc=$?; date -u +%FT%TZ > "$out/ENDED"; printf "%s\n" "$rc" > "$out/exit-code"' EXIT
cp "$go" "$out/authorization.go.json"
cp "$fit" "$out/authorization.fit.md"
sha256sum "$out"/authorization.{go.json,fit.md} > "$out/authorization.sha256"
printf '%s\n' "$device" > "$out/device.txt"
df -B1 "$out" > "$out/free-at-start.txt"
shard=$(path shard); merge=$(path merge); replay=$(path replay); tool=$(path tool)
time=/usr/bin/time
shard_run(){
    local rows=$1 cells=$2
    "$time" -f '%e %M' -o "$cells.time" "$shard" "$rows" "$cells" > "$cells.stdout" 2> "$cells.stderr"
}
merge_run(){
    local budget=$1 packed=$2 list=$3 cells=$4
    shift 4
    "$time" -f '%e %M' -o "$cells.time" "$merge" "$budget" "$packed" "$list" "$cells" "$@" \
        > "$cells.stdout" 2> "$cells.stderr"
}

if [[ $phase == finite ]]; then
    shard_run "$(path fixture)" "$out/single.cells"
    cmp "$(path expected)" "$out/single.cells"
    cp "$out/single.cells" "$out/second.cells"
    printf '%s\n' "$out/single.cells" "$out/second.cells" > "$out/merge.list"
    merge_run 4096 "$out/synthetic.bin" "$out/merge.list" "$out/double.cells"
    "$tool" verify-finite-double "$out/single.cells" "$out/double.cells"
    printf '%s\n' "$out/single.cells" "$out/single.cells" > "$out/duplicate.list"
    if "$merge" 4096 "$out/duplicate.bin" "$out/duplicate.list" "$out/duplicate.cells" \
        > "$out/duplicate.stdout" 2> "$out/duplicate.stderr"; then
        fail 'duplicate shard source was accepted'
    fi
    grep -F 'duplicate' "$out/duplicate.stderr" >/dev/null
    [[ ! -e $out/duplicate.bin && ! -e $out/duplicate.cells ]]
    "$merge" --finite-pack-4411 "$out/exact"
    cmp "$(path host_exact_table)" "$out/exact/table.bin"
    cmp "$(path host_exact_global)" "$out/exact/global.cells"
    "$tool" verify-finite-pack "$out/exact/global.cells" "$out/exact/table.bin"
    printf 'UORESC01' > "$out/empty.bin"
    head -c 72 /dev/zero >> "$out/empty.bin"
    deep="0,$(seq -s, 41 105)"
    for spec in 'natural|32|0,24,29' 'cap|1|0,24' 'miss|32|0,99' "deep|32|$deep"; do
        IFS='|' read -r name cap csv <<< "$spec"
        table="$out/synthetic.bin"
        if [[ $name == miss ]]; then table="$out/empty.bin"; fi
        "$replay" read "$table" "$cap" 1 "$csv" > "$out/$name.cuda.tsv"
        "$(path numeric)" read "$table" "$cap" 1 "$csv" > "$out/$name.rust.tsv"
        cmp "$out/$name.cuda.tsv" "$out/$name.rust.tsv"
    done
    grep -Fx $'stop\teos' "$out/natural.cuda.tsv" >/dev/null
    grep -Fx $'stop\tcap' "$out/cap.cuda.tsv" >/dev/null
    grep -Fx $'stop\tmiss' "$out/miss.cuda.tsv" >/dev/null
    awk -F '\t' '$1=="0" && $2==64 {ok=1} END {exit !ok}' "$out/deep.cuda.tsv"
    mkdir "$out/promotion"
    promotion="$out/promotion"
    promotion_pin(){ path "$(promotion_key "$1")"; }
    for variant in base delta wrong-delta; do
        shard_run "$(promotion_pin "$variant.rows")" "$promotion/$variant.cells"
        cmp "$(promotion_pin "$variant.cells")" "$promotion/$variant.cells"
    done
    printf '%s\n' "$promotion/base.cells" > "$promotion/base.list"
    printf '%s\n' "$promotion/base.cells" "$promotion/delta.cells" > "$promotion/combined.list"
    merge_run 4096 "$promotion/base.bin" "$promotion/base.list" "$promotion/base.global"
    merge_run 4096 "$promotion/combined.bin" "$promotion/combined.list" "$promotion/combined.global"
    cmp "$(promotion_pin base.cells)" "$promotion/base.global"
    cmp "$(promotion_pin combined.cells)" "$promotion/combined.global"
    cmp "$(promotion_pin base.bin)" "$promotion/base.bin"
    cmp "$(promotion_pin combined.bin)" "$promotion/combined.bin"
    "$tool" verify-finite-update "$promotion/base.cells" "$promotion/delta.cells" "$promotion/combined.global"
    if "$tool" verify-finite-update "$promotion/base.cells" "$promotion/wrong-delta.cells" "$promotion/combined.global" \
        > "$promotion/wrong-update.stdout" 2> "$promotion/wrong-update.stderr"; then
        fail 'same-mass wrong successor was accepted'
    fi
    grep -F 'global CUDA stream differs from the exact sorted input sum' "$promotion/wrong-update.stderr" >/dev/null
    for variant in base combined; do
        for spec in 'promote|0,70' 'tie|0,71' 'new|0,72'; do
            IFS='|' read -r witness csv <<< "$spec"
            name="$variant.$witness"
            "$replay" read "$promotion/$variant.bin" 32 1 "$csv" > "$promotion/$name.cuda.tsv"
            "$(path numeric)" read "$promotion/$variant.bin" 32 1 "$csv" > "$promotion/$name.rust.tsv"
            cmp "$(promotion_pin "$name.tsv")" "$promotion/$name.cuda.tsv"
            cmp "$promotion/$name.cuda.tsv" "$promotion/$name.rust.tsv"
        done
    done
    jq -n --arg go "$go_sha" --arg fit "$fit_sha" --arg uuid "$gpu" \
        --arg shard "$(pin shard)" --arg merge "$(pin merge)" --arg replay "$(pin replay)" \
        --arg numeric "$(pin numeric)" --arg tool "$(pin tool)" '
      {schema:"uor-r4.4411-count-finite/2",qualified:true,go_sha256:$go,fit_sha256:$fit,device_uuid:$uuid,
       shard_sha256:$shard,merge_sha256:$merge,cuda_replay_sha256:$replay,numeric_sha256:$numeric,
       tool_sha256:$tool,exact_table_bytes:21734384,distinct_shards_sum:true,same_input_refused:true,
       distinct_delta_promotes_loser:true,same_mass_wrong_successor_refused:true,new_context_and_lower_id_tie_verified:true,
       stock_cpu_cuda_traces_equal:10}' > "$out/qualification.json"
else
    for arm in crossed aligned exchanged; do
        shard_run "$(path "tape_${arm}_rows")" "$out/$arm.one-sweep.cells"
        "$tool" scale "$arm" "$(path "tape_${arm}_json")" "$out/$arm.one-sweep.cells" "$out/$arm.delta.cells"
    done
    mkdir "$out/device"
    for arm in frozen aligned exchanged; do
        dir="$out/$arm"
        mkdir "$dir"
        printf '%s\n' "$out/crossed.delta.cells" > "$dir/deltas.list"
        if [[ $arm != frozen ]]; then printf '%s\n' "$out/$arm.delta.cells" >> "$dir/deltas.list"; fi
        { path base; cat "$dir/deltas.list"; } > "$dir/merge.list"
        merge_run 21734384 "$dir/stock-table.bin" "$dir/merge.list" "$dir/merged.cells" --exact-4411
        "$tool" check-merge "$(path base)" "$dir/deltas.list" "$dir/merged.cells" "$dir/merge.json"
        "$tool" pack "$dir/merge.json" "$dir/merged.cells" "$dir/stock-table.bin" \
            "$(path tokenizer)" "$out/authorization.go.json" "$dir/deployed"
        "$tool" verify "$dir/merge.json" "$dir/merged.cells" "$out/authorization.go.json" "$dir/deployed"
        "$tool" capture-device "$replay" "$(pin replay)" "$(path projection)" "$arm" \
            "$dir/deployed/table.bin" "$(sha "$dir/deployed/table.bin")" "$out/device/$arm"
    done
    # Count artifacts and prefix-only CUDA output are now fixed. Use the authentic client adapter.
    for arm in frozen aligned exchanged; do
        dir="$out/$arm/deployed"
        jq -n --arg arm "$arm" --arg dir "$dir" --arg manifest "$(sha "$dir/manifest.json")" \
          --arg go "$go_sha" '
          {arm:$arm,directory:$dir,manifest_sha256:$manifest,training_manifest_sha256:$go}'
    done | jq -s --arg adapter "$(pin adapter)" --arg client "$(path client)" \
        --arg client_sha "$(pin client)" --arg members "$(pin packet_members)" \
        --arg projection "$(pin projection)" '
        {schema:"uor-r4.4411-count-client-release/1",cohort:"train",adapter_sha256:$adapter,
         client:{path:$client,sha256:$client_sha},packet_members_sha256:$members,
         projection_sha256:$projection,deployments:.,transfer:null}
        ' > "$out/ordinary.go.json"
    adapter=$(path adapter); ordinary_go="$out/ordinary.go.json"; ordinary_sha=$(sha "$ordinary_go")
    packet=$(dirname "$(path packet_members)")
    "$adapter" preflight "$ordinary_go" "$ordinary_sha" "$packet" "$out/ordinary.preflight.json"
    "$adapter" capture "$ordinary_go" "$ordinary_sha" "$packet" "$out/ordinary"
    "$tool" compare-device "$(path projection)" "$out/device" "$out" "$out/ordinary" "$out/parity.json"
    "$adapter" grade "$ordinary_go" "$ordinary_sha" "$packet" "$out/ordinary" \
        "$(sha "$out/ordinary/receipt.json")" "$out/grade.json"
    # The portable packet excludes raw prompts, targets, device TSV and candidate data.
    mkdir "$out/portable"
    for arm in frozen aligned exchanged; do
        mkdir "$out/portable/$arm"
        cp -a "$out/$arm/deployed" "$out/portable/$arm/deployed"
        cp "$out/$arm/merge.json" "$out/portable/$arm/merge.json"
    done
    cp "$out"/{authorization.go.json,authorization.fit.md,ordinary.go.json,parity.json} "$out/portable/"
    jq '{schema,cohort,cap,projection_sha256,aligned_vs_frozen,aligned_vs_exchanged,
         arms:[.arms[]|{arm,summary}]}' "$out/grade.json" > "$out/portable/summary.json"
    seal_members "$out/portable"
    (cd "$out"; tar -cf - portable | zstd -q -T2 -3 -o portable.tar.zst)
    zstd -tq "$out/portable.tar.zst"
    stage=$(mktemp -d "$out/restore.XXXXXXXX")
    zstd -dc "$out/portable.tar.zst" | tar -xf - -C "$stage"
    verify_seal "$stage/portable"
    diff -rq "$out/portable" "$stage/portable"
    (cd "$out"; sha256sum portable.tar.zst > portable.sha256)
fi
date -u +%FT%TZ > "$out/ENDED"
printf '0\n' > "$out/exit-code"
trap - EXIT
seal_members "$out"
