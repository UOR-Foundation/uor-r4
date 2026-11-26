#!/usr/bin/env bash
source "$(dirname "$0")/common-wick.sh"
c="$s/client"; upstream="$old/client/methods-v1"; tokens="$text_source/client/adapter-v1/audit-tokens.jq"
mode=${1:?stage, finite, or capture}; v=${2:?version}; version "$v"; adapter="$c/methods-$v"
case $mode in
stage)
    pin 0ca3094b573ca368abb3c5dba45a82ebca07052d901a514d2a6f18026fa30389 "$upstream/SHA256SUMS"
    verify "$upstream"; mkdir -p "$c"; mkdir "$adapter"
    sed -e 's/20261126-codex-protected-transport/20261126-codex-all-outranker-interval/g' \
        -e 's/far_only free protected/strongest all ordered-all/g' \
        -e 's@frozen_panel="\$study/panel/panel-v1/held"@frozen_panel=${UOR_BRIDGE_HELD_PANEL:?released panel}@' \
        "$upstream/run-wick.sh" > "$adapter/run-wick.sh"
    grep -Fq 'UOR_BRIDGE_HELD_PANEL' "$adapter/run-wick.sh"
    sed 's/"far_only","free","protected"/"strongest","all","ordered-all"/' "$upstream/common.jq" > "$adapter/common.jq"
    sed -e 's/20261126-codex-protected-transport/20261126-codex-all-outranker-interval/g' \
        -e 's/far_only:\$control,free:\$control,protected:\$control/strongest:$control,all:$control,"ordered-all":$control/' \
        "$upstream/fixture-wick.sh" > "$adapter/fixture-wick.sh"
    cp "$upstream/"{plan,grade,summary}.jq "$adapter"; sha256sum "$upstream/SHA256SUMS" "$tokens" > "$adapter/inputs.sha256"; seal "$adapter"
    ;;
finite)
    f=${3:?new fixture version}; version "$f"; verify "$adapter"
    bash "$adapter/fixture-wick.sh" "fixture-$f"; verify "$c/fixture-$f"
    jq -es 'length==14 and (map(.arm)|unique)==["all","baseline","correct_link","exchanged_link","native","ordered-all","strongest"]' "$c/fixture-$f/plan.jsonl" >/dev/null
    jq -ce -f "$tokens" "$c/fixture-$f/"{take,defer}-grade.json | jq -es 'length==2 and .[0].returned.exact_through_eos and .[1].returned.correct_prefix_at_cap' >/dev/null
    ;;
capture)
    gv=${3:?grade version}; cv=${4:?new capture or refusal version}; version "$gv"; version "$cv"
    gate="$s/grade-$gv/summary.json"; verify "$(dirname "$gate")"; verify "$adapter"
    if ! jq -e '.pass' "$gate" >/dev/null; then
        out="$c/refusal-$cv"; mkdir "$out"
        jq -e 'select(.pass==false and .passing==[] and (.arms|length)==3)|{status:"NOT_RUN",reason:"fresh source gate",passing,arms:(.arms|map_values([.gate|to_entries[]|select(.value==false)|.key]))}' "$gate" > "$out/receipt.json"
        sha256sum "$gate" "$(dirname "$gate")/SHA256SUMS" "$adapter/SHA256SUMS" > "$out/inputs.sha256"; seal "$out"; exit 0
    fi
    pv=${5:?pinned panel version}; version "$pv"; p="$s/panel/panel-$pv"
    listed "$(dirname "$gate")/inputs.sha256" "$p/SHA256SUMS"; verify "$p"; export UOR_BRIDGE_HELD_PANEL="$p/held"
    bash "$adapter/run-wick.sh" capture "$gate" "$(sha "$gate")" "$(dirname "$gate")/endpoints.jsonl" "capture-$cv"
    verify "$c/capture-$cv"; bash "$adapter/run-wick.sh" writer "$c/capture-$cv" "writer-$cv"; verify "$c/writer-$cv"
    out="$c/tokens-$cv"; mkdir "$out"
    jq -ce -f "$tokens" "$c/capture-$cv/grade/"*.jsonl > "$out/tokens.jsonl"
    jq -es 'if length==1792 and (map(.arm)|unique|length)==7 then group_by(.arm)|
        map({arm:.[0].arm,events:length,first_exact:map(select(.first.exact_through_eos))|length,
            returned_exact:map(select(.returned.exact_through_eos))|length,
            exact_pairs:group_by(.pair_id)|map(select(length==2 and all(.[];.returned.exact_through_eos)))|length,
            prefix_at_cap:map(select(.returned.correct_prefix_at_cap))|length,
            first_errors:map(.first.first_differing_id)|group_by(.)|map({id:.[0],n:length}),
            returned_errors:map(.returned.first_differing_id)|group_by(.)|map({id:.[0],n:length})})
        else error("incomplete ordinary client observations") end' "$out/tokens.jsonl" > "$out/summary.json"
    sha256sum "$tokens" "$gate" "$c/capture-$cv/SHA256SUMS" "$c/writer-$cv/SHA256SUMS" > "$out/inputs.sha256"; seal "$out"
    ;;
*) exit 64 ;;
esac
