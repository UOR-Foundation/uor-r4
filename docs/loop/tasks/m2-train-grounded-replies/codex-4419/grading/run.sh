#!/usr/bin/env bash
# Stage pinned Rust verification and grade only sealed, independently produced observations.
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
prior=${GRADE_4418_SOURCE:-$here/../../codex-4418/grading}
runs=/mnt/plexpool/uor-r4-corpus/runs
restored=$runs/private-4416-source-operator.5XKluO5W/source
tokenizer=$runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json
stage=$(mktemp -d "$runs/codex-4419-grading.XXXXXXXX")
printf '%s\n' "$stage"
mkdir -p "$stage/src/crossed"
(cd "$prior" && sha256sum -c --strict --status "$here/parent-source.sha256")
cp "$here/parent-source.sha256" "$stage/"
cp "$prior"/{Cargo.toml,Cargo.lock,tokenizer-source.sha256} "$stage/"
cp "$prior/src/checks.rs" "$stage/src/"
sed 's/^fn main() -> Result<()> {/#[allow(dead_code)]\nfn archived_main() -> Result<()> {/' "$prior/src/main.rs" > "$stage/src/main.rs"
printf '\nmod crossed;\nfn main() -> Result<()> { crossed::run() }\n' >> "$stage/src/main.rs"
cp "$here"/crossed.rs "$stage/src/"
cp "$here"/tests.rs "$stage/src/crossed/"
cat "$prior/examples/compare-cold.rs" "$here/physical-wrapper.rs" > "$stage/src/crossed/physical.rs"
cp "$here"/{run.sh,approved-inputs.sh} "$stage"
(
    cd "$restored"
    sha256sum --strict -c "$stage/tokenizer-source.sha256" > "$stage/tokenizer-source-check.log"
    cut -c67- "$stage/tokenizer-source.sha256" | tar -cf - -T -
) | tar -xf - -C "$stage"
cd "$stage"
P4_SYNTHETIC_TOKENIZER="$tokenizer" P4_SYNTHETIC_OUTPUT="$stage/synthetic-grade" \
    cargo test --locked --offline > tests.log 2>&1 || { cat tests.log >&2; exit 1; }
cat tests.log
bash approved-inputs.sh --finite > approved-pin-test.log

