#!/usr/bin/env bash
# Signed top-session selection is supplied through the immutable inputs to this command.
set -euo pipefail
umask 077
[[ $# == 6 && $(hostname -s) == wick ]]
unit=$(dirname "$(realpath "$0")")
b=$(realpath "$1"); data=$(realpath "$2"); small_pin=$3; pilot_pin=$4; bin_pin=$5
out=$(realpath -m "$6")
printf '%s  %s\n' "$bin_pin" "$b/binaries.sha256" | sha256sum --strict --status -c -
(cd "$b" && sha256sum --strict --status -c binaries.sha256)
for panel in small pilot; do
    if [[ $panel == small ]]; then pin=$small_pin; nparent=2; else pin=$pilot_pin; nparent=256; fi
    bash "$unit/inventory.sh" "$data/$panel" "$pin" "$nparent"
done
mkdir "$out"; cd "$out"
tokenizer=/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-release-oracle.hw5FNXmg/inputs/tokenizer.json
tok_hash=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
printf '%s  %s\n' "$tok_hash" "$tokenizer" | sha256sum --strict --status -c -
source "$unit/../codex-4379/gpu/wick-lease.sh"
for panel in small pilot; do
    dir="$out/$panel"; mkdir "$dir"; cd "$dir"
    while IFS=$'\t' read -r name stratum lo hi rows targets; do
        [[ $name == name ]] && continue
        tag=${name%.bin}; input="$data/$panel/$name"; cells="$dir/$tag.cells"
        /usr/bin/time -f '%e\t%M' -o "$tag.time" "$b/shard" "$input" "$cells" 2> "$tag.log"
        mode=mass; [[ $panel != small ]] || mode=exact
        "$b/reference" "$mode" "$input" "$cells" > "$tag.mass"
        awk -F '\t' -v name="$name" '$1==name{print $2"\t"$3}' "$data/$panel/orders.tsv" | cmp - <(cut -f1,2 "$tag.mass")
        printf '%s\n' "$cells" >> shards.list
        sha256sum "$tag.cells" >> cells.sha256
        cat "$input" >> joined.bin
    done < "$data/$panel/shards.tsv"
    sha256sum --strict --status -c cells.sha256
    tail -n +2 "$data/$panel/shards.tsv" | cut -f1 | sed 's/\.bin$/.cells/' | cmp - <(sed 's|.*/||' shards.list)
    if [[ $panel == small ]]; then
        "$b/emit" "$data/small/oracle.tsv" oracle.events
        for budget in 400 30270020; do
            "$b/merge" "$budget" "fit-$budget.bin" shards.list "global-$budget.cells" 2> "fit-$budget.log"
            "$b/table" pack "$data/small/oracle.tsv" oracle.events "$budget" "oracle-$budget.bin"
            cmp "oracle-$budget.bin" "fit-$budget.bin"
        done
        cmp global-400.cells global-30270020.cells
        "$b/reference" exact joined.bin global-400.cells > global.mass
        continue
    fi
    placeholder=$(printf '%064d' 0)
    bash "$unit/deploy.sh" "$pilot_pin" "$placeholder" > template.json
    table_budget=$((30535687-$(stat -c%s "$tokenizer")-$(stat -c%s template.json)))
    for budget in 524288 "$table_budget"; do
        arm="budget-$budget"; mkdir "$arm"; cd "$arm"
        extra=()
        if [[ $budget == "$table_budget" ]]; then extra=("$dir/global.cells"); fi
        /usr/bin/time -f '%e\t%M' -o merge.time "$b/merge" "$budget" table.bin "$dir/shards.list" "${extra[@]}" 2> merge.log
        if (( ${#extra[@]} )); then
            "$b/reference" mass "$dir/joined.bin" "$dir/global.cells" > "$dir/global.mass"
        fi
        hash=$(sha256sum table.bin | cut -d' ' -f1)
        bash "$unit/deploy.sh" "$pilot_pin" "$hash" > manifest.json
        cp "$tokenizer" tokenizer.json
        jq -r '.table_sha256+"  "+.table, .tokenizer_sha256+"  "+.tokenizer' manifest.json | sha256sum --strict --status -c -
        test "$(stat -c%s manifest.json)" = "$(stat -c%s "$dir/template.json")"
        wc -c table.bin tokenizer.json manifest.json > assets.txt
        [[ $(stat -c%s table.bin) -le $budget ]]
        for stratum in parent adapt; do
            input="$data/small/${stratum}-000000.bin"
            # The parity slice shares each stratum's first complete history with the pilot.
            cmp -n 256 "$input" "$data/pilot/${stratum}-000000.bin"
            prompt=$(od -An -N256 -v -w4 -tu1 "$input" | awk 'NR==1&&$3!=1{exit 1} NR>1&&$3==1{exit 1} {printf "%s%d",NR==1?"":",",$1+256*$2} END{if(NR!=64)exit 1}')
            printf '%s\n' "$prompt" > "$stratum.prompt"
            "$b/table" read table.bin 8 1 "$prompt" > "$stratum.cold"
            "$b/replay" read table.bin 8 1 "$prompt" > "$stratum.cuda"
            cmp "$stratum.cold" "$stratum.cuda"
        done
        cd "$dir"
    done
done
cd "$out"
find small pilot -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256
sha256sum --strict --status -c members.sha256
touch COMPLETE
