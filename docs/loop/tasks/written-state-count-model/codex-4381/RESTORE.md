# Restore the full count fit and ordinary TRAIN comparison

[codex] The [custody receipt](evidence/restore.json) gives the private Hub revision, compressed byte count, packet hash, manifest hash, and the held Wick snapshot identity. It also records regular-file and allocated bytes by source area. The shard and global byte rows are included in the raw fit total. The raw input, evaluation, and attribution rows measure separate directories.

[codex] The compact archive is **10,897,200 bytes** with 6,889 manifest-listed files. The raw fit occupies 51,427,027,009 logical regular-file bytes and 16,689,987,072 allocated bytes on Wick ZFS. The raw staged input occupies 403,749,466 logical bytes, and fresh evaluation traces occupy 8,324,917 logical bytes. Independent extractions from the held snapshot and the forced Hub revision download verified every compact member, reconstructed the three deployed assets and regraded the recorded opening and exact-EOS totals. The raw snapshot readback verified the full fit, all 3,084 shard seals and their members, the complete released evaluation, both attribution stages, portable timing, and the original pinned inputs. The downloaded archive and held Wick archive were byte-identical. Packaging and both readbacks took 2 min 14.58 s wall time on Wick, measured separately from fitting, evaluation, and serving.

The compact packet contains the exact three deployed files, stage identities with SHA-256 checksums, each shard's seal and manifest, fit and evaluation timing receipts, per-row decision and grade records, opening and first-divergence attribution, portable timing, the tokenizer and reachability controls, and the compiled-source provenance and source files. The held Wick snapshot retains the complete input tapes, per-shard cells, global cells, original released dialogues, upstream checkpoints, raw physical output, cold traces, and response bytes. The preserved original upstream authorities are indexed in the packet. The closed 26-pair reserve and official evaluation were outside this unit.

## Verify the compact packet

Use GNU coreutils, GNU tar, zstd, jq, and an authenticated Hugging Face CLI in a fresh private directory. Set `receipt` to the absolute path of the custody receipt.

```bash
set -euo pipefail
umask 077
mkdir download restored
repo=$(jq -er .repository "$receipt")
path=$(jq -er .path "$receipt")
revision=$(jq -er .revision "$receipt")
hf download --repo-type dataset --revision "$revision" --force-download \
    --local-dir download "$repo" "$path"
packet="download/$path"
# For the Wick copy, set packet=$(jq -er .wick.path "$receipt") here.
test "$(stat -c %s "$packet")" -eq "$(jq -er .bytes "$receipt")"
printf '%s  %s\n' "$(jq -er .sha256 "$receipt")" "$packet" | sha256sum --strict -c -
zstd -dc "$packet" | tar --no-same-owner -C restored -xf -
printf '%s  restored/PACKET.sha256\n' "$(jq -er .manifest_sha256 "$receipt")" | sha256sum --strict -c -
members=$(jq -er .members "$receipt")
cd restored
sha256sum --strict -c PACKET.sha256
test "$(find . -type f ! -name PACKET.sha256 | wc -l)" -eq "$members"
test -z "$(find . ! -type f ! -type d -print -quit)"
(cd source && sha256sum --strict -c source.sha256)
(cd timing && sha256sum --strict -c members-rel.sha256)
(cd deployed && jq -r '.table_sha256+"  "+.table, .tokenizer_sha256+"  "+.tokenizer' manifest.json |
    sha256sum --strict -c -)
wc -c deployed/{table.bin,tokenizer.json,manifest.json}
```

The deployed directory can be supplied to the exact-suffix mode of the packaged ordinary client. Supply the deployment manifest SHA-256 in the evaluation release, a literal dialogue role array, and a fresh trace path. The packet's three per-arm grade streams reconstitute first-ID, exact through EOS, exact visible bytes, and paired tallies. The attribution tally can be reconstituted from its opening-level TSV.

```bash
for entry in v3-zero:v3_zero v3-paired:v3_paired suffix:suffix; do
    file=${entry%:*}
    key=${entry#*:}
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
    ' "evaluation/rows/$file.jsonl"
done
```

## Verify the raw Wick snapshot

Use the same receipt and restored compact packet. The raw fit manifest covers the deployed files and global cells. The evaluation manifest covers every raw trace. The fit shard directories have independent seals. The original source tables list paths relative to the snapshot root to avoid following live symlinks during readback.

```bash
snapshot=$(jq -er .wick.snapshot "$receipt")
guid=$(jq -er .wick.guid "$receipt")
hold=$(jq -er .wick.hold "$receipt")
test "$(zfs get -Hp -o value guid "$snapshot")" = "$guid"
zfs holds -H "$snapshot" | awk -v tag="$hold" '$2==tag {seen=1} END {exit !seen}'
root="/mnt/plexpool/uor-r4-corpus/.zfs/snapshot/${snapshot#*@}"
fit=$(jq -er .wick.fit "$receipt")
evaluation=$(jq -er .wick.evaluation "$receipt")
timing=$(jq -er .wick.timing "$receipt")
input=$(jq -er .wick.input "$receipt")
printf '%s  %s\n' "$(jq -er .fit_manifest_sha256 "$receipt")" "$fit/members.sha256" | sha256sum --strict -c -
printf '%s  %s\n' "$(jq -er .evaluation_manifest_sha256 "$receipt")" "$evaluation/members.sha256" | sha256sum --strict -c -
(cd "$fit" && sha256sum --strict -c members.sha256)
(cd "$evaluation" && sha256sum --strict -c members.sha256)
printf '%s  %s\n' "$(jq -er .timing_manifest_sha256 "$receipt")" "$timing/members.sha256" | sha256sum --strict -c -
(cd "$timing" && sha256sum --strict -c "$OLDPWD/timing/members-rel.sha256")
(cd "$input" && sha256sum --strict -c inventory.sha256)
(cd "$input/pilot" && sha256sum --strict -c SHA256SUMS)
for shard in "$(dirname "$fit")"/shards/*; do
    (cd "$shard"
     printf '%s  members.sha256\n' "$(<SEALED)" | sha256sum --strict -c -
     sha256sum --strict -c members.sha256)
done
for manifest in upstream/{checkpoints,pinned-inputs,training-source-files}.tsv; do
    while IFS=$'\t' read -r path digest; do
        printf '%s  %s\n' "$digest" "$root/$path" | sha256sum --strict -c -
    done < "$manifest"
done
```
