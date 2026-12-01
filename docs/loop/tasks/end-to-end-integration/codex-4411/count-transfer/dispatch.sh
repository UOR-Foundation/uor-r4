#!/usr/bin/env bash
set -euo pipefail
shopt -s inherit_errexit
umask 077
export LC_ALL=C
here=$(dirname "$(realpath "$0")")
source "$here/lib.sh"
[[ $(hostname -s) == wick && $# == 4 ]] || fail 'usage: dispatch.sh GO GO_SHA INDEPENDENT_FIT FIT_SHA'
go=$(realpath "$1"); fit=$(realpath "$3")
[[ $(sha "$go") == "$2" && $(sha "$fit") == "$4" ]]
jq -e --arg g "$gpu" --arg d "$(sha "$0")" --arg l "$(sha "$here/lib.sh")" \
    --arg p "$(sha "$here/parity.jq")" --arg s "$(sha "$here/SHEET.md")" '
    .schema=="uor-r4.4411-count-transfer-go/1" and .cohort=="transfer" and .rows==200 and .groups==50
    and .cap==32 and .gpu_uuid==$g and .source=={dispatch:$d,lib:$l,parity:$p,sheet:$s}' "$go" >/dev/null
projection_sha=$(jq -er .inputs.projection_sha256 "$go")
grep -Fx "GO SHA-256 $2" "$fit" >/dev/null
grep -Fx "SHEET SHA-256 $(jq -er .source.sheet "$go")" "$fit" >/dev/null
grep -Fx "NATIVE TRANSFER GRADE SHA-256 $(jq -er .inputs.native_grade_sha256 "$go")" "$fit" >/dev/null
grep -Fx "PROJECTION SHA-256 $projection_sha" "$fit" >/dev/null
grep -Fx 'Disposition: PASS for the 4411 matched count transfer scoring.' "$fit" >/dev/null
native=$(jq -er .inputs.native_run "$go")
count=$(jq -er .inputs.count_run "$go")
out=$(jq -er .run_root "$go")
fresh "$out" run
[[ $(dirname "$out") == "$(dirname "$here")" ]]
verified=$(inputs "$native" "$count")
jq -e --argjson actual "$verified" '.inputs==$actual' "$go" >/dev/null ||
    fail 'completed native or count custody differs from the approved GO'
free=$(df -PB1 "$(dirname "$out")" | awk 'END{print $4}')
[[ $free =~ ^[0-9]+$ && $free -ge 1073741824 ]] || fail 'insufficient Wick space'

# Do not wait on, or interrupt, the native or count owners.
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9 || fail 'Wick GPU lock is held'
export CUDA_VISIBLE_DEVICES="$gpu" CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_JIT CUDA_FORCE_PTX_JIT UOR_4406_VERIFIED_CHECKPOINT
device=$(nvidia-smi -i "$gpu" --query-gpu=uuid,name,compute_cap --format=csv,noheader,nounits)
[[ $device == "$gpu, NVIDIA GeForce RTX 4090, 8.9" ]]
running=$(nvidia-smi -i "$gpu" --query-compute-apps=pid --format=csv,noheader,nounits)
[[ -z $running ]] || fail 'Wick GPU is occupied'

mkdir "$out"
date -u +%FT%TZ > "$out/STARTED"
finish(){ rc=$?; date -u +%FT%TZ > "$out/ENDED"; printf '%s\n' "$rc" > "$out/exit-code"; }
trap finish EXIT
cp "$go" "$out/authorization.go.json"
cp "$fit" "$out/authorization.fit.md"
printf '%s\n' "$device" > "$out/device.txt"
packet="$native/packet"
adapter=$(jq -er .inputs.adapter.path "$go")
replay=$(jq -er .inputs.replay.path "$go")
jq --arg train "$train_packet" --arg m "$train_packet_sha" --arg grade "$train/grade.json" '
    {schema:"uor-r4.4411-count-client-release/1",cohort:"transfer",
     adapter_sha256:.inputs.adapter.sha256,client:.inputs.client,
     packet_members_sha256:.inputs.packet_members_sha256,projection_sha256:.inputs.projection_sha256,
     deployments:.inputs.deployments,
     transfer:{train_packet:$train,train_packet_members_sha256:$m,
               train_grade:{path:$grade,sha256:.inputs.native_train_grade_sha256}}}' "$go" > "$out/ordinary.go.json"
ordinary_go="$out/ordinary.go.json"
ordinary_sha=$(sha "$ordinary_go")
"$adapter" preflight "$ordinary_go" "$ordinary_sha" "$packet" "$out/ordinary.preflight.json"
jq -e --arg p "$projection_sha" '.cohort=="transfer" and .rows_per_arm==200 and .cap==32 and
    .projection_sha256==$p' "$out/ordinary.preflight.json" >/dev/null
"$adapter" capture "$ordinary_go" "$ordinary_sha" "$packet" "$out/ordinary"

# Derive CUDA inputs only from the scored projection. Recompute each LE u16
# prefix digest and join it to the prefix hash of the already sealed native row.
jq -c '.rows[]|{id,prefix}' "$packet/projection.json" > "$out/requests.jsonl"
jq -es 'length==200 and map(.id)==[range(0;200)] and
    all(.[];.prefix|type=="array" and length>1 and length<=2016 and .[0]==0 and
        all(.[1:][];type=="number" and floor==. and .>=2 and .<4096))' \
    "$out/requests.jsonl" >/dev/null
jq -rs 'if (length!=200 or (map(.id)!=[range(0;200)])) then error("wrong native capture roster") else
    .[] | [.id,.prefix_u16le_sha256]|@tsv end' "$native/frozen/ordinary/capture.jsonl" > "$out/native-prefixes.tsv"
mkdir "$out/device"
for arm in "${count_arms[@]}"; do
    dir="$out/device/$arm"; mkdir "$dir"
    table="$count/$arm/deployed/table.bin"
    seq=0
    while IFS= read -r request; do
        id=$(jq -er '.id' <<< "$request")
        [[ $id == "$seq" ]]
        width=$(jq -er '.prefix|length' <<< "$request")
        csv=$(jq -er '.prefix|join(",")' <<< "$request")
        prefix=$(jq -er '
            def digit($i): "0123456789abcdef"[$i:$i+1];
            def byte: digit((./16)|floor)+digit(.%16);
            .prefix|map(((.%256)|byte)+(((./256)|floor)|byte))|join("")' <<< "$request" |
            xxd -r -p | sha256sum | cut -d' ' -f1)
        [[ $(sed -n "$((seq+1))p" "$out/native-prefixes.tsv") == "$id"$'\t'"$prefix" ]]
        stem=$(printf '%04d' "$id")
        /usr/bin/time -f '%e %M' -o "$dir/$stem.time" \
            "$replay" read "$table" 32 1 "$csv" > "$dir/$stem.tsv" 2> "$dir/$stem.stderr"
        [[ ! -s $dir/$stem.stderr ]]
        jq -e -n --rawfile device "$dir/$stem.tsv" \
            --slurpfile ordinary "$out/ordinary/$arm/$stem.trace.json" \
            --arg prefix "$prefix" --argjson prefix_len "$width" -f "$here/parity.jq" >/dev/null
        seq=$((seq+1))
    done < "$out/requests.jsonl"
    [[ $seq == 200 ]]
done
jq -n --arg projection "$projection_sha" --arg native "$(jq -er .inputs.native_grade_sha256 "$go")" \
    --arg ordinary "$(sha "$out/ordinary/receipt.json")" --arg r "$(sha "$replay")" '
    {schema:"uor-r4.4411-count-cuda-parity/1",cohort:"transfer",compared:600,
     projection_sha256:$projection,native_transfer_grade_sha256:$native,ordinary_receipt_sha256:$ordinary,
     cuda_replay_sha256:$r,arms:[("frozen","aligned","exchanged")|{arm:.,rows:200,all_equal:true}]}' > "$out/parity.json"
flock -u 9
"$adapter" grade "$ordinary_go" "$ordinary_sha" "$packet" "$out/ordinary" \
    "$(sha "$out/ordinary/receipt.json")" "$out/grade.json"
jq -e --arg p "$projection_sha" --arg t "$(jq -er .inputs.truth_sha256 "$go")" '
    .schema=="uor-r4.4411-count-grade/1" and .cohort=="transfer" and .cap==32 and
    .projection_sha256==$p and .truth_sha256==$t and (.arms|map(.arm))==["frozen","aligned","exchanged"]' \
    "$out/grade.json" >/dev/null
[[ $(inputs "$native" "$count" | jq -Sc .) == $(jq -Sc .inputs "$go") ]]
date -u +%FT%TZ > "$out/ENDED"
printf '0\n' > "$out/exit-code"
(
    cd "$out"
    find . -type f ! -path ./members.sha256 ! -path ./SEALED -print0 | sort -z | xargs -0 sha256sum > members.sha256
    sha256sum --strict --quiet -c members.sha256
    sha256sum members.sha256 > SEALED
)
trap - EXIT
