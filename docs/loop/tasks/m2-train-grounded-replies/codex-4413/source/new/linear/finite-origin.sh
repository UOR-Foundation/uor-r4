#!/usr/bin/env bash
finite_origin(){
    local readgo=$1 base=$2 pins=$3
    local root="$base/private-kv-sequential-finite.gJxe4don"
    local stage_pin=7896617fd3e3d3e5ad5b1898003e9b34053357bf19efa2f54e3b0bde57894ba8
    local fg fgsha ff ffsha run seal statbin fdig
    jq -e --slurpfile pins "$pins" ' .sequential_finite==$pins[0] ' "$readgo" >/dev/null || return 1
    fg=$(jq -er .sequential_finite.go.path "$readgo")
    fgsha=$(jq -er .sequential_finite.go.sha256 "$readgo")
    ff=$(jq -er .sequential_finite.fit.path "$readgo")
    ffsha=$(jq -er .sequential_finite.fit.sha256 "$readgo")
    run=$(jq -er .sequential_finite.run "$readgo")
    seal=$(jq -er .sequential_finite.members_sha256 "$readgo")
    fdig=$(jq -er .sequential_finite.result_sha256 "$readgo")
    [[ $(dirname "$run") == "$base" && $(realpath "$run") == "$run" ]]
    check "$root/members.sha256" "$stage_pin"
    (cd "$root" && sha256sum --strict --quiet -c members.sha256)
    check "$fg" "$fgsha"; check "$ff" "$ffsha"
    statbin="$root/target-device/release/kv-sequential-driver"
    "$root/target-host/release/kv-sequential-driver" preflight "$fg" "$fgsha" "$ff" "$ffsha" "$statbin" "$stage_pin" |         jq -e --arg run "$run" '.device_execution==false and .out==$run' >/dev/null
    check "$run/members.sha256" "$seal"
    for file in result.json authorization.go.json authorization.fit.json exit-code cost.txt device.txt; do
        local h
        h=$(sha "$run/$file")
        grep -Fx "$h  ./$file" "$run/members.sha256" >/dev/null
    done
    check "$run/result.json" "$fdig"
    check "$run/authorization.go.json" "$fgsha"; check "$run/authorization.fit.json" "$ffsha"
    [[ $(<"$run/exit-code") == 0 && -s "$run/cost.txt" ]]
    jq -e --arg bin "$statbin" --arg b "$(sha "$statbin")" '
      .schema=="uor-r4.kv-sequential-finite-result/1"
      and .binary=={path:$bin,sha256:$b}
      and .gpu_uuid=="GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41"
      and .stock_sha256=="35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47"
      and .observer_sha256=="5563858dbc7502572fc2bfa9ae8961fdb8a78bba8ca10d5f816ff5363dac0e74"
      and .fixture_sha256=="4819d50248b33d681ab60343e75cdd6add0248f5636273b86ea4e95eec6a3553"
      and .geometry=="4096/1024/6/4/8/16/octave"
      and (.synthetic_parent_sha256|test("^[0-9a-f]{64}$"))
      and (.finite| .semantic_words_match==true and .reachable_stock_nonzero_continuation==true
        and .consumed==19 and .stock_input_transitions==28 and .sequential_input_transitions==19
        and .warmup_carry_nonzero_words>0 and .warmup_shift_nonzero_words>0
        and .summarized_fields==["carry","shift","pkm_routes","pkm_reads","gates","tail","head"]
        and (.winners_sha256|test("^[0-9a-f]{64}$"))
        and (.raw_comparison_sha256|length==7 and all(.[];test("^[0-9a-f]{64}$")))
        and (.corruption_refusals | length==4
          and (.[0]|type=="string")))' "$run/result.json" >/dev/null
    jq -e '.finite.corruption_refusals |
      .[0]|startswith("step 8 device carry[3072]")' "$run/result.json" >/dev/null
    jq -e '.finite.corruption_refusals |
      .[1]|startswith("step 8 Rust shift[21504]")' "$run/result.json" >/dev/null
    jq -e '.finite.corruption_refusals |
      .[2]|startswith("step 8 pkm_routes[1152]")' "$run/result.json" >/dev/null
    jq -e '.finite.corruption_refusals |
      .[3]|startswith("step 8 pkm_reads[3072]")' "$run/result.json" >/dev/null
    (cd "$run" && sha256sum --strict --quiet -c members.sha256)
}
