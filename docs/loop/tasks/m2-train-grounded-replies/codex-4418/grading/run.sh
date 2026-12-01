#!/usr/bin/env bash
# Host-only detached scoring. Never invokes a model or launches an accelerator.
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
restored=$runs/private-4416-source-operator.5XKluO5W/source
tokenizer=$runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json
stage=$(mktemp -d "$runs/codex-4418-grading.XXXXXXXX")
printf '%s\n' "$stage"
(
    cd "$restored"
    sha256sum --check --strict "$here/tokenizer-source.sha256" > "$stage/tokenizer-source-check.log"
    awk '{print $2}' "$here/tokenizer-source.sha256" | tar -cf - -T - | tar -xf - -C "$stage"
)
cp "$here"/{Cargo.toml,Cargo.lock,tokenizer-source.sha256,run.sh} "$stage/"
mkdir "$stage/src"
cp "$here"/src/{main.rs,checks.rs} "$stage/src/"
cd "$stage"
if [[ ${1:-} == --finite && $# == 1 ]]; then
    P4_SYNTHETIC_TOKENIZER="$tokenizer" P4_SYNTHETIC_OUTPUT="$stage/synthetic-grade" \
        cargo test --locked --offline > tests.log 2>&1 || { cat tests.log; exit 1; }
    cat tests.log
    sha256sum Cargo.toml Cargo.lock src/*.rs tokenizer-source.sha256 tokenizer-source-check.log run.sh \
        tests.log synthetic-grade/* > members.sha256
elif [[ $# == 4 ]]; then
    capture=$(realpath "$1"); capture_manifest=$2
    baseline=$(realpath "$3"); baseline_manifest=$4
    packet=$runs/codex-4417-writer-target-admission.Cznrkyir
    check_members() {
        (cd "$1" && printf '%s  members.sha256\n' "$2" | sha256sum --check --status --strict - &&
         sha256sum --check --status --strict members.sha256)
    }
    sealed() { awk -v member="$2" 'substr($0,67)==member || substr($0,67)=="./"member { found++ } END { exit found!=1 }' "$1/members.sha256"; }
    check_members "$packet" 741cd931bfa95dc8e618dcfe6ba8b4b252a5f2422ea1fd2b7cc926c63b80c7a4
    check_members "$capture" "$capture_manifest"
    check_members "$baseline" "$baseline_manifest"
    sealed "$capture" GO.json
    sealed "$capture" scope.json
    sealed "$capture" FIT.json
    sealed "$capture" captures.jsonl
    jq -e '.schema=="uor-r4.4418-ordinary-writer-go/1" and .decision=="GO"' "$capture/GO.json" >/dev/null
    jq -r '[.scope.sha256+"  scope.json",.fit.sha256+"  FIT.json"][]' "$capture/GO.json" |
        (cd "$capture" && sha256sum --check --status --strict -)
    jq -e --arg sha "$(sha256sum "$capture/scope.json" | cut -d' ' -f1)" '
        .verdict=="FIT" and .scope_sha256==$sha and (.reviewer|length)>0' "$capture/FIT.json" >/dev/null
    jq -e --arg p4 "368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778" '
        if .phase!="trained" or .rows!=16 or .cap!=32 or .concurrency!=1 then error("wrong capture scope")
        else .bundles | map({seed,arm,p4_state_sha256:$p4,writer_sha256:.sha256,
            mode:(if .arm=="exposed" then "exposed" else "masked" end)})
        end' "$capture/scope.json" > arm-plan.json
    sealed "$baseline" GO.json
    jq -e '.schema=="uor-r4.4418-frozen-ordinary-go/1" and .decision=="GO" and
           .scope.sha256=="93277c8c4469cc107831765f62d0b31ab8a287a5d78a1769a8a14fcb344915e9"' \
        "$baseline/GO.json" >/dev/null
    (cd "$capture" && sha256sum GO.json scope.json FIT.json captures.jsonl) > capture-members.sha256
    while IFS= read -r path; do
        id=$(basename "$path" .input.json)
        [[ $id =~ ^[0-9a-f]{64}$ ]]
        sealed "$baseline" "$id.input.json"
        sealed "$baseline" "$id.stdout.json"
        jq -nc --arg id "$id" --slurpfile messages "$path" --slurpfile ordinary "$baseline/$id.stdout.json" '
            if ($messages|length)==1 and ($ordinary|length)==1
            then {id:$id,messages:$messages[0],ordinary:$ordinary[0]}
            else error("bad ordinary file shape") end'
    done < <(find "$baseline" -maxdepth 1 -name '*.input.json' -print | sort) > unbundled.jsonl
    cargo build --locked --offline --release > build.log 2>&1 || { cat build.log; exit 1; }
    target/release/p4-writer-grade "$tokenizer" \
        "$packet/packet/fit.input.jsonl" "$packet/packet/fit.truth.jsonl" \
        "$packet/packet/internal.input.jsonl" "$packet/packet/internal.truth.jsonl" \
        arm-plan.json "$capture/captures.jsonl" unbundled.jsonl grade
    sha256sum Cargo.toml Cargo.lock src/*.rs tokenizer-source.sha256 tokenizer-source-check.log run.sh \
        capture-members.sha256 arm-plan.json unbundled.jsonl build.log target/release/p4-writer-grade grade/* > members.sha256
else
    echo "usage: run.sh --finite | CAPTURE CAPTURE_MANIFEST_SHA BASELINE BASELINE_MANIFEST_SHA" >&2
    exit 2
fi
sha256sum --check --status --strict members.sha256
sha256sum members.sha256
