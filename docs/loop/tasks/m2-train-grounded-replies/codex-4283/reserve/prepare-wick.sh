#!/usr/bin/env bash
set -euo pipefail
umask 077

here=$(cd "$(dirname "$0")" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
reserve="$runs/20261125-codex-governing-source-pairs/reserve"
codec="$runs/20261125-codex-instruction-admission-phase-archive/payload/signed/tokenizer.json"
baseline="$runs/20261125-codex-bound-instruction-state/fit-physical-v1/models/fold-8/ordered-all.d11"
grammar="$reserve/grammar-v6.json"
history="$reserve/history.json"

version=${1:?unused positive version}
[[ $version =~ ^[1-9][0-9]*$ ]]
out="$reserve/panel-v$version"
partial="$out.partial.$$"
[[ $(hostname -s) == wick && $(findmnt -no FSTYPE --target "$reserve") == zfs ]]
[[ ! -e $out && ! -e $partial ]]

check_hash() {
    printf '%s  %s\n' "$1" "$2" | sha256sum --strict --quiet -c -
}
check_hash a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$codec"
check_hash 06a7d1f197870a193699b75dd58ce6269455da3047da87f032de1d45600ccfa2 "$baseline"
check_hash 0cbfb051cbdde717466f99acd19e6e4d8444a3392e3c0949d8838f10735f8955 "$grammar"
check_hash 45731c74f2141da030adf0fb3920a601dd9edf2c0516cb2962b538fe194eb389 "$history"

source_root=$(cd "$here/../../../../../.." && pwd)
integer="$source_root/crates/uor-r4-integer/src"
tokenizer="$source_root/crates/uor-r4-tokenizer/src"
check_hash 9fb82a1c4e0059d60eed928f33eb6ef49e23ea0a32365d51047d5db3ef173080 "$integer/role_action/instruction/learned/query.rs"
check_hash ed0642683bed0e40209fbea82d22016952825dbe2db21461c06f02756f2d1c7a "$integer/role_action.rs"
check_hash 7047c2323dd7c9277732adbf2899578af5661187451c7210d6af5fc17fab5b30 "$tokenizer/dialogue.rs"

export CARGO_TARGET_DIR="$reserve/target"
cargo build --release --locked --offline --manifest-path "$here/Cargo.toml"
binary="$CARGO_TARGET_DIR/release/governor-reserve"
mkdir "$partial"
"$binary" "$codec" "$baseline" "$history" "$grammar" "$partial/fresh" | tee "$partial/fixture.txt"
jq -e '
    group_by(.family) | map({
      family: .[0].family,
      rows: length,
      balanced_cells: (group_by([.fact,.placement_name,.gold_clause_order,.requested_role,.requested_horizon])
                       | length == 32 and all(.[]; (map(.admission)|sort) == ["defer","take"])),
      governor_gap: ([.[] | .governors[] |
        if .tokens[1] <= .native_noun.start then .native_noun.start - .tokens[1]
        else .tokens[0] - .native_noun.end end] | {min:min,max:max}),
      nominal_reply_ids: ([.[] | .effective_grounded.nominal.expected | length] | {min:min,max:max})
    }) |
    if length == 4 and all(.[]; .rows == 64 and .balanced_cells)
      and (map(.governor_gap.max <= 6)|map(select(.))|length) == 2
      and (map(.governor_gap.min > 6)|map(select(.))|length) == 2
    then . else error("reserve enrollment or governing distance changed") end
' "$partial/fresh/reference.json" > "$partial/enrollment.json"
sha256sum "$here/"{Cargo.toml,Cargo.lock,prepare-wick.sh,src/main.rs} \
    "$integer/role_action/instruction/learned/query.rs" "$integer/role_action.rs" \
    "$tokenizer/dialogue.rs" "$binary" "$codec" "$baseline" "$grammar" "$history" > "$partial/authority.sha256"
(cd "$partial" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
(cd "$partial" && sha256sum --strict --quiet -c SHA256SUMS)
chmod -R a-w "$partial"
mv -T --no-clobber "$partial" "$out"
test ! -e "$partial"
sha256sum "$out/"{SHA256SUMS,fresh/reference.json,authority.sha256}
