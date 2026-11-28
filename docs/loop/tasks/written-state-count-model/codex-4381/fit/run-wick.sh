#!/usr/bin/env bash
# Private resumable Wick wrapper for the frozen 4380 integer count operators.
set -euo pipefail
umask 077
export LC_ALL=C
fail() { printf 'fit: %s\n' "$*" >&2; exit 1; }
pin() {
    [[ $1 =~ ^[a-f0-9]{64}$ && -f $2 && ! -L $2 ]] || fail "invalid hash or file: $2"
    printf '%s  %s\n' "$1" "$2" | sha256sum --strict --status -c - || fail "hash mismatch: $2"
}
hash() { sha256sum "$1" | cut -d' ' -f1; }

[[ $(hostname -s) == wick && $# -ge 4 ]] || fail 'wick: preflight|finite|run INPUT_ROOT OUT_ROOT OUTER_SHA [GO_FILE GO_SHA]'
mode=$1
[[ ! -L $2 && ! -L $3 ]] || fail 'symlink input or output root'
input=$(realpath -e "$2")
out=$(realpath -m "$3")
outer=$4
here=$(dirname "$(realpath "$0")")
tasks=$(realpath "$here/../..")
previous="$tasks/codex-4380"
lease="$tasks/codex-4379/gpu/wick-lease.sh"
eligible="$tasks/codex-4379/evidence/eligible.tsv"
runs=/mnt/plexpool/uor-r4-corpus/runs
qualified="$runs/20261128-codex-4380.f8bJahlc"
bin="$qualified/integer-build"
bin_pin=9d86a19008b57eee0ce38ba339984a966fa2877615e0a713fe95ad67de755062
compiled_source_pin=098e9d136237561562c1a87eb8e2f03c5217b5838d3c35edc0b9044836d9190d
tokenizer="$runs/20261128-codex-release-oracle.hw5FNXmg/inputs/tokenizer.json"
tokenizer_pin=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
envelope=30535687
case "$mode" in
    preflight) [[ $# == 4 ]]; panel=pilot; full=1 ;;
    run) [[ $# == 6 ]]; panel=pilot; full=1 ;;
    finite) [[ $# == 4 ]]; panel=small; full=0 ;;
    *) fail "unknown mode: $mode" ;;
esac
[[ $input == "$runs/"* && $out == "$runs/"* && $out != "$input" && $out != "$input/"* && $input != "$out/"* ]] ||
    fail 'require separate private input and output roots on the Wick corpus filesystem'
for path in "$input" "$out" "$here"; do
    [[ "$path" != *[[:space:]]* && "$path" != *\\* ]] || fail "invalid path: $path"
done
if [[ ! -e $out ]]; then mkdir "$out"; fi
[[ -d $out && ! -L $out && $(stat -c '%u:%a' "$out") == "$(id -u):700" ]] || fail 'output root must be owned and mode 700'
[[ ! -L $out/job.lock ]] || fail 'symlink job lock'
exec 8>>"$out/job.lock"
flock -n 8 || fail 'job already locked'

date -u +'%FT%TZ start %s' >&2
pin "$outer" "$input/inventory.sha256"
(
    cd "$input"
    printf '%s\n' sources.sha256 sources.verified validation.txt pilot/SHA256SUMS small/SHA256SUMS |
        cmp - <(cut -c67- inventory.sha256)
    sha256sum --strict --status -c inventory.sha256
    sha256sum --strict --status -c sources.sha256
)
pin "$bin_pin" "$bin/binaries.sha256"
(cd "$bin" && sha256sum --strict --status -c binaries.sha256)
pin "$compiled_source_pin" "$qualified/integer-source.sha256"
(cd "$qualified/integer-src" && sha256sum --strict --status -c ../integer-source.sha256)
pin "$tokenizer_pin" "$tokenizer"
pin 858dd3bfa036f19b98479c871fdf8ce5816aedef0225abe6e5b26b9978b46bd6 "$eligible"

driver_receipt() {
    (cd "$tasks" && sha256sum codex-4381/fit/{run-wick.sh,inventory.awk,mass.rs} codex-4380/deploy.sh codex-4379/{gpu/wick-lease.sh,evidence/eligible.tsv})
}
driver_pin=$(driver_receipt | sha256sum | cut -d' ' -f1)
data="$input/$panel"
panel_pin=$(hash "$data/SHA256SUMS")
if [[ $mode == run ]]; then
    go=$(realpath -e "$5")
    pin "$6" "$go"
    for field in fit_command=APPROVED "input_inventory_sha256=$outer" "panel_manifest_sha256=$panel_pin" \
        "binary_manifest_sha256=$bin_pin" "compiled_source_manifest_sha256=$compiled_source_pin" "fit_driver_sha256=$driver_pin"; do
        [[ $(grep -Fxc -- "$field" "$go") == 1 ]] || fail "GO missing $field"
    done
fi

# Preserve failed attempts and do not publish over a canonical path.
attempt=$(mktemp -d "$out/.attempt.XXXXXXXX")
log_exit() {
    local status=$?
    printf '%s status=%s attempt=%s\n' "$(date -u +%FT%TZ)" "$status" "$attempt" >&2
}
trap log_exit EXIT
printf 'input_inventory_sha256=%s\npanel_manifest_sha256=%s\nbinary_manifest_sha256=%s\ncompiled_source_manifest_sha256=%s\nfit_driver_sha256=%s\ntokenizer_sha256=%s\npanel=%s\n' \
    "$outer" "$panel_pin" "$bin_pin" "$compiled_source_pin" "$driver_pin" "$tokenizer_pin" "$panel" | tee "$attempt/identity"
if [[ $mode == run ]]; then printf 'go_sha256=%s\n' "$6" >> "$attempt/identity"; fi
driver_receipt > "$attempt/driver.sha256"
(
    cd "$data"
    [[ -z $(find . -mindepth 1 -maxdepth 1 -type l -print -quit) ]] || fail 'symlink in source panel'
    {
        tail -n +2 shards.tsv | cut -f1
        printf '%s\n' orders.tsv shards.tsv
        if [[ $panel == small ]]; then printf '%s\n' oracle.tsv; fi
    } | cmp - <(cut -c67- SHA256SUMS)
    sha256sum --strict --status -c SHA256SUMS
)
parents=2; adaptations=2; expected_shards=2
bar=()
if (( full )); then
    parents=426590; adaptations=178; expected_shards=3084
    bar=("$eligible")
fi
awk -v parents="$parents" -v adaptations="$adaptations" -v expected_shards="$expected_shards" \
    -v full="$full" -f "$here/inventory.awk" "$data/shards.tsv" "$data/orders.tsv" "${bar[@]}" > "$attempt/expected.mass"
# Bound disk from scheduled mass, even if every update occupies a distinct cell.
# 3084 shards -> 25 intermediate files -> global. Both merge outputs may coexist.
worst_tape=$(awk '{n+=$2*(11+2*$1)} END{printf "%.0f\n", n}' "$attempt/expected.mass")
merge_levels=1
if (( expected_shards > 128 )); then merge_levels=2; fi
reserve=$((worst_tape * (merge_levels + 1) + 2 * envelope + 1073741824))
space() {
    local need=$1 free inodes
    free=$(df -B1 --output=avail "$out" | tail -1 | tr -d ' ')
    inodes=$(df --output=iavail "$out" | tail -1 | tr -d ' ')
    printf 'free_bytes=%s required_bytes=%s free_inodes=%s merge_levels=%s distinct_tape_bound_bytes=%s\n' \
        "$free" "$need" "$inodes" "$merge_levels" "$worst_tape" >&2
    [[ $free =~ ^[0-9]+$ && $inodes =~ ^[0-9]+$ && $free -ge $need && $inodes -ge $((expected_shards * 10 + 128)) ]] ||
        fail 'insufficient scratch bytes or inodes'
}
if [[ $mode == preflight ]]; then
    space "$reserve"
    # Time a real write/sync/read on this mount using incompressible probe bytes.
    /usr/bin/time -f '%e\t%M' -o "$attempt/probe.write.time" \
        dd if=/dev/urandom of="$attempt/probe.bin" bs=1M count=64 conv=fdatasync status=none
    /usr/bin/time -f '%e\t%M' -o "$attempt/probe.read.time" \
        sha256sum "$attempt/probe.bin" > "$attempt/probe.sha256"
    printf 'preflight=%s\n' "$attempt"
    exit 0
fi

publish() {
    local src=$1 dst=$2
    [[ ! -e $dst && ! -L $dst ]] || fail "canonical path exists: $dst"
    sync "$src"
    mv -T --no-clobber "$src" "$dst"
    [[ ! -e $src ]] || fail "canonical publication collision: $dst"
    sync "$(dirname "$dst")" "$(dirname "$src")"
}
seal() {
    local dir=$1
    (
        cd "$dir"
        find . -mindepth 1 -maxdepth 1 -type f -print0 |
            sort -z > "$attempt/seal-members"
        xargs -0 sha256sum < "$attempt/seal-members" > members.sha256
        hash members.sha256 > SEALED
        xargs -0 sync < "$attempt/seal-members"
        sync members.sha256 SEALED
    )
}
validate() {
    local dir=$1
    [[ -d $dir && ! -L $dir && -f $dir/SEALED && ! -L $dir/SEALED ]] || fail "missing canonical stage: $dir"
    pin "$(<"$dir/SEALED")" "$dir/members.sha256"
    (
        cd "$dir"
        [[ -z $(find . -mindepth 1 ! -type f -print -quit) ]] || fail "invalid stage member: $dir"
        find . -mindepth 1 -type f ! -name members.sha256 ! -name SEALED -print |
            sort | cmp - <(cut -c67- members.sha256)
        sha256sum --strict --status -c members.sha256
    )
}
# Forward-stage seals reference the immutable run identity and source input hashes.
mkdir -p "$out/shards"
[[ -d $out/shards && ! -L $out/shards ]] || fail 'invalid canonical shard directory'
if [[ -e $out/identity || -L $out/identity ]]; then
    [[ -f $out/identity && ! -L $out/identity ]] || fail 'invalid run identity'
    cmp "$attempt/identity" "$out/identity"
else
    [[ -z $(find "$out/shards" -mindepth 1 -print -quit) && ! -e $out/fit && ! -e $out/progress ]] || fail 'missing run identity'
    cp "$attempt/identity" "$attempt/identity.publish"
    publish "$attempt/identity.publish" "$out/identity"
fi
declare -a names hashes
mapfile -t names < <(tail -n +2 "$data/shards.tsv" | cut -f1)
mapfile -t hashes < <(head -n "${#names[@]}" "$data/SHA256SUMS" | cut -c1-64)
mapfile -t orders < <(tail -n +2 "$data/orders.tsv")
mapfile -t shard_rows < <(tail -n +2 "$data/shards.tsv" | cut -f5)
reuse=0
reused_bytes=0
progress=0
if [[ -e $out/progress || -L $out/progress ]]; then
    [[ -f $out/progress && ! -L $out/progress ]] || fail 'invalid progress cursor'
    read -r progress < "$out/progress"
    [[ $progress =~ ^[1-9][0-9]*$ && $progress -le $expected_shards ]] || fail 'invalid progress cursor'
    printf '%s\n' "$progress" | cmp - "$out/progress" || fail 'noncanonical progress cursor'
fi
canonical_shards=$(find "$out/shards" -mindepth 1 -maxdepth 1 | wc -l)
(( canonical_shards >= progress && canonical_shards <= progress + 1 )) || fail 'missing or unexpected canonical shard stages'
shard_identity() {
    printf 'input_inventory_sha256=%s\nbinary_manifest_sha256=%s\nfit_driver_sha256=%s\ninput_sha256=%s\nshard=%s\n' \
        "$outer" "$bin_pin" "$driver_pin" "$2" "$1"
}
check_shard_mass() {
    local index=$1 path=$2 tier
    for ((tier=0; tier<9; tier++)); do
        printf '%s\n' "${orders[index*9+tier]#*$'\t'}"
    done | cmp - <(cut -f1,2 "$path")
}
update_progress() {
    printf '%s\n' "$1" > "$attempt/progress.tmp"
    sync "$attempt/progress.tmp"
    mv -T "$attempt/progress.tmp" "$out/progress"
    sync "$out"
}
for ((i=0; i<canonical_shards; i++)); do
    name=${names[i]}
    shard="$out/shards/${name%.bin}"
    validate "$shard"
    shard_identity "$name" "${hashes[i]}" | cmp - "$shard/identity"
    check_shard_mass "$i" "$shard/mass"
    reused_bytes=$((reused_bytes + $(stat -c%s "$shard/counts.cells")))
    ((reuse+=1))
done
[[ $reuse == "$progress" ]] || update_progress "$reuse"
if [[ -e $out/fit || -L $out/fit ]]; then
    (( reuse == expected_shards )) || fail 'final fit present without all shards'
    validate "$out/fit"
    cmp "$attempt/identity" "$out/fit/identity"
    cmp "$attempt/expected.mass" <(cut -f1,2 "$out/fit/global.mass")
    if [[ -e $out/COMPLETE || -L $out/COMPLETE ]]; then
        [[ -f $out/COMPLETE && ! -L $out/COMPLETE ]] || fail 'invalid completion receipt'
        cmp "$out/COMPLETE" "$out/fit/SEALED"
    else
        cp "$out/fit/SEALED" "$attempt/COMPLETE"
        publish "$attempt/COMPLETE" "$out/COMPLETE"
    fi
    printf 'verified_existing=%s\n' "$out/fit"
    exit 0
fi
[[ ! -e $out/COMPLETE && ! -L $out/COMPLETE ]] || fail 'missing completed fit'
space "$((reserve - reused_bytes))"
rustc --edition=2021 -Dwarnings -O "$here/mass.rs" -o "$attempt/mass-audit"

# No CUDA work precedes both authorization and the existing Wick-wide lease.
# shellcheck source=/dev/null
source "$lease"
if [[ $mode == run ]]; then cp "$go" "$attempt/GO"; pin "$6" "$attempt/GO"; fi
for ((i=reuse; i<expected_shards; i++)); do
    name=${names[i]}
    tag=${name%.bin}
    src="$data/$name"
    shard="$attempt/$tag"
    mkdir "$shard"
    rows=${shard_rows[i]}
    [[ $(stat -c%s "$src") == "$((4 * rows))" && ! -L $src ]] || fail "invalid source extent: $src"
    /usr/bin/time -f '%e\t%M' -o "$shard/gpu.time" "$bin/shard" "$src" "$shard/counts.cells" 2> "$shard/gpu.log"
    audit=mass
    if [[ $mode == finite ]]; then audit=exact; fi
    /usr/bin/time -f '%e\t%M' -o "$shard/audit.time" "$bin/reference" "$audit" "$src" "$shard/counts.cells" > "$shard/mass"
    check_shard_mass "$i" "$shard/mass"
    pin "${hashes[i]}" "$src"
    shard_identity "$name" "${hashes[i]}" > "$shard/identity"
    seal "$shard"
    publish "$shard" "$out/shards/$tag"
    update_progress "$((i + 1))"
    printf '%s shard=%s count=%s/%s\n' "$(date -u +%FT%TZ)" "$tag" "$((i + 1))" "$expected_shards" >&2
done

final="$attempt/fit"
mkdir "$final"
cp "$attempt/"{identity,driver.sha256,expected.mass} "$final/"
cp "$qualified/integer-source.sha256" "$final/compiled-source.sha256"
cp "$bin/binaries.sha256" "$final/binaries.sha256"
cp "$input/inventory.sha256" "$final/input-inventory.sha256"
cp "$data/SHA256SUMS" "$final/input-panel.sha256"
if [[ $mode == run ]]; then cp "$attempt/GO" "$final/GO"; fi
printf '%s\n' "${names[@]}" | sed -e "s|^|$out/shards/|" -e 's|\.bin$|/counts.cells|' > "$final/shards.list"
placeholder=$(printf '%064d' 0)
bash "$previous/deploy.sh" "$panel_pin" "$placeholder" > "$attempt/template.json"
budget=$((envelope - $(stat -c%s "$tokenizer") - $(stat -c%s "$attempt/template.json")))
(( budget > 0 )) || fail 'nonpositive table budget'
(
    cd "$final"
    /usr/bin/time -f '%e\t%M' -o merge.time "$bin/merge" "$budget" table.bin shards.list global.cells 2> merge.log
    /usr/bin/time -f '%e\t%M' -o global.audit.time "$attempt/mass-audit" global.cells > global.mass
    cmp expected.mass <(cut -f1,2 global.mass)
    # Bind the arithmetic witness and both original operator binaries via their manifests.
    hash "$attempt/mass-audit" > mass-audit.sha256
    bash "$previous/deploy.sh" "$panel_pin" "$(hash table.bin)" > manifest.json
    cp "$tokenizer" tokenizer.json
    [ "$(stat -c%s manifest.json)" = "$(stat -c%s "$attempt/template.json")" ]
    jq -r '.table_sha256+"  "+.table, .tokenizer_sha256+"  "+.tokenizer' manifest.json | sha256sum --strict --status -c -
    wc -c table.bin tokenizer.json manifest.json > assets.txt
    total=$(tail -1 assets.txt | awk '{print $1}')
    (( total <= envelope )) || fail 'V3 envelope exceeded'
    printf 'envelope_bytes=%s\nartifact_bytes=%s\nunused_bytes=%s\nmerge_levels=%s\n' "$envelope" "$total" "$((envelope - total))" "$merge_levels" > totals
    stat -c 'global_cell_bytes=%s' global.cells >> totals
    find "$out/shards" -name counts.cells -printf '%s\n' | awk '{n+=$1}END{printf "shard_cell_bytes=%.0f\n",n}' >> totals
    working=$(sed -n 's/.* working_output_bytes=\([0-9]*\).*/\1/p' merge.log)
    global=$(stat -c%s global.cells)
    [[ $working =~ ^[0-9]+$ && $working -ge $global ]] || fail 'invalid merge byte count'
    printf 'merge_intermediate_bytes=%s\nmerge_working_output_bytes=%s\n' "$((working - global))" "$working" >> totals
    for stratum in parent adapt; do
        prompt=$(od -An -N256 -v -w4 -tu1 "$data/$stratum-000000.bin" |
            awk 'NR==1&&$3!=1{exit 1} NR>1&&$3==1{exit 1} {printf "%s%d",NR==1?"":",",$1+256*$2} END{if(NR!=64)exit 1}')
        printf '%s\n' "$prompt" > "$stratum.prompt"
        "$bin/table" read table.bin 8 1 "$prompt" > "$stratum.cold"
        "$bin/replay" read table.bin 8 1 "$prompt" > "$stratum.cuda"
        cmp "$stratum.cold" "$stratum.cuda"
    done
    if [[ $mode == finite ]]; then
        "$bin/emit" "$data/oracle.tsv" "$attempt/oracle.events"
        "$bin/table" pack "$data/oracle.tsv" "$attempt/oracle.events" "$budget" "$attempt/oracle.table"
        cmp table.bin "$attempt/oracle.table"
    fi
)
seal "$final"
publish "$final" "$out/fit"
cp "$out/fit/SEALED" "$attempt/COMPLETE"
publish "$attempt/COMPLETE" "$out/COMPLETE"
printf 'complete=%s\n' "$out/fit"
