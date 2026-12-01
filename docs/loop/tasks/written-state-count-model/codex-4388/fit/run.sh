#!/usr/bin/env bash
# Linux SM89 physical fit. The launching controller owns the GPU lease.
set -euo pipefail
umask 077
export LC_ALL=C
fail() { printf '4388 fit: %s\n' "$*" >&2; exit 1; }
hash() { sha256sum "$1" | cut -d' ' -f1; }
file() { [[ -f $1 && ! -L $1 ]] || fail "invalid file: $1"; }
absolute_file() {
    file "$1"
    realpath -e "$1"
}
pin() {
    file "$2"
    [[ $1 =~ ^[a-f0-9]{64}$ && $(hash "$2") == "$1" ]] || fail "hash mismatch: $2"
}
field() { [[ $(grep -Fxc -- "$1" "$2") == 1 ]] || fail "missing or repeated field $1 in $2"; }
here=$(dirname "$(realpath "$0")")
tasks=$(realpath "$here/../..")
prior="$tasks/codex-4380"
base="$tasks/codex-4379"
pack="$tasks/codex-4388/pack"
repo=$(realpath "$tasks/../../../..")
orders=(0 1 2 4 8 16 24 32 64)
budget=20395534
envelope=20661285
complete_pin=ad51b85af61f174e439addebf88d279db6dd4ff039ff66f984c4b24a5d1a5850
inventory_pin=6e3a84cd956c697089248d184e7ee3976e14dee8e57456858645751e02a18f71
tape_pin=ea40987e4f2f26c466156952d3e2ed27b8de021d83f09eabfe12f3ed7cf28210
tokenizer_pin=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
binaries=(shard merge emit replay table oracle reference mass-audit verify-pack continuation shard.sass-audit merge.sass-audit emit.sass-audit replay.sass-audit sources.sha256)

