#!/usr/bin/env bash
set -euo pipefail
umask 077

[[ $# == 2 && $2 =~ ^[a-zA-Z0-9._-]+$ && $2 != . && $2 != .. ]] || {
    echo 'usage: archive-wick.sh RUN_ROOT NEW_CUSTODY_NAME' >&2
    exit 2
}
root=$(realpath "$1")
runs=$(dirname "$root")
unit=$(basename "$root")
out="$root/run-v1"
release="$root/release-v1"
go="$release/GO.json"
fit="$release/FIT.md"
raw="$root/run-v1-members.sha256"
custody="$root/$2"
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
pin(){ jq -er --arg key "$1" '.pins[$key].sha256' "$go"; }
path(){ jq -er --arg key "$1" '.pins[$key].path' "$go"; }

[[ $(cat "$out/exit-code") == 0 && -s $out/ENDED ]]
pid=$(cat "$root/run-v1.pid")
[[ $pid =~ ^[0-9]+$ ]]
if [[ -r /proc/$pid/cmdline ]] && tr '\0' '\n' < "/proc/$pid/cmdline" | grep -Fxq "$out"; then
    echo 'recorded dispatcher still running' >&2
    exit 1
fi
[[ $(findmnt -n -o FSTYPE --target "$root") == zfs ]]
df -PB1 "$root" | awk 'END {exit !($4 >= 2000000000)}'
(cd "$out"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c "$raw")
sha256sum --strict --quiet -c "$out/authorization.sha256"

fitter=$(dirname "$(path trainer)")
capture=$(dirname "$(path observer)")
previous_go=$(path previous_go)
previous=$(dirname "$(dirname "$previous_go")")
previous_archive="$previous/custody-v1/crossed-facts.tar.zst"
previous_path(){ jq -er --arg key "$1" '.pins[$key].path' "$previous_go"; }
earlier=$(dirname "$(previous_path prior_projection)")
earlier_go="$(dirname "$earlier")/release-v1/GO.json"
earlier_editor=$(jq -er .pins.held_editor.path "$earlier_go")
train_editor=$(jq -er .pins.train_editor.path "$earlier_go")
stock_base=$(dirname "$(dirname "$(path stock)")")
stock_source="$stock_base/device-source-v2/docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/src"
negative=$(awk '{print $2}' "$root/audit-evidence/rejected-v3-retry/decoded/cubin.sha256")
held_verify="$root/held-verification-v1"
readback="$root/readback-stage.QMan0aEZ"
packets=("$root/held-editor-v1" "$root/held-eval-v1" "$held_verify" "$previous/train-v1" "$previous/eval-v1"
         "$previous/held-editor-v1" "$earlier" "$(dirname "$earlier_editor")")
for packet in "${packets[@]}"; do
    (cd "$packet"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c members.sha256)
done
(cd "$(dirname "$train_editor")"; sha256sum --strict --quiet -c TRAIN-FROZEN.sha256)
sha256sum --strict --quiet -c "$(path capture_manifest)"
sha256sum --strict --quiet -c "$held_verify/tools.sha256"
sha256sum --strict --quiet -c "$fitter/build-v2.sha256"
[[ $(sha "$previous_archive") == 0c4f7febefeed6f3d50090f485e851d80a700b184e443fa6ceb7d5a0be71be82 ]]

mkdir "$custody"
df -T "$custody" > "$custody/filesystem.txt"
archive="$custody/final-pkm.tar.zst"
manifest="$custody/members.sha256"
paths=(
    "$release" "$out" "$raw" "$root/run-v1.log" "$root/run-v1.pid" "$root/audit-evidence" "$root/audit-src"
    "$root/non-author-review.RFdWho14" "${packets[@]}" "$(dirname "$train_editor")" "$earlier_go"
    "$(previous_path panel)" "$(previous_path panel_source)" "$(previous_path grader_source)"
    "$previous_archive" "$previous/custody-v1/archive.sha256" "$previous/custody-v1/members.sha256"
    "$stock_source/butterfly_kernels_v4.cu" "$stock_source/cuda_backend.rs" "$negative"
    "$fitter/stage" "$fitter/audit-v2" "$fitter/finite-v2" "$fitter/audit-stock.sh" "$fitter/stock-rebuild.sm89.cubin"
    "$fitter/build.log" "$fitter/build-v2.log" "$fitter/build-v2.sha256" "$fitter/finite-v2.log"
    "$fitter/mismatched-checkpoint-stderr.log" "$fitter/mismatched-tape-stderr.log"
    "$capture/crates" "$capture/docs" "$capture/third_party" "$capture/finite-v1" "$capture/scan-stock" "$capture/scan-observer"
    "$capture/stock.cu" "$capture/tail-pkm.cu" "$capture/scan.sh" "$capture/sm89-allowed.txt" "$capture/finite-wick.sh"
    "$capture/fit-support.sh" "$capture/fit-support.jq" "$capture/optimizer-support-v1.json" "$capture/optimizer-support-v2.json"
    "$readback/crates" "$readback/docs" "$readback/finite" "$readback/finite-v2" "$readback/target/release/v4-pkm-reply-readback"
    "$(realpath "$0")" "$custody/filesystem.txt"
)
jq -er '.pins[] | .sha256+"  "+.path' "$go" > "$custody/pins.sha256"
sha256sum --strict --quiet -c "$custody/pins.sha256"
paths+=("$custody/pins.sha256")
mapfile -t pins < <(jq -er '.pins[].path' "$go")
mapfile -t build_members < <(awk '{print $2}' "$fitter/build-v2.sha256")
cd "$runs"
for source in "${paths[@]}" "${pins[@]}" "${build_members[@]}"; do
    [[ $source == "$runs/"* && -e $source ]]
    find -L "${source#"$runs/"}" -type f -print0
done | LC_ALL=C sort -zu > "$custody/files.nul"
while IFS= read -r -d '' file; do
    [[ $(realpath "$file") == "$runs/"* ]]
done < "$custody/files.nul"
xargs -0 sha256sum -- < "$custody/files.nul" > "$manifest"
relative_manifest=${manifest#"$runs/"}
tar --dereference --null --verbatim-files-from -cf - -T "$custody/files.nul" "$relative_manifest" | zstd -q -T2 -8 -o "$archive"
zstd -tq "$archive"
restore=$(mktemp -d "$custody/extract.XXXXXXXX")
zstd -dc "$archive" | tar -xf - -C "$restore"
member_count=$(wc -l < "$manifest")
cmp "$manifest" "$restore/$relative_manifest"
[[ $(find "$restore" -type f | wc -l) == $((member_count + 1)) ]]
(cd "$restore"; sha256sum --strict --quiet -c "$relative_manifest")
restored(){ printf '%s/%s\n' "$restore" "${1#"$runs/"}"; }
verify_absolute_manifest(){
    while IFS=$'\t' read -r digest file; do
        [[ $file == "$runs/"* && $digest == "$(sha "$(restored "$file")")" ]]
    done < <(awk '{print $1 "\t" $2}' "$(restored "$1")")
}
verify_absolute_manifest "$custody/pins.sha256"
verify_absolute_manifest "$out/authorization.sha256"
verify_absolute_manifest "$(path capture_manifest)"
verify_absolute_manifest "$held_verify/tools.sha256"
verify_absolute_manifest "$fitter/build-v2.sha256"
restored_run=$(restored "$out")
(
    cd "$restored_run"
    read -r seal _ < SEALED
    [[ $seal == "$(sha "$(restored "$raw")")" ]]
    sha256sum --strict --quiet -c "$(restored "$raw")"
)
for packet in "${packets[@]}"; do
    (cd "$(restored "$packet")"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c members.sha256)
done
(cd "$(restored "$(dirname "$train_editor")")"; sha256sum --strict --quiet -c TRAIN-FROZEN.sha256)
zstd -tq "$(restored "$previous_archive")"
prior_parent=${runs}/$(basename "$previous")/run-v1/crossed/fit/checkpoint.bin
[[ $(tar --zstd -xOf "$(restored "$previous_archive")" "${prior_parent#"$runs/"}" | sha256sum | cut -d' ' -f1) == "$(pin parent)" ]]

for arm in frozen head pkm; do
    dir="$restored_run/$arm"
    model_sha=$(pin parent)
    if [[ $arm != frozen ]]; then
        model_sha=$(sha "$dir/fit/checkpoint.bin")
        jq -e --arg model "$model_sha" --arg parent "$(pin parent)" '
            .checkpoint_sha256 == $model and .parent_sha256 == $parent and .frozen_serialized_bytes_and_moments
            and .supervised_original_ids == 27648 and .optimizer_steps == 256
        ' "$dir/fit/summary.json" >/dev/null
    fi
    jq -e --arg model "$model_sha" --arg tok "$(pin tokenizer)" '
        .checkpoint_sha256 == $model and .tokenizer_sha256 == $tok
    ' "$dir/ordinary/manifest.json" >/dev/null
    jq -e --arg model "$model_sha" --arg capture "$(sha "$dir/ordinary/capture.jsonl")" '
        .checkpoint_sha256 == $model and .ordinary_capture_sha256 == $capture
        and .rows == 88 and .stock_self_fed_cuda_matches
    ' "$dir/free-parity.json" >/dev/null
    jq -e --arg model "$model_sha" --arg tape "$(sha "$dir/train-trace.jsonl")" '
        .checkpoint_sha256 == $model and .physical_sha256 == $tape and .rows == 108 and .original_id_carry_shift_match
    ' "$dir/train-parity.json" >/dev/null
done

packet="$(dirname "$(restored "$(path truth)")")"
"$(restored "$(previous_path panel)")" eval "$(restored "$(path tokenizer)")" \
    "$(restored "$train_editor")" "$(restored "$previous/train-v1")" "$(restored "$earlier")" \
    "$(restored "$earlier_editor")" "$(restored "$(path held_editor)")" "$(pin held_editor)" "$custody/reassembled-held" \
    > "$custody/reassembly.log"
diff -rq "$packet" "$custody/reassembled-held"
"$(restored "$(path grader)")" "$custody/reassembled-held" 32 "$restored_run/frozen/ordinary" \
    "$restored_run/head/ordinary" "$restored_run/pkm/ordinary" "$custody/regraded.json"
cmp "$custody/regraded.json" "$restored_run/prior-grader-labels.json"
jq -f "$(restored "$(path grade_labels)")" "$custody/regraded.json" > "$custody/regraded-labeled.json"
cmp "$custody/regraded-labeled.json" "$restored_run/grade.json"

printf '%s  %s\n' "$(sha "$archive")" "$(basename "$archive")" > "$custody/archive.sha256"
jq -n --arg archive "$archive" --arg sha256 "$(sha "$archive")" --argjson bytes "$(stat -c %s "$archive")" \
    --arg manifest "$relative_manifest" --arg manifest_sha "$(sha "$manifest")" --argjson members "$member_count" \
    --arg dataset "$(findmnt -n -o SOURCE --target "$custody")" --arg restored "$restore" --arg utc "$(date -u +%FT%TZ)" \
    --arg go "$(sha "$go")" --arg fit "$(sha "$fit")" --arg order "$(pin order)" --arg parent "$(pin parent)" \
    --arg raw "$(sha "$raw")" --arg prior "$(sha "$previous_archive")" --arg capture "$(pin capture_manifest)" \
    --arg held "$(pin held_manifest)" --arg start "$(cat "$out/STARTED")" --arg end "$(cat "$out/ENDED")" '
    {schema:"uor-r4.4409-restore/1",wick:{path:$archive,sha256:$sha256,bytes:$bytes,manifest:$manifest,
        manifest_sha256:$manifest_sha,members_excluding_manifest:$members,filesystem:($dataset+" (ZFS)"),
        fresh_extraction:$restored,verified_at_utc:$utc,verified_every_member:true,
        verified_go_pins_and_nested_manifests:true,verified_train_and_ordinary_parity_links:true,
        held_reassembly_byte_identical:true,ordinary_regrade_byte_identical:true},
        go_sha256:$go,fit_sha256:$fit,order_sha256:$order,parent_checkpoint_sha256:$parent,
        raw_run_manifest_sha256:$raw,previous_archive_sha256:$prior,finite_capture_manifest_sha256:$capture,
        held_manifest_sha256:$held,run_started_utc:$start,run_ended_utc:$end,run_exit_code:0}
' > "$custody/verification.json"
chmod a-w "$archive" "$custody"/{archive.sha256,files.nul,filesystem.txt,members.sha256,pins.sha256,verification.json}
cat "$custody/verification.json"
