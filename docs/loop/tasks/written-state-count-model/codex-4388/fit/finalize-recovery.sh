#!/usr/bin/env bash
# Recover the completed codex-4388 fit after its relative-tokenizer copy failure.
# Preflight authenticates and audits retained state. Run may invoke only cold readers.
set -euo pipefail
umask 077
export LC_ALL=C
fail() { printf '4388 finalize: %s\n' "$*" >&2; exit 1; }
hash() { sha256sum "$1" | cut -d' ' -f1; }
pin() {
    [[ $1 =~ ^[a-f0-9]{64}$ && -f $2 && ! -L $2 && $(hash "$2") == "$1" ]] ||
        fail "hash mismatch or missing regular file: $2"
}
field() { [[ $(grep -Fxc -- "$1" "$2") == 1 ]] || fail "missing or repeated field $1 in $2"; }
validate() (
    [[ -d $1 && ! -L $1 ]] || fail "missing sealed directory: $1"
    cd "$1"
    [[ -z $(find . -mindepth 1 ! -type f -print -quit) ]] || fail "invalid sealed member: $1"
    pin "$(<SEALED)" members.sha256
    find . -mindepth 1 -type f ! -name members.sha256 ! -name SEALED | sort | cmp - <(cut -c67- members.sha256)
    sha256sum --strict --status -c members.sha256
)

mode=${1:-}
case "$mode:$#" in preflight:4|run:6) ;; *) fail 'preflight JOB_ROOT FAILED_FIT RECOVERY_ROOT | run JOB_ROOT FAILED_FIT RECOVERY_ROOT GO GO_SHA' ;; esac
job=$(realpath -e "$2")
failed=$(realpath -e "$3")
recovery=$(realpath -m "$4")
out="$job/fit-output"
[[ $failed =~ ^"$out"/\.attempt\.[A-Za-z0-9]+/fit$ && $recovery =~ ^"$job"/finalize\.[A-Za-z0-9]+$ ]] ||
    fail 'expected failed attempt and distinct private recovery under original job root'
for pathname in "$job" "$failed" "$recovery"; do
    [[ $pathname != *[[:space:]]* && $pathname != *\\* ]] || fail 'unsupported path'
done
bin="$job/portable"
source_repo="$job/source"
tasks="$source_repo/docs/loop/tasks/written-state-count-model"
driver="$tasks/codex-4388/fit/run.sh"
original_go=e2c6dd13ccf4052e4bf42e75ce816c28a3d9a305c301f9cdaf9efd128e761630
original_binding=88c7f52432a8f1e2ea619d43a1db3ea2eeb89b057f898544a0a9214d92ae72a2
build_pin=80f259306a46ffe00cc5b72fce9c59a0bf3c5c1959628070f73d70aae7ad1384
lease_pin=74ae4f78ac971fc276319bda55d862a3e04117fd02a5c257d89fdc26810a40ac
tape_pin=ea40987e4f2f26c466156952d3e2ed27b8de021d83f09eabfe12f3ed7cf28210
inventory_pin=6e3a84cd956c697089248d184e7ee3976e14dee8e57456858645751e02a18f71
tokenizer_pin=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
finite_pin=fc356403f75505902013c302bf591eeef4797b1e729ad4ae49ca2d28c668c2c4
complete_pin=ad51b85af61f174e439addebf88d279db6dd4ff039ff66f984c4b24a5d1a5850
fit="$out/fit"
finite="$job/finite-output/finite"

[[ ! -e "$fit" && ! -L "$fit" && ! -e "$out/COMPLETE" && ! -L "$out/COMPLETE" ]] || fail 'canonical fit already exists'
[[ ! -L "$out/job.lock" && ! -L "$3" && ! -L "$4" ]] || fail 'symlink lock or recovery path'
exec 8>>"$out/job.lock"
flock -n 8 || fail 'original fit still locked'
printf '1\n' | cmp - "$job/full.exit"
field "cp: cannot stat 'tokenizer.json': No such file or directory" "$job/full.log"
pin "$original_go" "$job/GO-FULL"
field "fit_binding_sha256=$original_binding" "$job/GO-FULL"
field "lease_sha256=$lease_pin" "$job/GO-FULL"
pin "$original_go" "$failed/GO"
pin "$original_binding" "$out/identity"
cmp "$out/identity" "$failed/identity"
pin "$lease_pin" "$job/lease"
cmp "$job/lease" "$failed/lease"
pin "$tape_pin" "$job/tape.json"
pin "$inventory_pin" "$job/inputs/shards.tsv"
pin "$complete_pin" "$job/inputs/COMPLETE.json"
pin "$tokenizer_pin" "$job/tokenizer.json"
[[ $(<"$finite/SEALED") == "$finite_pin" ]]
validate "$finite"
(
    cd "$bin"
    pin "$build_pin" binaries.sha256
    sha256sum --strict --status -c binaries.sha256
)
cmp "$bin/binaries.sha256" "$failed/binaries.sha256"
cmp "$bin/sources.sha256" "$failed/sources.sha256"
(
    cd "$tasks"
    awk '$2 !~ /^crates\//' "$bin/sources.sha256" | sha256sum --strict --status -c -
)
(
    cd "$source_repo"
    awk '$2 ~ /^crates\//' "$bin/sources.sha256" | sha256sum --strict --status -c -
)
pin 40d60617a01ae89cfdb5b68cca6f4a4af1bbef43aa9bf72075f16949bfd30a29 "$driver"

