#!/usr/bin/env bash
# Seal and read back the bounded private archive only after the measured stages finish.
set -euo pipefail
umask 077
[[ $# == 7 ]] || { echo 'usage: custody.sh UNIT_RUN EVAL_DIR ATTRIBUTION_DIR DIVERGENCE_DIR TIMING_DIR SOURCE_DIR NEW_ARCHIVE_DIR' >&2; exit 64; }
[[ $(hostname -s) == wick ]]
dataset=plexpool/uor-r4-corpus
mount=/mnt/plexpool/uor-r4-corpus
repo=caseyallard/uor-r4-store
hf_path=results/codex/20261128-4381-full-count-fit/full-count-fit.tar.zst
snapshot_name=codex-4381-full-count-fit
hold=codex-4381-custody
archive=full-count-fit.tar.zst
hf=$HOME/.local/bin/hf
unit=$(realpath -e -- "$1")
eval_dir=$(realpath -e -- "$2")
attribution=$(realpath -e -- "$3")
divergence=$(realpath -e -- "$4")
timing=$(realpath -e -- "$5")
source=$(realpath -e -- "$6")
destination=$(realpath -m -- "$7")
measured="$unit/full-fit"
fit="$measured/fit"
reachability="$unit/fresh-build.rTvrYCh3/reachability.IAUF9Vrx"

for dir in "$unit" "$eval_dir" "$attribution" "$divergence" "$timing" "$source"; do
    [[ "$dir" == "$mount/runs/"* && -d "$dir" ]]
done
[[ "$destination" == "$mount/archives/"* ]]
[[ "$(findmnt -n -o SOURCE -T "$(dirname "$destination")")" == "$dataset" ]]
[[ -s "$measured/COMPLETE" && -s "$eval_dir/COMPLETE" && -s "$attribution/summary.json" ]]
[[ -s "$unit/full.time" && -s "$source/source.sha256" ]]
[[ -s "$divergence/summary.json" && -s "$timing/members.sha256" && -e "$timing/COMPLETE" ]]
cmp "$measured/COMPLETE" "$fit/SEALED"
fit_pin=$(<"$fit/SEALED")
sha() { sha256sum "$1" | cut -d' ' -f1; }
pin() { printf '%s  %s\n' "$1" "$2" | sha256sum --strict --status -c -; }
relative() { realpath --relative-to="$mount" "$1"; }
timing_relative_manifest() {
    awk -v root="$timing/" '
        { name=substr($0,67)
          if(index(name,root)!=1 || substr(name,length(root)+1) !~ /^[a-zA-Z0-9._-]+$/) exit 1
          print substr($0,1,66) substr(name,length(root)+1); n++ }
        END { if(n!=10) exit 1 }
    ' "$1"
}
eval_pin=$(sha "$eval_dir/members.sha256")
source_pin=$(sha "$source/source.sha256")
pin "$fit_pin" "$fit/members.sha256"
(cd "$source" && sha256sum --strict --status -c source.sha256)
(cd "$eval_dir" && sha256sum --strict --status -c members.sha256)
(cd "$attribution" && sha256sum --strict --status -c sources.sha256)
(cd "$divergence" && sha256sum --strict --status -c sources.sha256)
(cd "$timing" && timing_relative_manifest members.sha256 | sha256sum --strict --status -c -)
timing_pin=$(sha "$timing/members.sha256")
cmp "$timing/source.sha256" "$source/timing-instrument/source.sha256"
jq -e --arg pin "$eval_pin" --arg source "$(sha "$timing/source.sha256")" '
    .schema=="uor-r4.4381-warm-serving-timing/1" and .comparison_members_sha256==$pin
    and .source_manifest_sha256==$source and .cap==128
    and (.rows|group_by(.arm)|map(length))==[12,12,12]
' "$timing/timing.json" >/dev/null
timing_logical=$(find "$timing" -type f -printf '%s\n' | awk '{n+=$1} END{printf "%.0f",n}')
(( timing_logical <= 8388608 )) || { echo 'unexpected timing-stage member footprint' >&2; exit 1; }
jq -e '.rows==178 and (.classes|values|add)==178' "$attribution/summary.json" >/dev/null
jq -e '.suffix.overall.replies==178 and .v3_zero.overall.replies==178 and .v3_paired.overall.replies==178 and .v3_gpu_evidence=="fresh-wick" and .v3_cold_replayed==true' "$eval_dir/comparison.json" >/dev/null
test "$(find "$measured/shards" -mindepth 1 -maxdepth 1 -type d | wc -l)" -eq 3084
test -z "$(find "$eval_dir" "$attribution" "$divergence" "$timing" "$source" ! -type d ! -type f -print -quit)"
mkdir -- "$destination"
cd -- "$destination"
pin "$source_pin" "$source/source.sha256"
mkdir -p packet/{deployed,fit/shard-seals,input,upstream}
cp -- "$fit/"{table.bin,tokenizer.json,manifest.json} packet/deployed/
cp -- "$measured/"{COMPLETE,identity,progress} packet/fit/
cp -- "$unit/"{GO,full.time,full.stdout,full.stderr,launch.sh,full-fit-measurement.tsv,verify-and-pin-fit.sh} packet/fit/
while IFS= read -r -d '' file; do
    cp -- "$file" packet/fit/
done < <(find "$fit" -mindepth 1 -maxdepth 1 -type f \
    ! -name 'global.cells' ! -name 'table.bin' ! -name 'tokenizer.json' ! -name 'manifest.json' -print0)
for shard in "$measured"/shards/*; do
    name=${shard##*/}
    mkdir "packet/fit/shard-seals/$name"
    cp -- "$shard/"{SEALED,members.sha256} "packet/fit/shard-seals/$name/"
done
cp -- "$unit/input/"{inventory.sha256,sources.sha256,sources.verified,validation.txt} packet/input/
cp -- "$unit/input/pilot/"{SHA256SUMS,orders.tsv} packet/input/
mkdir -- packet/{evaluation,attribution,divergence}
for member in COMPLETE FIT-EVAL.md GO-EVAL.json comparison.json calibration.stdout device.csv original-role-check.json \
    go-check.log deployed-check.log intake.log preflight-memory.csv count-and-comparison.time; do
    cp -- "$eval_dir/$member" packet/evaluation/
done
cp -- "$eval_dir/members.sha256" packet/evaluation/raw.members.sha256
for arm in zero paired; do
    mkdir "packet/evaluation/$arm"
    cp -- "$eval_dir/$arm/"{gpu.time,cold.time,historical-rows-comparison} "packet/evaluation/$arm/"
    cp -- "$eval_dir/$arm/gpu/report.json" "packet/evaluation/$arm/physical.json"
    cp -- "$eval_dir/$arm/cold/report.json" "packet/evaluation/$arm/ordinary.json"
done
mkdir packet/evaluation/rows
for arm in v3-zero v3-paired suffix; do
    cp -- "$eval_dir/score/$arm/rows.jsonl" "packet/evaluation/rows/$arm.jsonl"
done
cp -- "$eval_dir/score/suffix/openings.tsv" packet/evaluation/rows/
cp -- "$attribution/"{openings.tsv,summary.json,sources.sha256} packet/attribution/
cp -- "$divergence/"{decisions.tsv,summary.json,sources.sha256} packet/divergence/
cp -a -- "$timing" packet/timing
mkdir packet/timing-attempts
for log in "$unit"/timing*.stderr; do
    if [[ -s "$log" ]]; then cp -- "$log" packet/timing-attempts/; fi
done
timing_relative_manifest "$timing/members.sha256" > packet/timing/members-rel.sha256
for file in "$unit"/eval.{time,stderr,stdout}; do
    if [[ -f "$file" ]]; then cp -- "$file" packet/evaluation/; fi
done
cp -a -- "$source" packet/source
cp -- "$unit/eval-stage/preflight-final.log" packet/upstream/evaluation-preflight.log

weights="$mount/runs/20261128-codex-matched-human-weights"
intake="$weights/zero/intake"
tape_pin=04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072
roles_pin=23ee79414e0b8dca87cd3c81df8e71e2d5077973908f2ee77afac4b8cfffc92c
pin "$tape_pin" "$intake/train.jsonl"
pin "$roles_pin" "$intake/role-and-source.jsonl"
# Record the resolved Wick locations so the snapshot can restore them without live symlinks.
mkdir packet/upstream/endpoints
for arm in zero paired; do
    upstream="$weights/$arm/received/verified/matched-human-weights"
    checkpoint="$upstream/train/steps/0089/model.uorbfy03"
    mkdir "packet/upstream/endpoints/$arm"
    cp -- "$upstream/"{device.csv,members.sha256} "packet/upstream/endpoints/$arm/"
    cp -- "$upstream/eval/report.json" "packet/upstream/endpoints/$arm/"
    printf '%s\t%s\n' "$(relative "$checkpoint")" "$(sha "$checkpoint")" >> packet/upstream/checkpoints.tsv
done
for file in train.jsonl role-and-source.jsonl matched-human-eval serving.sm89.cubin; do
    path=$(realpath -e -- "$intake/$file")
    printf '%s\t%s\n' "$(relative "$path")" "$(sha "$path")" >> packet/upstream/pinned-inputs.tsv
done
while read -r sha_pin original; do
    path=$(realpath -e -- "$original")
    [[ "$path" == "$mount/runs/"* ]]
    printf '%s\t%s\n' "$(relative "$path")" "$sha_pin" >> packet/upstream/training-source-files.tsv
done < "$unit/input/sources.sha256"
for binary in "$unit/eval-stage/target/release/fullfit-training-reply-eval" "$unit/chat-build-p4/uor-chat"; do
    [[ -f "$binary" ]]
    cp -- "$binary" packet/upstream/
done
jq -r '"\(.scorer_sha256)  fullfit-training-reply-eval\n\(.ordinary_count_sha256)  uor-chat"' packet/evaluation/GO-EVAL.json |
    (cd packet/upstream && sha256sum --strict --status -c -)

logical_bytes() { find "$1" -type f -printf '%s\n' | awk '{n+=$1} END {printf "%.0f", n}'; }
bytes() { stat -c '%s' "$1"; }
footprint() {
    local files_bytes allocated
    files_bytes=$(logical_bytes "$2")
    allocated=$(du -s -B1 "$2" | cut -f1)
    printf '%s\t%s\t%s\n' "$1" "$files_bytes" "$allocated"
}
{
    printf 'scope\tregular_file_logical_bytes\tallocated_bytes\n'
    footprint raw_fit "$measured"
    footprint raw_shards "$measured/shards"
    printf 'raw_global\t%s\t%s\n' "$(bytes "$fit/global.cells")" "$(du -B1 "$fit/global.cells" | cut -f1)"
    footprint raw_train_input "$unit/input/pilot"
    footprint fresh_evaluation "$eval_dir"
    footprint retention_attribution "$attribution"
    footprint first_divergence "$divergence"
    footprint portable_timing "$timing"
    footprint compact_payload_before_footprint_and_seal packet
} > footprint.tsv
mv -- footprint.tsv packet/footprint.tsv
{
    printf 'fit\t%s\t%s\n' "$(relative "$fit")" "$fit_pin"
    printf 'evaluation\t%s\t%s\n' "$(relative "$eval_dir")" "$eval_pin"
    printf 'input\t%s\t%s\n' "$(relative "$unit/input")" "$(sha "$unit/input/inventory.sha256")"
    printf 'attribution\t%s\t%s\n' "$(relative "$attribution")" "$(sha "$attribution/sources.sha256")"
    printf 'divergence\t%s\t%s\n' "$(relative "$divergence")" "$(sha "$divergence/sources.sha256")"
    printf 'timing\t%s\t%s\n' "$(relative "$timing")" "$timing_pin"
    printf 'source\t%s\t%s\n' "$(relative "$source")" "$source_pin"
    printf 'static_reachability\t%s\t%s\n' "$(relative "$reachability")" "$(sha "$reachability/receipt.sha256")"
} > packet/wick-roots.tsv
(
    cd packet
    find . -type f ! -name PACKET.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > PACKET.sha256
    sha256sum --strict --status -c PACKET.sha256
)
packet_pin=$(sha packet/PACKET.sha256)
packet_files=$(wc -l < packet/PACKET.sha256)
tar --hard-dereference -C packet -cf - . | zstd -T2 -8 --stdout > "$archive"
chmod 400 "$archive"
size=$(bytes "$archive")
printf '%s\n' "$size" > compressed-bytes
(( size <= 33554432 )) || { echo "private compact packet exceeds 32 MiB" >&2; exit 1; }
digest=$(sha "$archive")
printf '%s  %s\n' "$digest" "$archive" > archive.sha256

sudo -n zfs snapshot "$dataset@$snapshot_name"
sudo -n zfs hold "$hold" "$dataset@$snapshot_name"
zfs holds -H "$dataset@$snapshot_name" | awk -v tag="$hold" '$2==tag {seen=1} END {exit !seen}'
guid=$(zfs get -Hp -o value guid "$dataset@$snapshot_name")
snap="$mount/.zfs/snapshot/$snapshot_name"
snap_archive="$snap/$(relative "$destination")/$archive"
pin "$digest" "$snap_archive"
snap_fit="$snap/$(relative "$fit")"
snap_eval="$snap/$(relative "$eval_dir")"
snap_unit="$snap/$(relative "$unit")"
snap_attr="$snap/$(relative "$attribution")"
snap_divergence="$snap/$(relative "$divergence")"
snap_timing="$snap/$(relative "$timing")"
pin "$fit_pin" "$snap_fit/members.sha256"
(cd "$snap_fit" && sha256sum --strict --status -c members.sha256)
pin "$eval_pin" "$snap_eval/members.sha256"
(cd "$snap_eval" && sha256sum --strict --status -c members.sha256)
pin "$(sha "$attribution/sources.sha256")" "$snap_attr/sources.sha256"
pin "$(sha "$divergence/sources.sha256")" "$snap_divergence/sources.sha256"
# Absolute references belong to other sealed stages already checked separately above.
for supplemental in "$snap_attr" "$snap_divergence"; do
    (cd "$supplemental" &&
        awk '$2=="queries.tsv" || $2=="summary.json" || $2=="decisions.tsv" || $2=="openings.tsv" {print; n++}
             END {if(n!=3) exit 1}' sources.sha256 | sha256sum --strict --status -c -)
done
pin "$timing_pin" "$snap_timing/members.sha256"
(cd "$snap_timing" && timing_relative_manifest members.sha256 | sha256sum --strict --status -c -)
(cd "$snap_unit/input" && sha256sum --strict --status -c inventory.sha256)
(cd "$snap_unit/input/pilot" && sha256sum --strict --status -c SHA256SUMS)
(cd "$snap/$(relative "$reachability")" && sha256sum --strict --status -c receipt.sha256)
for shard in "$snap_unit"/full-fit/shards/*; do
    (cd "$shard"; pin "$(<SEALED)" members.sha256; sha256sum --strict --status -c members.sha256)
done
for member_file in upstream/checkpoints.tsv upstream/pinned-inputs.tsv upstream/training-source-files.tsv; do
    while IFS=$'\t' read -r path sha_pin; do
        pin "$sha_pin" "$snap/$path"
    done < "packet/$member_file"
done
# Verify the expanded snapshot and independent pinned HF download against the same compact manifest.
verify_extracted() {
    local captured=$1 directory=$2
    mkdir "$directory"
    zstd -dc "$captured" | tar --no-same-owner -C "$directory" -xf -
    (
        cd "$directory"
        pin "$packet_pin" PACKET.sha256
        sha256sum --strict --status -c PACKET.sha256
        test "$(find . -type f ! -name PACKET.sha256 | wc -l)" -eq "$packet_files"
        test -z "$(find . ! -type d ! -type f -print -quit)"
        for entry in v3-zero:v3_zero v3-paired:v3_paired suffix:suffix; do
            local file=${entry%:*} key=${entry#*:}
            jq -es --arg key "$key" --slurpfile comparison evaluation/comparison.json '
                def count(p): map(select(p))|length;
                def first: .emitted[0]==.expected[0];
                def exact: .stop=="eos" and .emitted==.expected and .expected[-1]==1;
                def pairs(p): group_by(.pair) | count(length==2 and all(.[];p));
                $comparison[0][$key].overall as $expected |
                length == 178 and map(.id)==[range(1;179)]
                and all(.[]; .first_id_match==first and .grade.exact_through_eos==exact)
                and count(first)==$expected.first_id_correct
                and count(exact)==$expected.exact_through_eos
                and count(.target_text_bytes_equal)==$expected.exact_response_bytes
                and pairs(first)==$expected.both_openings_correct
                and pairs(exact)==$expected.both_exact_through_eos
            ' "evaluation/rows/$file.jsonl" >/dev/null
        done
        cmp fit/expected.mass <(cut -f1,2 fit/global.mass)
        total=$(wc -c deployed/{table.bin,tokenizer.json,manifest.json} | awk 'END {print $1}')
        test "$total" -eq "$(jq -er .deployed_bytes evaluation/comparison.json)"
        jq -Ren --slurpfile saved attribution/summary.json '
          [inputs | split("\t")][1:] | map({pair:(.[1]|tonumber), side:.[2], correct:(.[3]==.[5]), raw:(.[3]==.[8]), class:.[11], order:(.[7]|tonumber)}) |
          def counts(f): group_by(f) | map({key:(.[0]|f|tostring), value:length}) | from_entries;
          def pairs(f): group_by(.pair) | map(select(length==2 and all(.[];f))) | length;
          {rows:length,classes:counts(.class),unpruned_orders:counts(.order),served_pairs:pairs(.correct),unpruned_pairs:pairs(.raw)}
          == $saved[0]
        ' attribution/openings.tsv >/dev/null
        (cd timing && sha256sum --strict --status -c members-rel.sha256)
        (cd source && sha256sum --strict --status -c source.sha256)
        (cd deployed && jq -r '.table_sha256+"  "+.table, .tokenizer_sha256+"  "+.tokenizer' manifest.json | sha256sum --strict --status -c -)
    )
}
verify_extracted "$snap_archive" snapshot-extracted
printf 'PASS\n' > SNAPSHOT-VERIFIED

"$hf" repos list --repo-type dataset --search uor-r4-store --format json |
    jq -e --arg repo "$repo" 'any(.[]; .id==$repo and .visibility=="private")' >/dev/null
"$hf" upload --repo-type dataset --private --format json \
    --commit-message 'Seal codex 4381 full count fit and ordinary TRAIN comparison' "$repo" "$archive" "$hf_path" > upload.json
revision=$(jq -er '.url | split("/") | last | select(test("^[a-f0-9]{40}$"))' upload.json)
mkdir downloaded
"$hf" download --repo-type dataset --revision "$revision" --force-download --local-dir downloaded "$repo" "$hf_path" > download.log
retrieved="downloaded/$hf_path"
test "$(bytes "$retrieved")" -eq "$size"
pin "$digest" "$retrieved"
verify_extracted "$retrieved" hf-extracted
cmp "$snap_archive" "$retrieved"
cmp snapshot-extracted/footprint.tsv hf-extracted/footprint.tsv
printf 'PASS\n' > FORCE-RESTORE-VERIFIED

jq -n --arg repo "$repo" --arg path "$hf_path" --arg revision "$revision" --arg sha "$digest" \
    --arg manifest "$packet_pin" --argjson bytes "$size" --argjson files "$packet_files" \
    --arg fit_pin "$fit_pin" --arg eval_pin "$eval_pin" --arg source_pin "$source_pin" \
    --arg snap "$dataset@$snapshot_name" --arg guid "$guid" --arg hold "$hold" --arg wick "$snap_archive" \
    --arg raw_fit "$snap_fit" --arg raw_eval "$snap_eval" --arg raw_train "$snap_unit/input" --arg raw_attr "$snap_attr" \
    --arg raw_divergence "$snap_divergence" --arg raw_timing "$snap_timing" --arg timing_pin "$timing_pin" \
    --arg footprint "$(sha packet/footprint.tsv)" --rawfile byte_table packet/footprint.tsv '
    {lab:"codex",unit:4381,repository:$repo,repository_type:"dataset",repository_private:true,path:$path,
    revision:$revision,bytes:$bytes,sha256:$sha,manifest_sha256:$manifest,members:$files,
    fit_manifest_sha256:$fit_pin,evaluation_manifest_sha256:$eval_pin,source_manifest_sha256:$source_pin,
    timing_manifest_sha256:$timing_pin,footprint_sha256:$footprint,footprint:($byte_table|split("\n")[1:-1]|map(split("\t")|
      {scope:.[0],regular_file_logical_bytes:(.[1]|tonumber),allocated_bytes:(.[2]|tonumber)})),
    wick:{snapshot:$snap,guid:$guid,hold:$hold,path:$wick,fit:$raw_fit,evaluation:$raw_eval,
      input:$raw_train,attribution:$raw_attr,divergence:$raw_divergence,timing:$raw_timing,snapshot_readback:"PASS"},
    private_revision_force_download_readback:"PASS",private_revision_matches_snapshot_bytes:true}
' > restore.json
sha256sum restore.json