members=(Cargo.toml Cargo.lock parent-source.sha256 src/main.rs src/checks.rs src/crossed.rs src/crossed/*.rs tokenizer-source.sha256 tokenizer-source-check.log run.sh approved-inputs.sh tests.log approved-pin-test.log approved.fixture swapped.fixture)
if [[ $# == 1 && $1 == --finite ]]; then
    :
elif [[ $# == 4 || ($# == 1 && $1 == --diagonal) ]]; then
    fit=$runs/codex-4418-writer-run-pod63229579-v6
    old_device=$runs/codex-4418-writer-cold-gpu-pod63229579-v6
    old_ordinary=$runs/codex-4418-writer-cold.7CMYrfXa
    packet=$runs/codex-4417-writer-target-admission.Cznrkyir
    blind=$runs/codex-4418-ordinary-packet.6jxiCAfj/blind.jsonl
    bundles=$runs/codex-4419-crossed-bundles.hMxsRxHs
    fit_seal=e9af64fa9d0fe89dcf05312a4aeff8ccd7dff1890d92d246ca5a8978cffe1f07
    verify() {
        local dir=$1 stamp=$2
        shift 2
        (
            cd "$dir"
            printf '%s  members.sha256\n' "$stamp" | sha256sum -c --strict --status -
            sha256sum -c --strict --status members.sha256
            for member in "$@"; do
                awk -v member="$member" 'substr($0,67)==member || substr($0,67)=="./"member {n++} END {exit n!=1}' members.sha256
            done
        )
        printf '%s  %s/members.sha256\n' "$stamp" "$dir" >> input-manifests.sha256
    }
    verify "$fit" "$fit_seal" \
        441600-masked.uorpw 441600-exposed.uorpw 441601-masked.uorpw 441601-exposed.uorpw
    verify "$old_device" 96ce2f22d63056ba7f37dcd9b26e0ddf1e96bfd869ff87ed5e71c60e66e92f76 gpu-generations.jsonl
    verify "$old_ordinary" 8517d9b6b2b8a108a4afa9ba36f25c0b7d3fe81b31b6c134275f4d581bec0d7e captures.jsonl
    verify "$packet" 741cd931bfa95dc8e618dcfe6ba8b4b252a5f2422ea1fd2b7cc926c63b80c7a4 \
        packet/{fit,internal}.{input,truth}.jsonl
    (cd "$bundles"; sha256sum -c --strict --status members.sha256)
    printf '%s  %s\n' a13efa7f8bc11db48fe9288586260e1ea4eec1553abdf5fb248879369adbf7e7 "$bundles/bundles.json" \
        >> input-manifests.sha256
    new_device=-
    new_ordinary=-
    if [[ $# == 4 ]]; then
        new_device=$(realpath "$1")
        new_ordinary=$(realpath "$3")
        verify "$new_device" "$2" gpu-generations.jsonl GO.json FIT.json replay.json
        verify "$new_ordinary" "$4" captures.jsonl GO.json FIT.json scope.json
        bash approved-inputs.sh "$new_device" "$new_ordinary"
        members+=(approved-inputs.sha256 approved-role-swap-test.log)

        jq -e --arg go "$(sha256sum "$new_device/GO.json" | cut -d' ' -f1)" '
            .schema=="uor-r4.4419-physical-cross-cold-fit/1" and .verdict=="FIT" and
            .go_sha256==$go and (.reviewer|type)=="string" and (.reviewer|length)>0' "$new_device/FIT.json" >/dev/null
        jq -e --arg tape "$(sha256sum "$new_device/gpu-generations.jsonl" | cut -d' ' -f1)" --arg fit "$fit_seal" '
            .schema=="uor-r4.4419-physical-cross-replay/1" and .physical_cuda and .turns==64 and .cap==32 and
            .updates==0 and .captures_sha256==$tape and .fit_members.sha256==$fit and
            .artifact_sha256=="e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776" and
            .state_sha256=="368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778" and
            .tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
            .blind_sha256=="a5b3ec8bcec9f62da535902d5c8ee4a3b39d7914f70ec43feffac422b35245d6"' "$new_device/replay.json" >/dev/null
        jq -e --arg scope "$(sha256sum "$new_ordinary/scope.json" | cut -d' ' -f1)" \
            --arg fit "$(sha256sum "$new_ordinary/FIT.json" | cut -d' ' -f1)" '
            .schema=="uor-r4.4419-ordinary-writer-go/1" and .decision=="GO" and
            .scope.sha256==$scope and .fit.sha256==$fit' "$new_ordinary/GO.json" >/dev/null
        jq -e --arg scope "$(sha256sum "$new_ordinary/scope.json" | cut -d' ' -f1)" '
            .schema=="uor-r4.4419-ordinary-writer-fit/1" and .verdict=="FIT" and .scope_sha256==$scope and
            (.reviewer|type)=="string" and (.reviewer|length)>0' "$new_ordinary/FIT.json" >/dev/null
    fi
    sha256sum -c --strict --status input-manifests.sha256
    cargo build --locked --offline --release > build.log 2>&1 || { cat build.log >&2; exit 1; }
    target/release/p4-writer-grade "$tokenizer" "$fit" "$bundles" "$blind" "$packet/packet" \
        "$old_device" "$old_ordinary" "$new_device" "$new_ordinary" results
    members+=(input-manifests.sha256 build.log target/release/p4-writer-grade results/*)
else
    echo 'usage: run.sh --finite | --diagonal | GPU_DIR GPU_MANIFEST_SHA ORDINARY_DIR ORDINARY_MANIFEST_SHA' >&2
    exit 2
fi
sha256sum "${members[@]}" > members.sha256
sha256sum -c --strict --status members.sha256
sha256sum members.sha256