shard_seals() (
    cd "$out/shards"
    sha256sum s*/SEALED
)
failure_files() (
    cd "$failed"
    [[ -z $(find . -mindepth 1 -maxdepth 1 ! -type f -print -quit) ]] || fail 'failed stage has unexpected members'
    find . -mindepth 1 -maxdepth 1 -type f -print | sort | xargs -d '\n' sha256sum
    sha256sum "$job/full.exit" "$job/full.log"
)
binding() {
    printf '%s\n' "recovery_script_sha256=$(hash "$0")" "lease_sha256=$lease_pin" \
       "original_go_sha256=$original_go" "original_fit_binding_sha256=$original_binding" \
       "binary_manifest_sha256=$build_pin" "failed_fit_path=$failed" "recovery_root=$recovery" \
       "failed_files_sha256=$(hash "$recovery/failed.sha256")" \
       "shard_seals_sha256=$(hash "$recovery/shards.sha256")" \
       "global_mass_reaudit_sha256=$(hash "$recovery/global.mass")" \
       "pack_reaudit_sha256=$(hash "$recovery/pack.audit")"
}

if [[ $mode == preflight ]]; then
    mkdir "$recovery"
    awk -v mass_file="$recovery/expected.mass" -f "$tasks/codex-4388/fit/inventory.awk" \
        "$job/inputs/shards.tsv" > "$recovery/work.tsv"
    cmp "$recovery/work.tsv" "$failed/work.tsv"
    cmp "$recovery/expected.mass" "$failed/expected.mass"
    jq -r '[.orders, .eligible] | transpose[] | @tsv' "$job/inputs/COMPLETE.json" | cmp - "$recovery/expected.mass"
    while IFS=$'\t' read -r name digest rows _; do
        pin "$digest" "$job/inputs/$name"
        [[ $(stat -c%s "$job/inputs/$name") == "$((4 * rows))" ]] || fail "wrong input extent: $name"
        stage="$out/shards/${name%.bin}"
        validate "$stage"
        printf '%s\n' "fit_binding_sha256=$original_binding" "shard=$name" "input_sha256=$digest" |
            cmp - "$stage/identity"
    done < "$recovery/work.tsv"
    (( $(find "$out/shards" -mindepth 1 -maxdepth 1 | wc -l) == 1920 )) || fail 'unexpected shard stages'
    shard_seals > "$recovery/shards.sha256"
    failure_files > "$recovery/failed.sha256"
    "$bin/mass-audit" "$failed/global.cells" > "$recovery/global.mass"
    cmp "$recovery/global.mass" "$failed/global.mass"
    cmp "$recovery/expected.mass" <(cut -f1,2 "$recovery/global.mass")
    "$bin/verify-pack" "$failed/global.cells" "$failed/default.bin" "$failed/table.bin" > "$recovery/pack.audit"
    cmp "$recovery/pack.audit" "$failed/pack.audit"
    binding > "$recovery/binding"
    printf 'finalize_binding_sha256=%s\n' "$(hash "$recovery/binding")"
    awk '$2 == "./global.cells" {print "global_sha256=" $1}' "$recovery/failed.sha256"
    exit
fi