sources() {
    ( cd "$tasks"
      sha256sum codex-4388/{fit/{run.sh,inventory.awk,continuation.rs},pack/verify.rs} \
          codex-4380/{shard/{shard.cu,audit-sass.sh,integer-sass.awk},merge/merge.cu,reference.rs,deploy.sh} \
          codex-4381/fit/mass.rs codex-4387/evidence/exposure.json \
          codex-4379/{gpu/{emit.cu,replay.cu},oracle/main.rs}
    )
    ( cd "$repo"
      sha256sum crates/uor-r4-discrete/src/{bin/exact-suffix-count.rs,exact_suffix_table.rs}
    )
}
publish() {
    [[ ! -e $2 && ! -L $2 ]] || fail "publication collision: $2"
    sync "$1"
    mv -T --no-clobber "$1" "$2"
    [[ ! -e $1 ]] || fail "publication collision: $2"
    sync "$(dirname "$2")"
}
members() { find . -mindepth 1 -maxdepth 1 -type f ! -name members.sha256 ! -name SEALED -print | sort; }
seal() (
    cd "$1"
    [[ -z $(find . -mindepth 1 ! -type f -print -quit) ]] || fail 'invalid stage member'
    members | xargs -r -d '\n' sha256sum > members.sha256
    hash members.sha256 > SEALED
    members | xargs -r -d '\n' sync
    sync members.sha256 SEALED
)
validate() (
    [[ -d $1 && ! -L $1 ]] || fail "invalid stage: $1"
    cd "$1"
    [[ -z $(find . -mindepth 1 ! -type f -print -quit) ]] || fail 'invalid stage member'
    file SEALED
    pin "$(<SEALED)" members.sha256
    members | cmp - <(cut -c67- members.sha256)
    sha256sum --strict --status -c members.sha256
)
private() {
    [[ ! -L $1 ]] || fail "symlink output: $1"
    [[ -e $1 ]] || mkdir "$1"
    [[ -d $1 && $(stat -c '%u:%a' "$1") == "$(id -u):700" ]] || fail "require owned mode-700 directory: $1"
}
path() {
    [[ $1 != *[[:space:]]* && $1 != *\\* ]] || fail "invalid path: $1"
}
build() {
    [[ ! -e $1 && ! -L $1 ]] || fail 'build destination must be fresh'
    private "$1"
    cd "$1"
    for spec in "shard:$prior/shard/shard.cu" "merge:$prior/merge/merge.cu" \
                "emit:$base/gpu/emit.cu" "replay:$base/gpu/replay.cu"; do
        name=${spec%%:*}
        /usr/local/cuda/bin/nvcc -std=c++17 -O2 -gencode arch=compute_89,code=sm_89 -o "$name" "${spec#*:}"
        bash "$prior/shard/audit-sass.sh" "$name" "$name" > "$name.sass-audit"
    done
    for spec in "table:$repo/crates/uor-r4-discrete/src/bin/exact-suffix-count.rs" \
                "oracle:$base/oracle/main.rs" "reference:$prior/reference.rs" \
                "mass-audit:$tasks/codex-4381/fit/mass.rs" "verify-pack:$pack/verify.rs" \
                "continuation:$here/continuation.rs"; do
        rustc --edition=2021 -O -Dwarnings "${spec#*:}" -o "${spec%%:*}"
    done
    sources > sources.sha256
    sha256sum "${binaries[@]}" > binaries.sha256
    printf 'binary_manifest_sha256=%s\n' "$(hash binaries.sha256)"
}
check_build() (
    cd "$bin"
    pin "$bin_pin" binaries.sha256
    printf '%s\n' "${binaries[@]}" | cmp - <(cut -c67- binaries.sha256)
    for name in "${binaries[@]}"; do file "$name"; done
    sha256sum --strict --status -c binaries.sha256
    sources | cmp - sources.sha256
)
lease() {
    lease_file=${UOR_FIT_LEASE_FILE:?external lease file required}
    lease_pin=${UOR_FIT_LEASE_SHA256:?external lease SHA-256 required}
    pin "$lease_pin" "$lease_file"
    field lease_status=ACTIVE "$lease_file"
    field "host=$(hostname -s)" "$lease_file"
    expiry=$(sed -n 's/^expires_epoch=//p' "$lease_file")
    [[ $expiry =~ ^[1-9][0-9]{0,10}$ ]] || fail 'invalid lease expiry'
    uuid=$(sed -n 's/^gpu_uuid=//p' "$lease_file")
    [[ $uuid =~ ^GPU-[[:xdigit:]-]+$ ]] || fail 'invalid leased GPU UUID'
    case ${CUDA_VISIBLE_DEVICES:-} in
        "$uuid") ;;
        0) [[ $(nvidia-smi --query-gpu=uuid --format=csv,noheader) == "$uuid" ]] || fail 'index 0 does not identify the sole GPU' ;;
        *) fail 'CUDA_VISIBLE_DEVICES must select the externally leased GPU' ;;
    esac
    [[ $(nvidia-smi --id="$uuid" --query-gpu=uuid,compute_cap --format=csv,noheader) == "$uuid, 8.9" ]] ||
        fail 'leased device is not SM89'
    pids=$(nvidia-smi --id="$uuid" --query-compute-apps=pid --format=csv,noheader)
    [[ -z $pids ]] ||
        fail 'leased device is already in use'
    export CUDA_DISABLE_PTX_JIT=1
    active
}
active() {
    (( $(date +%s) < expiry )) || fail 'external GPU lease expired'
}
reject() {
    local log=$1
    shift
    if "$@" > "$log" 2>&1; then fail "wrong control passed: $*"; fi
}
finite() (
    lease
    private "$1"
    cd "$1"
    [[ -z $(find . -mindepth 1 -print -quit) ]] || fail 'finite destination must be fresh'
    attempt=$(mktemp -d .finite.XXXXXXXX)
    cd "$attempt"
    "$bin/oracle" fixture prior
    "$bin/reference" fixture prior/input.tsv data
    relative_fixture=$(absolute_file data/joined.bin)
    (cd prior; cmp "$relative_fixture" ../data/joined.bin)
    "$bin/continuation" data/joined.bin data/left.bin data/right.bin
    for f in left right joined shard-0 shard-1; do
        active
        "$bin/shard" "data/$f.bin" "$f.cells" 2> "$f.log"
        "$bin/reference" exact "data/$f.bin" "$f.cells" > "$f.mass"
    done
    awk '$2 == 0 {exit 1}' left.mass right.mass
    for shape in continuation reversed disjoint disjoint-reversed joined; do
        case $shape in
            continuation) inputs=(left right) ;;
            reversed) inputs=(right left) ;;
            disjoint) inputs=(shard-0 shard-1) ;;
            disjoint-reversed) inputs=(shard-1 shard-0) ;;
            joined) inputs=(joined) ;;
        esac
        for input in "${inputs[@]}"; do printf '%s/%s.cells\n' "$PWD" "$input"; done > "$shape.list"
    done
    "$bin/reference" tsv data/joined.bin joined.tsv
    "$bin/emit" joined.tsv events.tsv
    for ceiling in 400 100000; do
        "$bin/table" pack joined.tsv events.tsv "$ceiling" "reference-$ceiling.bin"
        for shape in continuation reversed disjoint disjoint-reversed joined; do
            active
            "$bin/merge" "$ceiling" "$shape-$ceiling.bin" "$shape.list" "$shape-$ceiling.cells" 2> "$shape-$ceiling.log"
            cmp joined.cells "$shape-$ceiling.cells"
            cmp "reference-$ceiling.bin" "$shape-$ceiling.bin"
        done
    done
    printf '0\t1\t60000\t6\n1\t2\t1\t6\nstop\teos\n' > expected
    "$bin/table" read reversed-100000.bin 3 1 1540 > cold
    active
    "$bin/replay" read reversed-100000.bin 3 1 1540 > cuda
    cmp expected cold
    cmp cold cuda
    "$bin/mass-audit" reversed-100000.cells > merged.mass
    cmp merged.mass joined.mass
    head -c -1 joined.cells > truncated.cells
    reject truncated.log "$bin/mass-audit" truncated.cells
    reject missing.log "$bin/reference" exact data/joined.bin left.cells
    "$bin/merge" --finite-pack exact-pack > exact-pack.log
    cmp exact-pack/legacy.bin exact-pack/default.bin
    "$bin/verify-pack" exact-pack/global.cells exact-pack/default.bin exact-pack/exact.bin > exact-pack.audit.log
    "$bin/verify-pack" --finite > independent-pack.log
    mkdir receipt
    cp ./*.log ./*.mass cold cuda expected receipt/
    printf 'binary_manifest_sha256=%s\nhost=%s\ngpu_uuid=%s\nfinite=PASS\n' "$bin_pin" "$(hostname -s)" "$uuid" > receipt/identity
    sha256sum ./*.bin ./*.cells ./*.list exact-pack/{legacy.bin,default.bin,exact.bin,global.cells} > receipt/synthetic.sha256
    seal receipt
    publish receipt ../finite
    printf 'finite=%s/finite\n' "$(realpath ..)"
)

[[ $(uname -s) == Linux ]] || fail 'this driver requires Linux'
mode=${1:-}
case "$mode:$#" in
    build:2) path "$2"; build "$2"; exit ;;
    finite:4) bin=$(realpath -e "$2"); bin_pin=$3; path "$4"; check_build; finite "$4"; exit ;;
    preflight:8|full:10) ;;
    *) fail 'build NEW_BUILD | finite BUILD BUILD_SHA NEW_OUT | preflight INPUTS TAPE TOKENIZER OUT BUILD BUILD_SHA FINITE_OR_- | full INPUTS TAPE TOKENIZER OUT BUILD BUILD_SHA FINITE GO GO_SHA' ;;
esac

[[ ! -L $2 && ! -L $5 ]] || fail 'symlink input or output root'
input=$(realpath -e "$2")
tape=$(absolute_file "$3")
tokenizer=$(absolute_file "$4")
out=$(realpath -m "$5")
bin=$(realpath -e "$6")
bin_pin=$7
finite_receipt=$8
for path_value in "$input" "$out" "$bin" "$here"; do path "$path_value"; done
[[ $input != "$out" && $input != "$out/"* && $out != "$input/"* ]] ||
    fail 'input and output must be separate roots'
private "$out"
[[ ! -L $out/job.lock ]] || fail 'symlink job lock'
exec 8>>"$out/job.lock"
flock -n 8 || fail 'fit already running'
attempt=$(mktemp -d "$out/.attempt.XXXXXXXX")
log_exit() {
    local result=$?
    printf '4388 fit status=%s attempt=%s\n' "$result" "$attempt" >&2
}
trap log_exit EXIT

check_build
pin "$complete_pin" "$input/COMPLETE.json"
pin "$inventory_pin" "$input/shards.tsv"
pin "$tape_pin" "$tape"
pin "$tokenizer_pin" "$tokenizer"
exposure="$tasks/codex-4387/evidence/exposure.json"
jq -e --arg inventory "$inventory_pin" --arg tape "$tape_pin" \
    '.inventory_sha256 == $inventory and .tape_sha256 == $tape and .shards == 1920 and .physical_rows_including_masked_prefixes == 248894016' \
    "$input/COMPLETE.json" > /dev/null
awk -v mass_file="$attempt/expected.mass" -f "$here/inventory.awk" "$input/shards.tsv" > "$attempt/work.tsv"
jq -r '[.orders, .eligible] | transpose[] | @tsv' "$input/COMPLETE.json" | cmp - "$attempt/expected.mass"
jq -r '[.orders, .eligible] | transpose[] | @tsv' "$exposure" | cmp - "$attempt/expected.mass"
while IFS=$'\t' read -r name digest rows _; do
    pin "$digest" "$input/$name"
    [[ $(stat -c%s "$input/$name") == "$((4 * rows))" ]] || fail "wrong shard extent: $name"
done < "$attempt/work.tsv"

finite_pin=NONE
if [[ $finite_receipt != - ]]; then
    validate "$finite_receipt"
    field finite=PASS "$finite_receipt/identity"
    field "binary_manifest_sha256=$bin_pin" "$finite_receipt/identity"
    field "host=$(hostname -s)" "$finite_receipt/identity"
    finite_pin=$(<"$finite_receipt/SEALED")
fi
printf '%s\n' "complete_sha256=$complete_pin" "inventory_sha256=$inventory_pin" "tape_sha256=$tape_pin" \
    "tokenizer_sha256=$tokenizer_pin" "binary_manifest_sha256=$bin_pin" "finite_sha256=$finite_pin" \
    "driver_sha256=$(hash "$here/run.sh")" "host=$(hostname -s)" "output_root=$out" > "$attempt/binding"
binding_pin=$(hash "$attempt/binding")
space() {
    local remaining=$1 available inodes
    available=$(df -B1 --output=avail "$out" | tail -1 | tr -d ' ')
    inodes=$(df --output=iavail "$out" | tail -1 | tr -d ' ')
    printf 'available_bytes=%s required_bytes=%s available_inodes=%s\n' "$available" "$remaining" "$inodes" >&2
    [[ $available =~ ^[0-9]+$ && $inodes =~ ^[0-9]+$ ]] || fail 'invalid filesystem capacity'
        (( available >= remaining && inodes >= 20000 )) || fail 'insufficient scratch bytes or inodes'
}
worst=$(awk '{n += (11+2*$1)*$2} END {printf "%.0f\n",n}' "$attempt/expected.mass")
[[ $worst == 90813727084 ]] || fail 'intermediate bound mismatch'
reserve=$((3 * worst + 2 * envelope + 1073741824))
if [[ $mode == preflight ]]; then
    # For a resumed fit use full mode to validate and credit published shards.
    space "$reserve"
    printf 'fit_binding_sha256=%s\n' "$binding_pin"
    exit
fi

[[ $finite_pin != NONE ]] || fail 'full fit requires a sealed physical finite receipt'
go=$9
go_pin=${10}
pin "$go_pin" "$go"
field fit_command=APPROVED "$go"
field "fit_binding_sha256=$binding_pin" "$go"
field "lease_sha256=${UOR_FIT_LEASE_SHA256:?external lease SHA-256 required}" "$go"
cp "$go" "$attempt/GO"
pin "$go_pin" "$attempt/GO"
# Data identity remains stable through GO renewal. Each new attempt logs its own GO.
if [[ -e $out/identity || -L $out/identity ]]; then
    file "$out/identity"
    cmp "$attempt/binding" "$out/identity"
else
    [[ ! -e $out/shards && ! -e $out/fit && ! -e $out/COMPLETE ]] || fail 'published stage without fit identity'
    cp "$attempt/binding" "$attempt/identity"
    publish "$attempt/identity" "$out/identity"
fi
private "$out/shards"

check_shard() {
    local stage=$1 index
    for index in "${!orders[@]}"; do
        printf '%s\t%s\n' "${orders[index]}" "${mass[index]}"
    done | cmp - <(cut -f1,2 "$stage/mass")
    printf '%s\n' "fit_binding_sha256=$binding_pin" "shard=$name" "input_sha256=$digest" |
        cmp - "$stage/identity"
}
reused=0
credit=0
canonical=$(find "$out/shards" -mindepth 1 -maxdepth 1 | wc -l)
while IFS=$'\t' read -r name digest rows mass_row; do
    IFS=$'\t' read -r -a mass <<< "$mass_row"
    stage="$out/shards/${name%.bin}"
    if [[ -e $stage || -L $stage ]]; then
        validate "$stage"
        check_shard "$stage"
        ((reused+=1))
        credit=$((credit + $(stat -c%s "$stage/counts.cells")))
    fi
done < "$attempt/work.tsv"
(( reused == canonical )) || fail 'unexpected published shards'

complete() {
    if [[ -e $out/COMPLETE || -L $out/COMPLETE ]]; then
        file "$out/COMPLETE"
        cmp "$out/COMPLETE" "$out/fit/SEALED"
    else
        cp "$out/fit/SEALED" "$attempt/COMPLETE"
        publish "$attempt/COMPLETE" "$out/COMPLETE"
    fi
    printf 'complete=%s\n' "$out/fit"
}
if [[ -e $out/fit || -L $out/fit ]]; then
    (( reused == 1920 )) || fail 'final fit present without all shards'
    validate "$out/fit"
    cmp "$out/fit/identity" "$out/identity"
    cmp "$attempt/expected.mass" <(cut -f1,2 "$out/fit/global.mass")
    complete
    exit
fi
[[ ! -e $out/COMPLETE && ! -L $out/COMPLETE ]] || fail 'missing published fit'
space "$((reserve-credit))"
lease
field "gpu_uuid=$uuid" "$finite_receipt/identity"
cp "$lease_file" "$attempt/lease"
pin "$lease_pin" "$attempt/lease"
finished=$reused
while IFS=$'\t' read -r name digest rows mass_row; do
    dest="$out/shards/${name%.bin}"
    [[ ! -d $dest ]] || continue
    active
    IFS=$'\t' read -r -a mass <<< "$mass_row"
    stage="$attempt/${name%.bin}"
    mkdir "$stage"
    input_file="$input/$name"
    pin "$digest" "$input_file"
    /usr/bin/time -f '%e\t%M' -o "$stage/gpu.time" "$bin/shard" "$input_file" "$stage/counts.cells" 2> "$stage/gpu.log"
    /usr/bin/time -f '%e\t%M' -o "$stage/audit.time" "$bin/reference" mass "$input_file" "$stage/counts.cells" > "$stage/mass"
    pin "$digest" "$input_file"
    printf '%s\n' "fit_binding_sha256=$binding_pin" "shard=$name" "input_sha256=$digest" > "$stage/identity"
    check_shard "$stage"
    seal "$stage"
    publish "$stage" "$dest"
    ((finished+=1))
    printf '%s finished_shards=%s/1920 shard=%s\n' "$(date -u +%FT%TZ)" "$finished" "$name" >&2
done < "$attempt/work.tsv"

final="$attempt/fit"
mkdir "$final"
cp "$out/identity" "$attempt/"{GO,lease,expected.mass,work.tsv} "$final/"
cp "$input/"{COMPLETE.json,shards.tsv} "$final/"
cp "$bin/"{binaries.sha256,sources.sha256} "$final/"
cp "$finite_receipt/members.sha256" "$final/finite.sha256"
awk -F '\t' -v root="$out/shards/" '{sub(/\.bin$/, "", $1); print root $1 "/counts.cells"}' "$final/work.tsv" > "$final/shards.list"
(
    cd "$final"
    active
    /usr/bin/time -f '%e\t%M' -o merge.time "$bin/merge" "$budget" default.bin shards.list global.cells --exact-4387 table.bin 2> merge.log
    /usr/bin/time -f '%e\t%M' -o global.audit.time "$bin/mass-audit" global.cells > global.mass
    cmp expected.mass <(cut -f1,2 global.mass)
    /usr/bin/time -f '%e\t%M' -o pack.audit.time "$bin/verify-pack" global.cells default.bin table.bin > pack.audit
    bash "$prior/deploy.sh" "$inventory_pin" "$(hash table.bin)" > manifest.json
    cp "$tokenizer" tokenizer.json
    pin "$tokenizer_pin" tokenizer.json
    [[ $(stat -c%s table.bin) == "$budget" && $(stat -c%s default.bin) == "$((budget-8))" ]] ||
        fail 'default/exact byte relation'
    wc -c table.bin tokenizer.json manifest.json > assets.txt
    [[ $(tail -1 assets.txt | awk '{print $1}') == "$envelope" ]] || fail 'deployment envelope mismatch'
    for stage_id in 1 2 3; do
        src="$input/s$stage_id-lane000-0000000.bin"
        prompt=$(od -An -N256 -v -w4 -tu1 "$src" |
            awk '{printf "%s%d",NR==1?"":",",$1+256*$2} END{if(NR!=64)exit 1}')
        printf '%s\n' "$prompt" > "s$stage_id.prompt"
        "$bin/table" read table.bin 32 1 "$prompt" > "s$stage_id.cold"
        active
        "$bin/replay" read table.bin 32 1 "$prompt" > "s$stage_id.cuda"
        cmp "s$stage_id.cold" "s$stage_id.cuda"
    done
)
seal "$final"
publish "$final" "$out/fit"
complete
