#!/usr/bin/env bash
# Write a proposed exact-device scope for independent review; never issue a FIT or run the binary.
set -euo pipefail
umask 077
[[ $# -ge 4 ]] || { echo 'expected finite|fit|cold UUID RELEASE_MEMBERS NEW_OUTPUT [finite.json|fit.json]' >&2; exit 2; }
phase=$1; uuid=$2; manifest=$(realpath "$3"); out=$4
r=/mnt/plexpool/uor-r4-corpus/runs
[[ $uuid =~ ^[0-9a-f]{32}$ && ! -e $out && $(dirname "$out") == "$r" ]]
pin() { jq -n --arg path "$(realpath "$1")" --arg sha "$(sha256sum "$1" | cut -d' ' -f1)" '{path:$path,sha256:$sha}'; }
(cd "$(dirname "$manifest")" && sha256sum --strict --status -c "$(basename "$manifest")")
stage=$(pin "$manifest")
p4="$r/20261126-antigravity-p4-qual-r2/artifacts/p4.d11"
p=$(pin "$p4")
[[ $(jq -r .sha256 <<< "$p") == e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776 ]]
tok="$r/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json"
packet="$r/codex-4417-writer-target-admission.Cznrkyir/packet"
readers="$r/codex-4416-source-entry-train-run-9QZKjAN3"
case "$phase" in
finite)
    [[ $# == 4 && $(basename "$out") == codex-4418-writer-finite-* ]]
    jq -n --arg uuid "$uuid" --arg out "$out" --argjson stage "$stage" --argjson p4 "$p" '{
        schema:"uor-r4.4418-source-writer-finite-go/1",decision:"GO",scope:"source-writer-physical-finite-only",author:"codex",issued_by:"codex",
        order_sha256:"c09344d9305791f044e5cacd0699dc86c50082d7557457a3aaf471ad637657e6",
        sheet_sha256:"c0f21e92a497431bb6b8f3c50ee724ffd0240acfc4f78da9f1c8f2c8657e6844",
        gpu_uuid_hex:$uuid,out:$out,stage_members:$stage,p4:$p4}'
    ;;
fit)
    [[ $# == 5 && $(basename "$out") == codex-4418-writer-run-* ]]
    finite=$(realpath "$5")
    jq -e --arg uuid "$uuid" --argjson s "$stage" '.disposition=="PASS" and .gpu_uuid_hex==$uuid and .stage_members==$s' "$finite" >/dev/null
    jq -n --arg uuid "$uuid" --arg out "$out" --argjson s "$stage" --argjson p4 "$p" --argjson tok "$(pin "$tok")" \
        --argjson fin "$(pin "$finite")" --argjson i "$(pin "$packet/fit.input.jsonl")" --argjson t "$(pin "$packet/fit.truth.jsonl")" \
        --argjson j "$(pin "$packet/internal.input.jsonl")" --argjson a "$(pin "$readers/aligned-441600.uorps")" \
        --argjson b "$(pin "$readers/aligned-441601.uorps")" '{
        schema:"uor-r4.4418-source-writer-go/1",decision:"GO",scope:"opened-train-source-writer-fit-only",
        author:"codex",issued_by:"codex",gpu_uuid_hex:$uuid,out:$out,stage_members:$s,p4:$p4,tokenizer:$tok,physical_finite:$fin,
        order_sha256:"c09344d9305791f044e5cacd0699dc86c50082d7557457a3aaf471ad637657e6",
        sheet_sha256:"c0f21e92a497431bb6b8f3c50ee724ffd0240acfc4f78da9f1c8f2c8657e6844",
        fit_input:$i,fit_truth:$t,internal_input:$j,readers:[{seed:441600,attachment:$a},{seed:441601,attachment:$b}]}'
    ;;
cold)
    [[ $# == 5 && $(basename "$out") == codex-4418-writer-cold-gpu-* ]]
    trained=$(realpath "$5"); fitdir=$(dirname "$trained")
    [[ $(basename "$trained") == fit.json ]]
    (cd "$fitdir" && sha256sum --strict --status -c members.sha256)
    frozen="$r/private-4418-zero-writer-bundles.dkxveX0g/bundles/aligned-441600-masked.uorpw"
    arms=$( { jq -nc --argjson b "$(pin "$frozen")" '{seed:441600,arm:"frozen",bundle:$b}'
        for seed in 441600 441601; do for mode in masked exposed; do
            jq -nc --argjson seed "$seed" --arg mode "$mode" --argjson b "$(pin "$fitdir/$seed-$mode.uorpw")" \
                '{seed:$seed,arm:$mode,bundle:$b}'
        done; done; } | jq -s . )
    jq -n --arg uuid "$uuid" --arg out "$out" --argjson stage "$stage" --argjson arms "$arms" --argjson p4 "$p" --argjson tok "$(pin "$tok")" \
        --argjson b "$(pin "$(dirname "$manifest")/uor-source-writer-device")" --argjson fit "$(pin "$trained")" \
        --argjson members "$(pin "$fitdir/members.sha256")" --argjson blind "$(pin "$r/codex-4418-ordinary-packet.6jxiCAfj/blind.jsonl")" '{
        schema:"uor-r4.4418-physical-cold-go/1",decision:"GO",author:"codex",binary:$b,stage_members:$stage,p4:$p4,tokenizer:$tok,
        fit_result:$fit,fit_members:$members,blind:$blind,bundles:$arms,gpu_uuid_hex:$uuid,out:$out}'
    ;;
*) exit 2;;
esac
