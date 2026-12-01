#!/usr/bin/env bash
set -euo pipefail
umask 077

[[ $# == 2 ]] || { echo 'usage: archive-wick.sh RUN_ROOT NEW_CUSTODY_NAME' >&2; exit 2; }
root=$(realpath "$1")
[[ $2 =~ ^[a-zA-Z0-9._-]+$ && $2 != . && $2 != .. ]]
runs=$(dirname "$root")
unit=$(basename "$root")
prior="$runs/codex-4406-native-answer-fit.6sW4mgan"
carry="$runs/codex-4404-carry-question.lZ8zI7Zr"
held_final="$runs/codex-4407-held-editor.or3Pph54"
held_earlier="$runs/codex-4407-held-editor.GAZnZ1kN"
out="$root/run-v1"
release="$root/release-v1"
go="$release/GO.json"
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
pin(){ jq -er --arg key "$1" '.pins[$key].sha256' "$go"; }
path(){ jq -er --arg key "$1" '.pins[$key].path' "$go"; }
parent_arm="$carry/custody-v1/carry-question.tar.zst"
prior_arm="$prior/custody-v1/native-answer-fit.tar.zst"
patch="$prior/release/allow-fit.patch"
custody="$root/$2"

[[ $(cat "$out/exit-code") == 0 && -s $out/ENDED ]]
pid=$(cat "$root/run-v1.pid")
[[ $pid =~ ^[0-9]+$ ]]
if [[ -r /proc/$pid/cmdline ]] && tr '\0' '\n' < "/proc/$pid/cmdline" | grep -Fxq "$out"; then
 echo 'recorded dispatcher is still running' >&2
 exit 1
fi
(cd "$out"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c ../run-v1-members.sha256)
sha256sum --strict --quiet -c "$out/authorization.sha256"
jq -er '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$go" | sha256sum --strict --quiet -c -
for packet in "$root/train-v1" "$root/eval-v1" "$held_final" "$held_earlier"; do
 (cd "$packet"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c members.sha256)
done
[[ $(sha "$parent_arm") == f7c1127ab91a6ff36fe65b48458711eb4f974a665bb652a7efb5bef5e3ace000 ]]
[[ $(sha "$prior_arm") == 98f83b32a6c572a0187acfd13dda9f2a7373e798f4255f618f814160110e0a1d ]]
[[ $(sha "$(path differential_custody)") == 4b0da34c71366b38705ef05e3ba0dbc8c9d190359b31418980d3803b1a3a5d61 ]]

mkdir "$custody"
df -T "$custody" > "$custody/filesystem.txt"
rg -q ' zfs ' "$custody/filesystem.txt"
archive="$custody/wording-facts.tar.zst"
manifest="$custody/members.sha256"
paths=(
 "$release" "$root/FIT.md" "$out" "$root/run-v1.log" "$root/run-v1.pid" "$root/run-v1-members.sha256"
 "$root/train-v1" "$root/eval-v1" "$root/editorial" "$held_final" "$held_earlier"
 "$root/grader-finite-v1" "$root/grader-finite-v1-members.sha256"
 "$prior_arm" "$parent_arm" "$patch" "$prior/release-v2/source.tar"
 "$prior/features-source" "$prior/audit-source" "$carry/client-source"
 "$custody/filesystem.txt" "$(realpath "$0")"
)
mapfile -t pins < <(jq -er '.pins[].path' "$go")
cd "$runs"
{
 for source in "${paths[@]}" "${pins[@]}"; do
  [[ $source == "$runs/"* && -e $source ]]
  # Some original source stages use links into the pinned 4404 source tree.
  while IFS= read -r -d '' link; do
   [[ $(realpath "$link") == "$runs/"* ]]
  done < <(find "${source#"$runs/"}" -type l -print0)
  find -L "${source#"$runs/"}" -type f -print0
 done
} | LC_ALL=C sort -zu > "$custody/files.nul"
xargs -0 sha256sum -- < "$custody/files.nul" > "$manifest"
tar --dereference --null --verbatim-files-from -cf - -T "$custody/files.nul" "${manifest#"$runs/"}" | zstd -q -T1 -10 -o "$archive"
restore=$(mktemp -d "$custody/extract.XXXXXXXX")
zstd -tq "$archive"
zstd -dc "$archive" | tar -xf - -C "$restore"
relative_manifest=${manifest#"$runs/"}
cmp "$manifest" "$restore/$relative_manifest"
member_count=$(wc -l < "$manifest")
[[ $(find "$restore" -type f | wc -l) == $((member_count + 1)) ]]
(cd "$restore"; sha256sum --strict --quiet -c "$relative_manifest")
(
 cd "$restore/$unit/run-v1"
 read -r sealed_sha _ < SEALED
 [[ $sealed_sha == "$(sha ../run-v1-members.sha256)" ]]
 sha256sum --strict --quiet -c ../run-v1-members.sha256
)
local_archive(){ printf '%s/%s\n' "$restore" "${1#"$runs/"}"; }
while IFS=$'\t' read -r expected pinned_path; do
 [[ $expected == "$(sha "$(local_archive "$pinned_path")")" ]]
done < <(jq -er '.pins[]|[.sha256,.path]|@tsv' "$go")
restored_parent=$(local_archive "$(path parent)")
[[ $(sha "$restored_parent") == "$(pin parent)" ]]
[[ $(tar --zstd -xOf "$(local_archive "$parent_arm")" dependency-inputs/band1 | sha256sum | cut -d' ' -f1) == "$(pin parent)" ]]
[[ $(tar --zstd -xOf "$(local_archive "$prior_arm")" release/allow-fit.patch | sha256sum | cut -d' ' -f1) == "$(sha "$patch")" ]]

# Sample post-extraction provenance for every model without printing private rows.
for arm in frozen repeated diverse; do
 dir="$restore/$unit/run-v1/$arm"
 model_sha=$(pin parent)
 if [[ $arm != frozen ]]; then
   model_sha=$(sha "$dir/fit/checkpoint.bin")
   jq -e --arg model "$model_sha" --arg parent "$(pin parent)" '
      .output_sha256 == $model and .input_sha256 == $parent and .frozen_bytes_verified
   ' "$dir/fit/summary.json" >/dev/null
 fi
 jq -e --arg model "$model_sha" --arg tok "$(pin tokenizer)" '
    .checkpoint_sha256 == $model and .tokenizer_sha256 == $tok
 ' "$dir/ordinary/manifest.json" >/dev/null
 jq -e --arg model "$model_sha" --arg capture "$(sha "$dir/ordinary/capture.jsonl")" '
    .checkpoint_sha256 == $model and .ordinary_capture_sha256 == $capture and
    .rows == 64 and .stock_self_fed_cuda_matches
 ' "$dir/parity.json" >/dev/null
 jq -e --arg model "$model_sha" --arg tape "$(sha "$dir/conditional/features.jsonl")" '
    .checkpoint_sha256 == $model and .feature_tape_sha256 == $tape and
    (.teacher | length) == 144 and .all_gpu_feature_words_state_and_winners_match
 ' "$dir/conditional/teacher.json" >/dev/null
done

printf '%s  %s\n' "$(sha "$archive")" "$(basename "$archive")" > "$custody/archive.sha256"
jq -n --arg archive "$archive" --arg archive_sha "$(sha "$archive")" \
    --argjson archive_bytes "$(stat -c %s "$archive")" --arg manifest "$relative_manifest" \
    --arg manifest_sha "$(sha "$manifest")" --argjson members "$member_count" \
    --arg verified "$(date -u +%FT%TZ)" --arg go "$(sha "$go")" \
    --arg fit "$(sha "$root/FIT.md")" --arg order "$(pin order)" \
    --arg raw_manifest "$(sha "$root/run-v1-members.sha256")" --arg parent "$(pin parent)" \
    --arg parent_chain "$(sha "$parent_arm")" --arg prior_chain "$(sha "$prior_arm")" \
    --arg tool_chain "$(pin differential_custody)" --arg wrapper "$(sha "$patch")" \
    --arg held_final "$(sha "$held_final/members.sha256")" \
    --arg held_earlier "$(sha "$held_earlier/members.sha256")" '
  {schema:"uor-r4.4407-restore/1", wick:{path:$archive,sha256:$archive_sha,bytes:$archive_bytes,
    manifest:$manifest,manifest_sha256:$manifest_sha,members_excluding_manifest:$members,
    filesystem:"plexpool/uor-r4-corpus (ZFS)",verified_at_utc:$verified,verified_every_member:true,
    verified_raw_run_nested_manifest:true,verified_parent_and_wrapper_from_nested_archives:true,
    verified_sample_model_capture_teacher_parity:true},
   go_sha256:$go,fit_sha256:$fit,order_sha256:$order,raw_run_manifest_sha256:$raw_manifest,
   parent_checkpoint_sha256:$parent,parent_archive_sha256:$parent_chain,
   prior_run_archive_sha256:$prior_chain,v4_differential_archive_sha256:$tool_chain,
   allow_fit_patch_sha256:$wrapper,held_editor_manifest_sha256:$held_final,
   superseded_editor_manifest_sha256:$held_earlier}
' > "$custody/verification.json"
chmod a-w "$archive" "$custody"/{archive.sha256,files.nul,filesystem.txt,members.sha256,verification.json}
cat "$custody/verification.json"
