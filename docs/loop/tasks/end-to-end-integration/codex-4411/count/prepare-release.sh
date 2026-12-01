#!/usr/bin/env bash
set -euo pipefail
umask 077
export LC_ALL=C
script=$(dirname "$(realpath "$0")")
source "$script/release-lib.sh"
short_host
[[ $# == 4 && $1 =~ ^(finite|train)$ ]] ||
    fail 'usage: prepare-release.sh finite|train INPUT_SPEC NEW_RELEASE NEW_RUN'
phase=$1; spec=$(realpath "$2")
out=$(owned_new "$3"); run=$(owned_new "$4")
[[ $out != "$run" && $(dirname "$out") == "$(dirname "$run")" ]] ||
    fail 'Release and output require distinct siblings'
keys=("${finite_tools[@]}")
if [[ $phase == train ]]; then keys+=("${train_inputs[@]}"); fi
stage_parent=$(dirname "$out")
need=$(printf '%s\n' "${keys[@]}" | jq -R . | jq -sc 'sort')
jq -e --argjson expected "$need" 'type=="object" and (keys|sort)==$expected and
    all(.[]; type=="string" and startswith("/") and (test("[\n\r]")|not))' "$spec" >/dev/null
p(){ jq -er --arg key "$1" '.[$key]' "$spec"; }
[[ $(realpath "$(p dispatch_members)") == "$(dirname "$script")/source-members.sha256" ]]
(cd "$(dirname "$script")"; sha256sum --strict --quiet -c "$(p dispatch_members)")
[[ $(sha "$(p replay)") == "$replay_sha" && $(sha "$(p numeric)") == "$numeric_sha" ]]
build=$(dirname "$(p host_build)")
[[ $(realpath "$(p host_members)") == "$build/built-members.sha256" &&
   $(realpath "$(p elf_seal)") == "$build/EXACT-ELF-SEALED" &&
   $(realpath "$(p elf_members)") == "$build/EXACT-ELF-MEMBERS" ]]
(cd "$build"; sha256sum --strict --quiet -c HOST-BUILD-SEALED;
    sha256sum --strict --quiet -c built-members.sha256;
    sha256sum --strict --quiet -c EXACT-ELF-SEALED;
    sha256sum --strict --quiet -c EXACT-ELF-MEMBERS)
[[ $(sha "$(p shard)") == "$(sha "$build/bin/shard")" &&
   $(sha "$(p merge)") == "$(sha "$build/bin/merge")" &&
   $(sha "$(p expected)") == "$(sha "$build/host-finite/short/expected.cells")" &&
   $(sha "$(p fixture)") == "$(sha "$build/host-finite/short/fixture.rows")" &&
   $(sha "$(p host_exact_table)") == "$(sha "$build/host-finite/exact/table.bin")" &&
   $(sha "$(p host_exact_global)") == "$(sha "$build/host-finite/exact/global.cells")" ]]
if [[ $phase == train ]]; then
    [[ $(sha "$(p tokenizer)") == "$tokenizer_sha" &&
       $(sha "$(p projection)") == "$projection_sha" &&
       $(sha "$(p packet_members)") == "$train_members_sha" &&
       $(stat -c %s "$(p base)") == 60072266299 ]]
    packet=$(dirname "$(p packet_members)")
    [[ $(realpath "$(p packet_seal)") == "$packet/SEALED" &&
       $(realpath "$(p projection)") == "$packet/projection.json" &&
       $(realpath "$(p truth)") == "$packet/truth.json" &&
       $(realpath "$(p aligned)") == "$packet/aligned.jsonl" &&
       $(realpath "$(p exchanged)") == "$packet/exchanged.jsonl" ]]
    verify_seal "$packet"
    finite=$(dirname "$(p previous_finite_receipt)")
    [[ $(realpath "$(p previous_finite_members)") == "$finite/members.sha256" &&
       $(realpath "$(p previous_finite_seal)") == "$finite/SEALED" ]]
    verify_seal "$finite"
    jq -e --arg shard "$(sha "$(p shard)")" --arg merge "$(sha "$(p merge)")" \
      --arg replay "$replay_sha" --arg numeric "$numeric_sha" --arg tool "$(sha "$(p tool)")" '
      .schema=="uor-r4.4411-count-finite/2" and .qualified and .distinct_delta_promotes_loser and
      .shard_sha256==$shard and .merge_sha256==$merge and .cuda_replay_sha256==$replay and
      .numeric_sha256==$numeric and .tool_sha256==$tool' "$(p previous_finite_receipt)" >/dev/null
fi
mkdir "$out"
cp "$spec" "$out/source-spec.json"
if [[ $phase == finite ]]; then
    "$(p tool)" finite-update "$out/promotion"
    declare -A promotion_paths=()
    for file in "${promotion_files[@]}"; do
        key=$(promotion_key "$file")
        keys+=("$key")
        promotion_paths[$key]="$out/promotion/$file"
    done
fi
if [[ $phase == train ]]; then
    "$(p tool)" prepare "$(dirname "$(p crossed_blind)")" "$packet" "$out/tapes"
    for arm in crossed aligned exchanged; do
        for suffix in rows json boundaries.jsonl; do
            keys+=("tape_${arm}_${suffix//./_}")
        done
    done
    df -B1 "$stage_parent" > "$out/free.before-release.txt"
fi
# The reviewer receives this exact GO. No FIT or lease authority is authored here.
for key in "${keys[@]}" dispatch lib sheet source_spec; do
    case "$key" in
    dispatch) file="$script/dispatch.sh";;
    lib) file="$script/release-lib.sh";;
    sheet) file="$script/SHEET.md";;
    source_spec) file="$out/source-spec.json";;
    promotion_*) file=${promotion_paths[$key]};;
    base)
        file=$(p "$key")
        jq -n --arg k "$key" --arg p "$(realpath "$file")" --arg s "$base_sha" \
            '{key:$k,value:{path:$p,sha256:$s}}'
        continue;;
    tape_*)
        name=${key#tape_}; arm=${name%%_*}; suffix=${name#*_}
        file="$out/tapes/$arm.${suffix//_/.}";;
    *) file=$(p "$key");;
    esac
    [[ -f $file ]] || fail "missing release input $file"
    jq -n --arg k "$key" --arg p "$(realpath "$file")" --arg s "$(sha "$file")" \
        '{key:$k,value:{path:$p,sha256:$s}}'
done | jq -s --arg phase "$phase" --arg run "$run" --arg gpu "$gpu" '
    {schema:"uor-r4.4411-count-go/1",phase:$phase,gpu_uuid:$gpu,run_root:$run,pins:from_entries}
' > "$out/GO.json"
printf '%s  GO.json\n' "$(sha "$out/GO.json")" > "$out/GO.sha256"
printf '%s\n' "$out/GO.json" "$run"
