#!/usr/bin/env bash
# Detached comparison after the two registered capture commands have sealed their outputs.
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
r=/mnt/plexpool/uor-r4-corpus/runs
st=$(mktemp -d "$r/codex-4418-physical-ordinary-parity.XXXXXXXX")
echo "$st"
cp "$here"/{Cargo.toml,Cargo.lock,tokenizer-source.sha256,compare-cold.sh} "$st"
mkdir "$st/examples"
cp "$here/examples/compare-cold.rs" "$st/examples"
base=$r/private-4416-source-operator.5XKluO5W/source
(cd "$base" && sha256sum --strict --status -c "$st/tokenizer-source.sha256" && cut -c67- "$st/tokenizer-source.sha256" |
    tar -cf - -T -) | tar -xf - -C "$st"
cd "$st"
cargo test --locked --offline --example compare-cold > test.log 2>&1 || { cat test.log; exit 1; }
cat test.log
if [[ $# -eq 1 && $1 == --finite ]]; then
    sha256sum examples/compare-cold.rs test.log compare-cold.sh > members.sha256
elif [[ $# -eq 4 ]]; then
    g=$(realpath "$1"); gs=$2; o=$(realpath "$3"); os=$4
    verify() {
        local dir=$1 sha=$2 tape=$3
        (cd "$dir"; printf '%s  members.sha256\n' "$sha" | sha256sum -c --strict --status -
            sha256sum -c --strict --status members.sha256
            awk -v name="$tape" 'substr($0,67)==name || substr($0,67)=="./"name {n++} END{exit n!=1}' members.sha256)
    }
    verify "$g" "$gs" gpu-generations.jsonl
    verify "$o" "$os" captures.jsonl
    blind=$r/codex-4418-ordinary-packet.6jxiCAfj/blind.jsonl
    cargo run --locked --offline --example compare-cold -- "$blind" "$g/gpu-generations.jsonl" "$o/captures.jsonl" > parity.json
    printf '%s  %s/members.sha256\n' "$gs" "$g" "$os" "$o" > input-manifests.sha256
    sha256sum examples/compare-cold.rs test.log compare-cold.sh parity.json input-manifests.sha256 > members.sha256
else
    echo 'usage: compare-cold.sh --finite | GPU-DIR GPU-MANIFEST-SHA ORDINARY-DIR ORDINARY-MANIFEST-SHA' >&2
    exit 2
fi
sha256sum --strict --status -c members.sha256
sha256sum members.sha256