go=$(realpath -e "$5")
pin "$6" "$go"
field finalize_command=APPROVED "$go"
field "finalize_binding_sha256=$(hash "$recovery/binding")" "$go"
field "lease_sha256=$lease_pin" "$go"
binding | cmp - "$recovery/binding"
cmp "$recovery/work.tsv" "$failed/work.tsv"
cmp "$recovery/expected.mass" "$failed/expected.mass"
shard_seals | cmp - "$recovery/shards.sha256"
failure_files | cmp - "$recovery/failed.sha256"
[[ $(stat -c%s "$failed/table.bin") == 20395534 && $(stat -c%s "$failed/default.bin") == 20395526 ]]
field lease_status=ACTIVE "$job/lease"
field "host=$(hostname -s)" "$job/lease"
uuid=$(sed -n 's/^gpu_uuid=//p' "$job/lease")
expiry=$(sed -n 's/^expires_epoch=//p' "$job/lease")
[[ $uuid =~ ^GPU-[[:xdigit:]-]+$ && $expiry =~ ^[1-9][0-9]{0,10}$ ]]
[[ ${CUDA_VISIBLE_DEVICES:-} == "$uuid" || ( ${CUDA_VISIBLE_DEVICES:-} == 0 &&
    $(nvidia-smi --query-gpu=uuid --format=csv,noheader) == "$uuid" ) ]] || fail 'lease does not identify visible GPU'
[[ $(nvidia-smi --id="$uuid" --query-gpu=uuid,compute_cap --format=csv,noheader) == "$uuid, 8.9" ]]
pids=$(nvidia-smi --id="$uuid" --query-compute-apps=pid --format=csv,noheader)
[[ -z $pids ]]
export CUDA_DISABLE_PTX_JIT=1
for new in tokenizer.json original-full.exit original-full.log finalize.GO finalize.binding pre-recovery.sha256 pre-recovery-shards.sha256 assets.txt s{1,2,3}.{prompt,cold,cuda} members.sha256 SEALED; do
    [[ ! -e "$failed/$new" && ! -L "$failed/$new" ]] || fail "recovery would overwrite retained failure member: $new"
done
attempt=$(mktemp -d "$recovery/.attempt.XXXXXXXX")
stage="$attempt/fit"
cp -al "$failed" "$stage"
cp "$job/tokenizer.json" "$stage/tokenizer.json"
pin "$tokenizer_pin" "$stage/tokenizer.json"
cp "$job/full.exit" "$stage/original-full.exit"
cp "$job/full.log" "$stage/original-full.log"
cp "$go" "$stage/finalize.GO"
cp "$recovery/binding" "$stage/finalize.binding"
cp "$recovery/failed.sha256" "$stage/pre-recovery.sha256"
cp "$recovery/shards.sha256" "$stage/pre-recovery-shards.sha256"
(
    cd "$stage"
    bash "$tasks/codex-4380/deploy.sh" "$inventory_pin" "$(hash table.bin)" | cmp - manifest.json
    wc -c table.bin tokenizer.json manifest.json > assets.txt
    [[ $(tail -1 assets.txt | awk '{print $1}') == 20661285 ]] || fail 'wrong deployment extent'
    for stage_id in 1 2 3; do
        name="s$stage_id-lane000-0000000.bin"
        digest=$(awk -F '\t' -v wanted="$name" '$1==wanted{print $2}' "$recovery/work.tsv")
        pin "$digest" "$job/inputs/$name"
        prompt=$(od -An -N256 -v -w4 -tu1 "$job/inputs/$name" |
            awk '{printf "%s%d",NR==1?"":",",$1+256*$2} END{if(NR!=64)exit 1}')
        printf '%s\n' "$prompt" > "s$stage_id.prompt"
        "$bin/table" read table.bin 32 1 "$prompt" > "s$stage_id.cold"
        (( $(date +%s) < expiry )) || fail 'lease expired before cold device replay'
        "$bin/replay" read table.bin 32 1 "$prompt" > "s$stage_id.cuda"
        cmp "s$stage_id.cold" "s$stage_id.cuda"
    done
    find . -mindepth 1 -maxdepth 1 -type f -print | sort |
        xargs -d '\n' sha256sum > "$attempt/seal.tmp"
    mv "$attempt/seal.tmp" members.sha256
    hash members.sha256 > SEALED
    cut -c67- members.sha256 | xargs -d '\n' sync
    sync members.sha256 SEALED .
)
validate "$stage"
cp "$stage/SEALED" "$attempt/COMPLETE"
sync "$attempt/COMPLETE"
mv -T --no-clobber "$stage" "$fit"
[[ ! -e $stage ]] || fail 'fit publication collision'
sync "$out"
mv -T --no-clobber "$attempt/COMPLETE" "$out/COMPLETE"
[[ ! -e $attempt/COMPLETE ]] || fail 'completion publication collision'
sync "$out"
printf 'finalized=%s\n' "$fit"
