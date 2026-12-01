#!/usr/bin/env bash
set -euo pipefail
umask 077

here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
gate="$here/../run/device-gate.sh"

refuse() { printf 'historical release refused: %s\n' "$1" >&2; exit "${2:-65}"; }
sha() { sha256sum -- "$1" | cut -d' ' -f1; }
is_sha() { [[ $1 =~ ^[a-f0-9]{64}$ ]]; }
regular() { [[ -f $1 && ! -L $1 ]]; }
pin() { regular "$1" && [[ $(sha "$1") == "$2" ]]; }

[[ $# -ge 1 ]] || refuse 'missing mode' 64
mode=$1
case "$mode:$#" in
    project:5) destination=$5 ;;
    device:6) uuid=$5; destination=$6; [[ $uuid =~ ^GPU-[[:xdigit:]]{8}-[[:xdigit:]]{4}-[[:xdigit:]]{4}-[[:xdigit:]]{4}-[[:xdigit:]]{12}$ ]] || refuse 'invalid GPU UUID' 64 ;;
    *) refuse 'usage: release.sh project INPUT_DIR GO_JSON GO_SHA256 FRESH_OUT | release.sh device INPUT_DIR GO_JSON GO_SHA256 GPU_UUID FRESH_OUT' 64 ;;
esac
is_sha "$4" && pin "$3" "$4" || refuse 'missing or altered GO'
go=$3
go_sha=$4
reviews=$(dirname -- "$go")
regular "$reviews/FIT.md" && regular "$reviews/SHEET.md" || refuse 'missing review companions'
decision="v4-historical-$mode"
if [[ $mode == project ]]; then decision=v4-historical-projection; fi
binary_sha=$(jq -ers --arg decision "$decision" --arg runner "$(sha "$0")" \
    --arg fit "$(sha "$reviews/FIT.md")" --arg sheet "$(sha "$reviews/SHEET.md")" \
    'select(length==1) | .[0] | select(.lab=="codex" and .unit==4386 and
        .decision==$decision and .runner_sha256==$runner and
        .fit_sha256==$fit and .sheet_sha256==$sheet) | .binary_sha256' "$go") || refuse 'GO binding mismatch'
is_sha "$binary_sha" || refuse 'invalid executable digest'
if [[ $mode == device ]]; then
    gate_sha=ab218921cbb2f15c139c9bc16a753fd0671dfeff0a6957f8be0c6e2056483b85
    projection_sha=$(jq -er --arg gpu "$uuid" --arg gate "$gate_sha" \
        'select(.gpu_uuid==$gpu and .gate_sha256==$gate) | .projection_sha256' "$go") || refuse 'device GO binding mismatch'
    is_sha "$projection_sha" || refuse 'invalid projection digest'
    pin "$gate" "$gate_sha" || refuse 'device gate digest'
    source "$gate"
    if [[ $(hostname -s) == wick ]]; then
        exec 9<"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
        flock -n 9 || refuse 'Wick GPU lock busy' 75
    fi
    smi=$(command -v nvidia-smi) || refuse 'device probe missing' 89
    device=$(device_gate "$smi" "$uuid") || refuse 'physical device gate' "$?"
fi

