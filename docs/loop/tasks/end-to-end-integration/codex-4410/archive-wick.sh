#!/usr/bin/env bash
set -euo pipefail
umask 077

[[ $# == 2 && $2 =~ ^custody-[a-zA-Z0-9._-]+$ ]] || {
    echo 'usage: archive-wick.sh RUN_ROOT NEW_CUSTODY_NAME' >&2
    exit 2
}
root=$(realpath "$1")
runs=$(dirname "$root")
out="$root/run-v1"
raw="$root/run-v1-members.sha256"
release="$root/release-v1"
go="$release/GO.json"
fit="$release/FIT.md"
custody="$root/$2"
archive="$custody/fact-credit.tar.zst"
manifest="$custody/members.sha256"
source_dir=$(dirname "$(realpath "$0")")
signed_source="$source_dir/reconstruct-signed.rs"
unit_source='docs/loop/tasks/end-to-end-integration/codex-4410'
device="$root/device"
finite="$device/finite-v2"
panel="$root/panel-v1"
panel_source="$root/panel-source/$unit_source/panel"
earlier="$runs/codex-4407-wording-facts.33IsFLNm/release-v1/GO.json"
prior="$runs/codex-4408-crossed-facts.s1RaxY3d/release-v1/GO.json"
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
path(){ jq -er --arg key "$1" '.pins[$key].path' "$go"; }
pin(){ jq -er --arg key "$1" '.pins[$key].sha256' "$go"; }
prior_pin(){ jq -er --arg key "$2" '.pins[$key].path' "$1"; }
tokenizer=$(prior_pin "$prior" tokenizer)
editorial=$(dirname "$(prior_pin "$earlier" train_editor)")
prior_train=$(dirname "$(prior_pin "$prior" train_requests)")

[[ $(cat "$out/exit-code") == 0 && -s $out/ENDED && -s $out/STARTED ]]
pid=$(cat "$root/run-v1.pid")
[[ $pid =~ ^[0-9]+$ ]]
if [[ -r /proc/$pid/cmdline ]] && tr '\0' '\n' < "/proc/$pid/cmdline" | grep -Fxq "$out"; then
    echo 'recorded dispatcher is still running' >&2
    exit 1
fi
[[ $(findmnt -rn -o FSTYPE --target "$root") == zfs ]]
raw_bytes=$(du --apparent-size -s -B1 "$out" | cut -f1)
df -PB1 "$root" | awk -v need="$((raw_bytes * 3))" 'END {exit !($4 >= need)}'
[[ $(awk '{print $1}' "$out/SEALED") == "$(sha "$raw")" ]]
(cd "$out"; sha256sum --strict --quiet -c "$raw")
sha256sum --strict --quiet -c "$out/authorization.sha256"
for packet in "$panel" "$prior_train"; do
    (cd "$packet"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c members.sha256)
done
(cd "$editorial"; sha256sum --strict --quiet -c TRAIN-FROZEN.sha256)
(cd "$finite"; sha256sum --strict --quiet -c "$device/finite-v2.sha256")

mkdir "$custody"
findmnt -rn -o SOURCE,FSTYPE --target "$custody" > "$custody/filesystem.txt"
jq -er '.pins[] | .sha256+"  "+.path' "$go" > "$custody/pins.sha256"
sha256sum --strict --quiet -c "$custody/pins.sha256"
mapfile -t pins < <(jq -er '.pins[].path' "$go")
[[ ${#pins[@]} -gt 0 ]]
pin_count=${#pins[@]}
export PATH="$HOME/.cargo/bin:$PATH"
rustc --edition 2021 -O "$signed_source" -o "$custody/reconstruct-signed"

reconstruct() {
    local binary=$1 probes=$2 traces=$3 omission=$4 report=$5 n=$6
    test "$(wc -l < "$traces/rows.jsonl")" -eq "$n"
    jq -ecn --slurpfile rows "$traces/rows.jsonl" --slurpfile probes "$probes" \
        '$rows|map(.probe)==$probes' >/dev/null
    (
        cd "$traces"
        jq -er '.rows[]|.params_sha256+"  probe-"+("0000"+(.row|tostring))[-4:]+".params.i64le"' "$omission" |
            sha256sum --strict --quiet -c -
    )
    jq -ern --slurpfile rows "$traces/rows.jsonl" --slurpfile outcomes "$omission" '
        $outcomes[0].rows as $o |
        if ($rows|length)!=($o|length) then error("omission row length") else null end |
        $rows[] | . as $r | $o[.row] as $o |
        if .row!=$o.row or .probe.pair_id!=$o.pair or .probe.condition!=$o.condition or .probe.requested_slot!=$o.requested
            then error("omission identity mismatch") else . end |
        [.row, (.probe.input_ids|length), (.probe.source_indices_a|join(",")), (.probe.source_indices_b|join(",")),
         .probe.requested_slot, ($o.outcome.a.gradient_nonzero|join(",")), ($o.outcome.b.gradient_nonzero|join(",")),
         .parameter_file, .adjoint_file] | @tsv
    ' | "$binary" "$traces" | sha256sum | cut -d' ' -f1 > "$report"
}
reconstruct "$custody/reconstruct-signed" "$(path train)" "$out/train" "$out/train/omission.json" "$custody/train.signed.sha256" 36
reconstruct "$custody/reconstruct-signed" "$(path fixed)" "$out/fixed" "$out/fixed/omission.json" "$custody/fixed.signed.sha256" 12
reconstruct "$custody/reconstruct-signed" "$root/optimizer-fixture-v1/probes.jsonl" "$finite" \
    "$root/optimizer-fixture-v1/outcome.json" "$custody/finite.signed.sha256" 3

paths=(
    "$release" "$out" "$raw" "$root/run-v1.log" "$root/run-v1.pid"
    "$root/panel-source" "$root/optimizer-src" "$root/optimizer-fixture-v1"
    "$root/optimizer-build.log" "$root/panel-target/debug/v4-fact-credit-panel" "$panel"
    "$device/stage/$unit_source/device" "$device/stage/crates/uor-r4-native-vector"
    "$device/stage/third_party/cudarc-0.19.10" "$device/finite-v2" "$device/finite-v2.sha256" "$device/finite-v2.log"
    "$device/audit-observer-first" "$device/audit-observer-first.sh"
    "$device/audit-observer-v2" "$device/audit-observer.sh" "$device/audit-stock-v2"
    "$device/observer.cu" "$device/observer.patch" "$device/observer.sm89.cubin"
    "$device/nvcc.log" "$device/nvcc-v2.log" "$device/build.log"
    "$earlier" "$prior" "$tokenizer" "$editorial" "$prior_train"
    "$source_dir" "$custody/filesystem.txt" "$custody/pins.sha256"
    "$custody/train.signed.sha256" "$custody/fixed.signed.sha256" "$custody/finite.signed.sha256"
)
cd "$runs"
for source in "${paths[@]}" "${pins[@]}"; do
    [[ $source == "$runs/"* && -e $source ]]
    find -L "${source#"$runs/"}" -type f -print0
done | LC_ALL=C sort -zu > "$custody/files.nul"
while IFS= read -r -d '' file; do
    [[ $(realpath "$file") == "$runs/"* ]]
done < "$custody/files.nul"
xargs -0 sha256sum -- < "$custody/files.nul" > "$manifest"
relative_manifest=${manifest#"$runs/"}
tar --dereference --null --verbatim-files-from -cf - -T "$custody/files.nul" "$relative_manifest" |
    zstd -q -T2 -3 -o "$archive"
zstd -tq "$archive"

restore=$(mktemp -d "$custody/extract.XXXXXXXX")
restore_path(){ printf '%s/%s\n' "$restore" "${1#"$runs/"}"; }
zstd -dc "$archive" | tar -xf - -C "$restore"
members=$(wc -l < "$manifest")
cmp "$manifest" "$restore/$relative_manifest"
[[ $(find "$restore" -type f | wc -l) == $((members + 1)) ]]
(cd "$restore"; sha256sum --strict --quiet -c "$relative_manifest")
verify_absolute_manifest(){
    local check_file=$1 digest file
    while read -r digest file; do
        [[ $file == "$runs/"* && $digest == "$(sha "$(restore_path "$file")")" ]]
    done < "$(restore_path "$check_file")"
}
verify_absolute_manifest "$custody/pins.sha256"
verify_absolute_manifest "$out/authorization.sha256"
restored_run=$(restore_path "$out")
restored_raw=$(restore_path "$raw")
(
    cd "$restored_run"
    [[ $(awk '{print $1}' SEALED) == "$(sha "$restored_raw")" ]]
    sha256sum --strict --quiet -c "$restored_raw"
)
restored_panel=$(restore_path "$panel")
restored_panel_tools=$(restore_path "$panel_source")
(
    cd "$restored_panel"
    sha256sum --strict --quiet -c SEALED
    sha256sum --strict --quiet -c members.sha256
    jq -ne --slurpfile train train-probes.jsonl --slurpfile fixed fixed-target-probes.jsonl \
        --slurpfile annotations annotations.jsonl -f "$restored_panel_tools/verify.jq"
) > "$custody/fresh-panel-verified.json"
(
    cd "$(restore_path "$prior_train")"
    sha256sum --strict --quiet -c SEALED
    sha256sum --strict --quiet -c members.sha256
)
(cd "$(restore_path "$editorial")"; sha256sum --strict --quiet -c TRAIN-FROZEN.sha256)
(cd "$(restore_path "$finite")"; sha256sum --strict --quiet -c "$(restore_path "$device/finite-v2.sha256")")
CARGO_TARGET_DIR="$custody/panel-target" cargo build --locked --offline \
    --manifest-path "$restored_panel_tools/Cargo.toml" > "$custody/fresh-panel-build.log" 2>&1
"$custody/panel-target/debug/v4-fact-credit-panel" "$(restore_path "$tokenizer")" \
    "$(restore_path "$editorial/train.json")" "$(restore_path "$prior_train")" "$custody/fresh-panel"
diff -rq "$restored_panel" "$custody/fresh-panel"

rustc --edition 2021 -O "$(restore_path "$signed_source")" -o "$custody/reconstruct-signed-restored"
for cohort in train fixed; do
    n=36
    if [[ $cohort == fixed ]]; then n=12; fi
    reconstruct "$custody/reconstruct-signed-restored" "$(restore_path "$(path "$cohort")")" \
        "$restored_run/$cohort" "$restored_run/$cohort/omission.json" "$custody/$cohort.restored.signed.sha256" "$n"
    cmp "$(restore_path "$custody/$cohort.signed.sha256")" "$custody/$cohort.restored.signed.sha256"
done
reconstruct "$custody/reconstruct-signed-restored" "$(restore_path "$root/optimizer-fixture-v1/probes.jsonl")" \
    "$(restore_path "$finite")" "$(restore_path "$root/optimizer-fixture-v1/outcome.json")" "$custody/finite.restored.signed.sha256" 3
cmp "$(restore_path "$custody/finite.signed.sha256")" "$custody/finite.restored.signed.sha256"

printf '%s  %s\n' "$(sha "$archive")" "$(basename "$archive")" > "$custody/archive.sha256"
jq -n --arg archive "$archive" --arg sha256 "$(cut -d' ' -f1 "$custody/archive.sha256")" \
    --argjson bytes "$(stat -c %s "$archive")" --arg manifest "$relative_manifest" --arg manifest_sha "$(sha "$manifest")" \
    --argjson members "$members" --arg dataset "$(findmnt -rn -o SOURCE --target "$custody")" \
    --arg extracted "$restore" --arg utc "$(date -u +%FT%TZ)" --argjson pins "$pin_count" \
    --arg raw "$(sha "$raw")" --arg go "$(sha "$go")" --arg fit "$(sha "$fit")" --arg parent "$(pin parent)" \
    --arg start "$(cat "$out/STARTED")" --arg end "$(cat "$out/ENDED")" \
    --arg train "$(cat "$custody/train.restored.signed.sha256")" --arg fixed "$(cat "$custody/fixed.restored.signed.sha256")" \
    --arg finite "$(cat "$custody/finite.restored.signed.sha256")" '
    {schema:"uor-r4.4410-restore/1",
     wick:{path:$archive,sha256:$sha256,bytes:$bytes,manifest:$manifest,manifest_sha256:$manifest_sha,
           members_excluding_manifest:$members,filesystem:($dataset+" (ZFS)"),fresh_extraction:$extracted,
           verified_at_utc:$utc,verified_every_member:true,verified_go_pins:$pins,verified_dispatch_authorization:true,
           verified_raw_run_seal:true,panel_independent_verifier:true,panel_rebuild_byte_identical:true,
           signed_vectors_match_original:true,signed_span_nonzero_counts_match_gpu_receipts:true},
     runs:{started_utc:$start,ended_utc:$end,exit_code:0,raw_manifest_sha256:$raw},
     go_sha256:$go,fit_sha256:$fit,checkpoint_sha256:$parent,replayed_gpu:false,
     signed_readback:{word_order:"coordinate-major full, source A, source B, full minus A, full minus B; last frame batch uses requested/rival",
                      train:{rows:36,sha256:$train},fixed:{rows:12,sha256:$fixed},finite:{rows:3,sha256:$finite}}}
' > "$custody/verification.json"
chmod a-w "$archive" "$custody"/{archive.sha256,files.nul,filesystem.txt,members.sha256,pins.sha256,verification.json}
cat "$custody/verification.json"
