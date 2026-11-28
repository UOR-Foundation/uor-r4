#!/usr/bin/env bash
# Static custody and materialization of the frozen parent/adaptation TRAIN exposures.
set -euo pipefail
umask 077
here=$(dirname "$(realpath "$0")")
out=$(realpath -m "${1:?fresh output directory}")
prefix=${2:-256}
cap=${3:-32768}
runs=/mnt/plexpool/uor-r4-corpus/runs
corpus="$runs/20261127-antigravity-gate0-d87-proto2/corpus"
exposure="$runs/20261128-codex-matched-count-exposure"
adapt="$runs/20261128-codex-matched-human-weights/paired/intake"
mkdir "$out"
cd "$out"
printf '%s  %s\n' \
    c804c3b084a49d11f2bfcd2a5cf741862df29b42e3442ccb609305e049aba590 "$corpus/train-100m.tokens.u16" \
    9e8d0cb6302ea890be5847c76133a731e7b4a080cfa096049cf37323072ae1d5 "$corpus/train-100m.mask.u8" \
    aff4bcced826d79a8812a14fc16a44c1eb6d98a7b9f85d54647cf2b7f8ff30a4 "$exposure/members.sha256" \
    7959be41997caa92493f7b8da85a435a8fad72770eb8a3211f6f8db2c2bda392 "$exposure/ledger/schedule.u64le" \
    7ef67fd63b4359ae9e3b16a527676f2d42d9f23fff003eddb6ee5ffbea3ea999 "$exposure/ledger/ordered-targets.u16le" \
    d8fe7e7527948b4c92de9f12ff54ece8a43a86488165e3921de6382d48604ed6 "$adapt/tokens.u16le" \
    b256b8e577f38e90793292b96a5d240e9eaa0980c08c28831a9ad0228506e584 "$adapt/row-receipts.jsonl" \
    ae4d79e63ceabecc9a1c3f0c3161bfa4c76effe3925281dc54fff3f9bf80877d "$adapt/mask.u8" \
    0b470aff56fd2a210bd68b123e7b0f099d6c7c91a6a0028b2ef34b05290195b6 "$exposure/current-targets.u16le" > sources.sha256
sha256sum --strict -c sources.sha256 > sources.verified
jq -er '[.id,.token_offset_u16,.sequence_ids,.opening_label_index,.prefix_ids,
         .target_ids_including_eos,.first_content_id,.prefix_u16le_sha256,
         .expected_u16le_sha256, (.prior_assistant_eos_indices|join(","))] | @tsv' \
    "$adapt/row-receipts.jsonl" > adaptation.tsv
rustc --edition=2021 -Dwarnings -O "$here/materialize.rs" -o materialize
./materialize "$corpus/train-100m.tokens.u16" "$exposure" "$adapt" adaptation.tsv "$prefix" "$cap" > validation.txt

# Independently recover the four small histories with byte-addressed reads and
# numeric decoders. Compare the resulting TSV to the just-written binary rows.
{
    while read -r batch slot start length; do
        test "$batch" -eq 0
        test "$slot" -lt 2
        dd if="$corpus/train-100m.tokens.u16" iflag=skip_bytes,count_bytes \
            skip="$((64 + 2 * start))" count="$((2 * length))" status=none |
            od -An -v -w2 --endian=little -tu2 |
            awk 'BEGIN {OFS="\t"} {print (NR==1), $1, ($1!=0)}'
    done < <(od -An -v -w32 --endian=little -tu8 -N64 "$exposure/ledger/schedule.u64le")
    while IFS=$'\t' read -r offset length; do
        paste \
            <(dd if="$adapt/tokens.u16le" iflag=skip_bytes,count_bytes \
                skip="$((2 * offset))" count="$((2 * length))" status=none | od -An -v -w2 --endian=little -tu2) \
            <(dd if="$adapt/mask.u8" iflag=skip_bytes,count_bytes \
                skip="$offset" count="$length" status=none | od -An -v -w1 -tu1) |
            awk 'BEGIN {OFS="\t"} {print (NR==1), $1, $2}'
    done < <(head -n2 adaptation.tsv | cut -f2,3)
} > small/oracle.tsv
while IFS=$'\t' read -r file _; do
    od -An -v -w4 -tu1 "small/$file" |
        awk 'BEGIN {OFS="\t"} {print $3, $1+256*$2, $4}'
done < <(tail -n +2 small/shards.tsv) | cmp - small/oracle.tsv

for set in pilot small; do
    (
        cd "$set"
        { tail -n +2 shards.tsv | cut -f1; printf '%s\n' orders.tsv shards.tsv;
          if [[ $set == small ]]; then printf '%s\n' oracle.tsv; fi; } |
            xargs -r sha256sum > SHA256SUMS
        sha256sum --strict -c SHA256SUMS
    ) > "$set.verified"
done
sha256sum sources.sha256 sources.verified validation.txt pilot/SHA256SUMS small/SHA256SUMS > inventory.sha256