[[ ! -L $2 ]] || refuse 'input directory is a link'
inputs=$(cd -P -- "$2" && pwd -P) || refuse 'missing input directory'
[[ -d "$inputs" ]] || refuse 'input path is not a directory'
[[ ! -e "$destination" && ! -L "$destination" ]] || refuse 'output exists'
out=$destination
[[ ! -e "$out" && ! -L "$out" ]] || refuse 'output exists'
binary="$inputs/v4-historical-device"
pin "$binary" "$binary_sha" && [[ -x "$binary" ]] || refuse 'executable digest'
tokenizer="$inputs/tokenizer.json"
pin "$tokenizer" a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 || refuse 'tokenizer digest'
if [[ $mode == project ]]; then
    [[ $(hostname -s) == wick ]] || refuse 'private projection requires Wick'
    pin "$here/custody.sha256" 494cb3aae8531af46490ccf62c7b0824902b1038ede271c40831337f5134524e || refuse 'custody manifest digest'
    while read -r digest member; do
        pin "$inputs/$member" "$digest" || refuse "custody digest for $member"
    done < "$here/custody.sha256"
    mkdir -m700 -- "$out"
    cp -- "$go" "$out/GO.json"
    pin "$out/GO.json" "$go_sha" || refuse 'GO changed after verification'
    "$binary" project "$tokenizer" "$inputs/held.jsonl" "$inputs/held-messages.jsonl" > "$out/projection.json" 2> "$out/projection.stderr"
    jq -es '
        length==1 and (.[0] |
          keys==["messages_sha256","rows","tape_sha256","tokenizer_sha256"] and
          .messages_sha256=="4f073db55a86ecf713a5156d3f8cb76b45f90fb10f92e31a243a07f6000333d7" and
          .tape_sha256=="6ffd2228957ca42705c17fa995071a8360c5f265b719674f8d0c1990e984e4ee" and
          .tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
          (.rows | type=="array" and length==222 and all(to_entries[];
              .value | keys==["id","prefix"] and (.id | type=="number") and
              (.prefix | type=="array" and length<=4096 and .[0]==0 and
                  ([.[] | select(.==0)] | length)==1 and
                  ([.[] | select(.==1)] | length)==2 and
                  all(.[]; type=="number" and (.==floor) and .>=0 and .<=4095)))) and
          ([.rows[].id]==[range(1;223)]))
    ' "$out/projection.json" >/dev/null 2>/dev/null || refuse 'projection contains unapproved fields or values'
    members=(GO.json projection.json projection.stderr)
else
    projection="$inputs/projection.json"
    checkpoint="$inputs/checkpoint.uorbfy04"
    cubin="$inputs/butterfly_kernels_v4.sm_89.cubin"
    traces="$inputs/engineering-traces.json"
    pin "$projection" "$projection_sha" || refuse 'projection digest'
    pin "$checkpoint" 7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8 || refuse 'checkpoint digest'
    pin "$cubin" 1fe03bac04c8b3b07e506c4e212a6cc70534a7ec1f5f619eeabcec14fac49df5 || refuse 'cubin digest'
    pin "$traces" 657ff50a3bd1a63e52070e3acbed7d6ef38bb4ed6c2d83fa3846f1e6390269cd || refuse 'engineering trace digest'
    unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
    export CUDA_VISIBLE_DEVICES="$uuid" CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
    mkdir -m700 -- "$out"
    cp -- "$go" "$out/GO.json"
    pin "$out/GO.json" "$go_sha" || refuse 'GO changed after verification'
    printf '%s\n' "$device" > "$out/device.csv"
    printf 'CUDA_VISIBLE_DEVICES=%s\nCUDA_DISABLE_PTX_JIT=%s\nCUDA_DISABLE_JIT=%s\n' \
        "$CUDA_VISIBLE_DEVICES" "$CUDA_DISABLE_PTX_JIT" "$CUDA_DISABLE_JIT" > "$out/cuda-environment.txt"
    "$binary" fixtures "$checkpoint" "$cubin" "$tokenizer" "$traces" \
        > "$out/fixtures.json" 2> "$out/fixtures.stderr" || refuse 'physical public controls failed'
    "$binary" historical "$checkpoint" "$cubin" "$tokenizer" "$projection" "$projection_sha" \
        > "$out/historical.rows.jsonl" 2> "$out/historical.stderr" || refuse 'historical device run failed'
    members=(GO.json device.csv cuda-environment.txt fixtures.json fixtures.stderr historical.rows.jsonl historical.stderr)
fi
cd -- "$out"
sha256sum -- "${members[@]}" > members.sha256
sha256sum --strict --status -c members.sha256
sha256sum -- members.sha256 > COMPLETE
