#!/usr/bin/env bash
set -euo pipefail
umask 077
if [[ $# != 2 ]]; then
    printf '%s\n' 'Usage: prepare-trained.sh WICK_RESTORED_FIT_DIR EXPECTED_FIT_MANIFEST_SHA256' >&2
    exit 2
fi
runs=/mnt/plexpool/uor-r4-corpus/runs
fit=$(realpath -e -- "$1")
manifest_sha=$2
[[ "$fit" == "$runs/"* && "$manifest_sha" =~ ^[a-f0-9]{64}$ ]]
# The fit manifest digest must come from the independently verified device return.
manifest=$fit/members.sha256
[[ -f "$manifest" && ! -L "$manifest" ]]
printf '%s  %s\n' "$manifest_sha" "$manifest" | sha256sum --check --strict --status

client=$runs/private-4418-source-writer-client.Bn3bYQhg/release-target/release/uor-chat
artifact=$runs/20261126-antigravity-p4-qual-r2/artifacts/p4.d11
tokenizer=$runs/20261128-codex-lexical-transfer/portable/inputs/tokenizer.json
blind=$runs/codex-4418-ordinary-packet.6jxiCAfj/blind.jsonl
capture=$runs/private-4418-prefit-release.nhVfTyVG/writer-capture.sh
zero=$runs/private-4418-zero-writer-bundles.dkxveX0g/bundles/aligned-441600-masked.uorpw
reader_root=$runs/codex-4416-source-entry-train-run-9QZKjAN3
client_sha=fd8433b1b12d0b91ea95d740fd1c67c470dd97eee754bc1e0a0de3fc6de2649c
artifact_sha=e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776
state_sha=368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778
tokenizer_sha=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
blind_sha=a5b3ec8bcec9f62da535902d5c8ee4a3b39d7914f70ec43feffac422b35245d6
capture_sha=e7b60166374a952cbf1ab806772056aa1e5d181dd7c79c3791e175966e8b3cdd
zero_sha=ba07b6357662ead6f3b08d892646e262ed7c136ed831fb4796b69790ed5b90a2
reader0_sha=cc880f5b1a871cb53641621c8c41f4b60c1816f6ae8b744a64901039bd41c32f
reader1_sha=ea2f3b7cceb81e03b0b36da27f7b4e2f40bf7169049c0c718485335a08a89ac7
fit_input_sha=6e15614ff0039ce788d89858c7ec6c10f85c192c04606b46b136f6bdbcf060d8
fit_truth_sha=696c59fbb0c3f0873b0b22861988e794b72bbf0d99b55e7f4007732a8dbfd9e1
internal_sha=acc068daccf52efd6cd689223f869988d31635008eb4606d92a405562de526a8
# SHA-256 of compact [step, turn, turn_id, target, prefix_len] JSONL derived
# from the pinned fit input order joined by ID to the pinned fit targets.
teacher_plan_sha=c2335d25c1815d7bdfad5faa2f06d9125508dc53b351639a346dd9431693e9f8

expected_members=(
    441600-exposed-teacher.jsonl
    441600-exposed.uorpw
    441600-masked-teacher.jsonl
    441600-masked.uorpw
    441601-exposed-teacher.jsonl
    441601-exposed.uorpw
    441601-masked-teacher.jsonl
    441601-masked.uorpw
    authorization.fit.json
    authorization.go.json
    fit.json
    gpu-identity.json
    physical-finite.json
    routes.json
)
for name in "${expected_members[@]}"; do
    [[ -f "$fit/$name" && ! -L "$fit/$name" ]]
done
listed=$(LC_ALL=C awk 'length($1)!=64 || $1 ~ /[^a-f0-9]/ || NF!=2 || $2 ~ /[^a-z0-9.-]/ {exit 1} {print $2}' "$manifest")
[[ "$listed" == "$(printf '%s\n' "${expected_members[@]}")" ]]
(cd "$fit" && sha256sum --check --strict --status members.sha256)

jq -e --arg art "$artifact_sha" --arg state "$state_sha" --arg tok "$tokenizer_sha" \
    --arg fi "$fit_input_sha" --arg ft "$fit_truth_sha" --arg ii "$internal_sha" '
    .schema == "uor-r4.4418-source-writer-fit-result/1" and .physical_cuda == true
    and .artifact_sha256 == $art and .p4_state_sha256 == $state and .tokenizer_sha256 == $tok
    and .fit_input_sha256 == $fi and .fit_truth_sha256 == $ft and .internal_input_sha256 == $ii
    and .fit_rows == 36 and .fit_steps == 670 and .internal_blind_rows == 8
    and ([.arms[] | [.seed,.arm]] | sort) ==
        [[441600,"exposed"],[441600,"masked"],[441601,"exposed"],[441601,"masked"]]
    and all(.arms[];
        .mode == .arm and .target_exposures == 5360 and .eos_exposures == 288
        and .bundle_bytes == 66160 and (.bundle_sha256 | test("^[a-f0-9]{64}$"))
        and .bundle == "\(.seed)-\(.arm).uorpw"
        and .teacher_forced == "\(.seed)-\(.arm)-teacher.jsonl"
        and (.teacher_forced_sha256 | test("^[a-f0-9]{64}$"))
        and (.nonzero_words | type) == "number" and .nonzero_words >= 0 and .nonzero_words <= 256
        and (.route_turns.source + .route_turns.no_source + .route_turns.inconclusive) == 36
        and (.epochs | length) == 8 and all(.epochs[]; .rows == 670)
        and .schedule_sha256 == (if .seed == 441600
            then "4026c8e6add4987932cefe92a0628fb63d7317ffa156502e3f4fb66d3e87f214"
            else "26b9cd28db1c9b128ddddbd85cd90980a8019281a9084d68141c35531be039e4" end))
    ' "$fit/fit.json" >/dev/null

go_sha=$(sha256sum "$fit/authorization.go.json" | awk '{print $1}')
finite_sha=$(sha256sum "$fit/physical-finite.json" | awk '{print $1}')
jq -en --arg art "$artifact_sha" --arg tok "$tokenizer_sha" \
    --arg fi "$fit_input_sha" --arg ft "$fit_truth_sha" --arg ii "$internal_sha" \
    --arg r0 "$reader0_sha" --arg r1 "$reader1_sha" --arg go_sha "$go_sha" --arg finite_sha "$finite_sha" \
    --slurpfile gate "$fit/authorization.go.json" --slurpfile auth "$fit/authorization.fit.json" \
    --slurpfile gpu "$fit/gpu-identity.json" --slurpfile finite "$fit/physical-finite.json" '
    $gate[0] as $g | $auth[0] as $a | $gpu[0] as $d | $finite[0] as $p |
    $g.schema=="uor-r4.4418-source-writer-go/1" and $g.decision=="GO"
    and $g.scope=="opened-train-source-writer-fit-only"
    and $g.p4.sha256==$art and $g.tokenizer.sha256==$tok
    and $g.fit_input.sha256==$fi and $g.fit_truth.sha256==$ft and $g.internal_input.sha256==$ii
    and ([$g.readers[] | [.seed,.attachment.sha256]] | sort)==[[441600,$r0],[441601,$r1]]
    and $g.physical_finite.sha256==$finite_sha
    and ($g.gpu_uuid_hex | test("^[a-f0-9]{32}$"))
    and $a.schema=="uor-r4.4418-source-writer-fit/1" and $a.disposition=="PASS"
    and $a.scope==$g.scope and $a.go.sha256==$go_sha and $a.stage_members==$g.stage_members
    and ($a.reviewer|type)=="string" and ($a.reviewer|length)>0
    and ($a.reviewer | ascii_downcase)!=($g.author | ascii_downcase)
    and ($a.reviewer | ascii_downcase)!=($g.issued_by | ascii_downcase)
    and $d.name=="NVIDIA GeForce RTX 4090" and $d.compute_capability==[8,9] and $d.uuid_hex==$g.gpu_uuid_hex
    and $p.schema=="uor-r4.4418-source-writer-finite/1" and $p.disposition=="PASS"
    and $p.gpu_uuid_hex==$g.gpu_uuid_hex and $p.stage_members==$g.stage_members
    ' >/dev/null

printf '%s  %s\n' \
    "$client_sha" "$client" "$artifact_sha" "$artifact" "$tokenizer_sha" "$tokenizer" "$blind_sha" "$blind" \
    "$capture_sha" "$capture" "$zero_sha" "$zero" "$reader0_sha" "$reader_root/aligned-441600.uorps" \
    "$reader1_sha" "$reader_root/aligned-441601.uorps" | sha256sum --check --strict --status
[[ -x "$client" && "$(realpath -e "$capture")" == "$capture" ]]
jq -es 'length==16 and (map(.id)|unique|length)==16 and all(.[];
    keys==["id","messages"] and (.id|test("^[a-f0-9]{64}$")) and (.messages|length)==1
    and (.messages[0]|keys)==["content","role"] and .messages[0].role=="user"
    and (.messages[0].content|type)=="string")' "$blind" >/dev/null

bundle_words() {
    local bundle=$1 seed=$2 mode=$3 raw checksum
    [[ "$(stat -c %s -- "$bundle")" == 66160 ]] || return 1
    [[ "$(head -c 8 -- "$bundle")" == UORPW001 ]] || return 1
    [[ "$(od -An -tu1 -j 72 -N 8 "$bundle" | xargs)" == "$mode 0 0 0 0 0 0 0" ]] || return 1
    raw=$reader_root/aligned-$seed.uorps
    # The old reader header binds the same state and tokenizer. Its words follow at 72.
    cmp -s -i 8:8 -n 64 "$bundle" "$raw" || return 1
    cmp -s -i 80:72 -n 65536 "$bundle" "$raw" || return 1
    checksum=$(head -c 66128 -- "$bundle" | sha256sum | awk '{print $1}') || return 1
    [[ "$(od -An -v -tx1 -j 66128 -N 32 "$bundle" | tr -d '[:space:]')" == "$checksum" ]] || return 1
    od -An -v -tu2 -j 65616 -N 512 "$bundle" | awk '{for(i=1;i<=NF;i++)if($i!=0)n++} END {print n+0}'
}

actual_words=$(bundle_words "$zero" 441600 0)
[[ "$actual_words" == 0 ]]
while IFS=$'\t' read -r seed arm name sha words teacher teacher_sha; do
    printf '%s  %s\n' "$sha" "$fit/$name" | sha256sum --check --strict --status
    mode=0
    if [[ "$arm" == exposed ]]; then mode=1; fi
    actual_words=$(bundle_words "$fit/$name" "$seed" "$mode")
    [[ "$actual_words" == "$words" ]]
    printf '%s  %s\n' "$teacher_sha" "$fit/$teacher" | sha256sum --check --strict --status
    jq -es '
        length==670 and (map(.step)==[range(0;670)])
        and all(.[]; (.target==1 or (.target>=3 and .target<4096))
            and (.turn_id | test("^[a-f0-9]{64}$"))
            and (.prefix_len>=1 and .prefix_len<=2048) and (.source_route==0 or .source_route==1 or .source_route==2)
            and (.source_carry>=0 and .source_carry<65536)
            and (.evaluation|type)=="object")
        and (group_by(.turn) | map(.[0].turn))==[range(0;36)]
        and (group_by(.turn) | all(.[];
            (map(.turn_id)|unique|length)==1
            and (.[-1].target==1) and (map(select(.target==1))|length)==1))
        and (map(.turn_id)|unique|length)==36' "$fit/$teacher" >/dev/null
    plan=$(jq -c '[.step,.turn,.turn_id,.target,.prefix_len]' "$fit/$teacher" | sha256sum | awk '{print $1}')
    [[ "$plan" == "$teacher_plan_sha" ]]
done < <(jq -r '.arms[] | [.seed,.arm,.bundle,.bundle_sha256,.nonzero_words,.teacher_forced,.teacher_forced_sha256] | @tsv' "$fit/fit.json")

out=$(mktemp -d "$runs/codex-4418-ordinary-trained-scope.XXXXXXXX")
jq -n --arg client "$client" --arg client_sha "$client_sha" \
    --arg artifact "$artifact" --arg artifact_sha "$artifact_sha" --arg tokenizer "$tokenizer" --arg tokenizer_sha "$tokenizer_sha" \
    --arg blind "$blind" --arg blind_sha "$blind_sha" --arg capture "$capture" --arg capture_sha "$capture_sha" \
    --arg zero "$zero" --arg zero_sha "$zero_sha" --arg fit_dir "$fit" --arg fit_manifest "$manifest" \
    --arg fit_manifest_sha "$manifest_sha" --slurpfile result "$fit/fit.json" '
    def pin($p;$s): {path:$p,sha256:$s};
    {
        phase:"trained",rows:16,cap:32,concurrency:1,
        client:pin($client;$client_sha),artifact:pin($artifact;$artifact_sha),
        tokenizer:pin($tokenizer;$tokenizer_sha),blind:pin($blind;$blind_sha),script:pin($capture;$capture_sha),
        physical_fit_members:pin($fit_manifest;$fit_manifest_sha),
        bundles: ([{seed:441600,arm:"frozen",path:$zero,sha256:$zero_sha}]
            + [$result[0].arms[] | {seed,arm,path:($fit_dir+"/"+.bundle),sha256:.bundle_sha256}])
    }' > "$out/scope.json"
(cd "$out" && sha256sum scope.json > scope.sha256)
printf '%s\n' "$out/scope.json"
cat "$out/scope.sha256"
