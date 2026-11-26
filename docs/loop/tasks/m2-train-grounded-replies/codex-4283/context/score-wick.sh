#!/usr/bin/env bash
# Scored inspection follows the independent FIT, sealed preparation and top-session release.
set -euo pipefail
test "$(hostname -s)" = wick
export CUDA_DISABLE_PTX_JIT=1 CUDA_FORCE_PTX_JIT=0
here=$(cd "$(dirname "$0")" && pwd)
r=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-governing-source-pairs
b="$r/context-v2"
old=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
device_root="$old/device-build-v1"
src="$device_root/source/codex-4281/fit"
fitter="$device_root/scope-margin-device-aot"
census="$r/census-build-v1/source-census"
train="$b/train/scope-pairs.bin"
banks="$b/train/baseline.words"
legacy="$r/fit-v1"
hold_base="$b/reserve-legacy/reserve-v2.bin"
hold_alt="$b/reserve-alternate/reserve-v2.bin"
run="$b/score-v1"
seal="$b/SCORE-INPUTS.sha256"
fitted="$run/fit/primary.words"
sha() { sha256sum "$1" | cut -d' ' -f1; }
check_seal() { test "$(sha "$seal")" = "$1"; sha256sum --strict --quiet -c "$seal"; }
sealed() { (cd "$1" && sha256sum --strict --quiet -c "${2:-SHA256SUMS}"); }
case ${1:?freeze or score} in
freeze)
    fit_review=$(realpath "${2:?independent FIT review file}")
    test "$(sha "$fit_review")" = "${3:?reviewed FIT digest}"
    test "$(sha "$fitter")" = 425d6a0a3ad476927904cbaa15d270e844b6185634fa97da14a190494d6c9849
    test "$(sha "$banks")" = af4dca2e0a5b75dd3401264165df13fdb4d9b82ddc18fc625b68804e997a4934
    sealed "$b/train"; sealed "$b/reserve-legacy"; sealed "$b/reserve-alternate"
    sealed "$r/train-v1"; sealed "$legacy" GPU-FIT.sha256
    sealed "$device_root"; sealed "$r/census-build-v1"; sealed "$r/census-finite-v1"
    sha256sum --strict --quiet -c "$r/config-v1.sha256"
    cmp "$legacy/primary.words" "$legacy/repeat.words"
    cmp "$legacy/primary.jsonl" "$legacy/repeat.jsonl"
    grep -q '^test result: ok. 2 passed; 0 failed' "$b/fixture-standalone.log"
    jq -e '.pairs==256 and .legacy_near_blocks_equal and .byte_addresses_and_tuple_order_equal and .all_recorded_token_addresses_equal' "$b/train-address-identity.json.tokens" >/dev/null
    jq -e '.pairs==128 and .legacy_near_blocks_equal and .byte_addresses_and_tuple_order_equal and .all_recorded_token_addresses_equal' "$b/reserve-address-identity.json.tokens" >/dev/null
    sources=(
        "$b/PRE-RUN.md" "$b/signed-clause.patch" "$b/fixture-standalone.log"
        "$b/build-train.log" "$b/target/release/governing-source-train"
        "$b/source/crates/uor-r4-integer/src/role_action.rs"
        "$b/source/crates/uor-r4-integer/src/role_action/instruction/learned/query.rs"
        "$b/source-legacy/crates/uor-r4-integer/src/role_action.rs"
        "$b/source-legacy/crates/uor-r4-integer/src/role_action/instruction/learned/query.rs"
        "$b/source/docs/loop/tasks/m2-train-grounded-replies/codex-4283/train/src/"{main,stage,wording}.rs
        "$b/target-"{"legacy","alternate"}"/release/governing-source-context"
        "$here/src/"{main,packet,reserve}.rs "$here/"{Cargo.toml,Cargo.lock,stage-wick.sh,compare.jq,score-wick.sh}
        "$b/"{train,reserve}-address-identity.json.tokens "$b"/reserve-build-{legacy,alternate}.log
        "$here/../device/summary.jq" "$fit_review" "$fitter" "$src/"{device.cu,device-wick.sh,device-wick-run.sh} "$census"
        "$r/config-v1.sha256" "$legacy/"{primary.words,repeat.words,primary.jsonl,repeat.jsonl,GPU-FIT.sha256}
        "$b/train/"{SHA256SUMS,stage.json,baseline.words,scope-pairs.bin}
        "$b/reserve-legacy/"{SHA256SUMS,reserve-v2.bin,addresses.jsonl}
        "$b/reserve-alternate/"{SHA256SUMS,reserve-v2.bin,addresses.jsonl}
        "$r/reserve/panel-v1/SHA256SUMS" "$r/reserve/panel-v1/fresh/reference.json"
        "$r/train-build-v3/source.sha256"
    )
    (set -o noclobber; sha256sum "${sources[@]}" > "$seal")
    sha256sum "$seal"
    ;;
score)
    check_seal "${2:?released score-input digest}"
    bash "$src/device-wick.sh" "$b/lease-score-v1" bash "$here/score-wick.sh" leased-fit "$2"
    ;;
leased-fit)
    check_seal "${2:?released score-input digest}"
    test -e "/proc/$$/fd/9"
    mkdir "$run"
    measure() {
        /usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$run/$1.time" \
            "$census" "$2" "$3" > "$run/$1.jsonl"
    }
    measure train-before "$banks" "$train"
    bash "$src/device-wick-run.sh" fit "$fitter" "$banks" "$train" "$run/fit"
    sealed "$run/fit" GPU-FIT.sha256
    measure train-after "$fitted" "$train"
    summary="$here/../device/summary.jq"
    for phase in train-before train-after; do
        jq -s -f "$summary" "$run/$phase.jsonl" > "$run/$phase.json"
    done
    jq -ens --slurpfile b "$run/train-before.json" --slurpfile c "$run/train-after.json" \
        --slurpfile f "$run/fit/primary.jsonl" '
          ($f|map(select(.fold==8))|first) as $p |
          select($p.before==$b[0].objective and $p.after==$c[0].objective and
            $p.unique_pair_signatures==$b[0].unique_paired_geometries and $p.pairs==$b[0].pairs) |
          {pairs:$p.pairs,unique_paired_geometries:$p.unique_pair_signatures,
           before:$p.before,after:$p.after,independent_pooled_rescore:true,
           train_bar:($p.after.both_strict > $p.before.both_strict)}' > "$run/train-repeat-and-rescore.json"
    measure reserve-legacy "$legacy/primary.words" "$hold_base"
    measure reserve-alternate "$fitted" "$hold_alt"
    jq -n --slurpfile legacy "$run/reserve-legacy.jsonl" --slurpfile alternate "$run/reserve-alternate.jsonl" \
        --slurpfile legacy_address "$b/reserve-legacy/addresses.jsonl" \
        --slurpfile alternate_address "$b/reserve-alternate/addresses.jsonl" \
        -f "$here/compare.jq" > "$run/reserve-report.json"
    jq '{endpoint_total,endpoint_by_family,endpoint_by_polarity,endpoint_by_distance,
         pair_total,pair_by_family,pair_by_distance,source_reserve_bar}' "$run/reserve-report.json" \
         > "$run/reserve-summary.json"
    (cd "$run" && sha256sum -- *.json *.jsonl *.time fit/GPU-FIT.sha256 > SHA256SUMS)
    ;;
*) exit 64 ;;
esac
