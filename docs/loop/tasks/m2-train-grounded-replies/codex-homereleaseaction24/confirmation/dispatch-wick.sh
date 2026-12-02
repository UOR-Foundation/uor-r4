#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?confirmation root}")
first=$(realpath "${2:?original study root}")
seal=${3:?detached dispatch checksum}
panel="$r/panel/frozen"
raw="$r/raw"
previous="$first/build/target/release/uor-chat"
candidate="$r/build/target/release/uor-chat"
test -s "$r/panel/anchor-complete.utc"
(cd "$r/evidence" && echo "$seal  dispatch.sha256" | sha256sum --strict --quiet -c - && sha256sum --strict --quiet -c dispatch.sha256)
(cd "$r/build/source" && sha256sum --strict --quiet -c "$r/evidence/source.sha256")
mkdir "$raw"
date -u +%FT%T.%NZ > "$raw/start.utc"
for arm in native previous wording correct swapped; do
    exe="$candidate"; mode="$arm"
    if [[ "$arm" == previous ]]; then exe="$previous"; mode=wording; fi
    for group in fresh regress historical abstain; do
        if [[ "$group" == abstain && ( "$arm" == correct || "$arm" == swapped ) ]]; then continue; fi
        out="$raw/$group-$arm"
        bash "$panel/recipe/run-wick.sh" "$panel" "$group" "$exe" "$out" "$mode"
        (cd "$out" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
        cmp <(jq -r '.id' "$out/rows.jsonl" | LC_ALL=C sort) <(LC_ALL=C sort "$panel/$group/runtime-ids.txt")
        jq -es '{issued:length, exited:map(select(.exit==0))|length,
          reached:map(select(.exit==0 and (.record.turns|length)==2))|length}' "$out/rows.jsonl" > "$raw/$group-$arm.reached"
        jq -es --rawfile dispatch "$out/dispatch.tsv" '
          ($dispatch|split("\n")|map(select(length>0)|[scan("[^[:space:]]+")]|{key:.[0],value:.[1]})|from_entries) as $choices |
          all(.[];. as $c|$choices[.id] as $a|$a!=null and ($c.exit!=0 or all(.record.turns[]?;
          .question_reader_trace.selection==(if $a=="none" then "verified_entry_and_opening" else {home_release:$a} end))))' \
            "$out/rows.jsonl" > "$raw/$group-$arm.policy"
        if [[ "$arm" == native ]]; then
            anchor="$r/panel/anchor-$group"
            (cd "$anchor" && sha256sum --strict --quiet -c raw.sha256)
            cmp "$anchor/rows.jsonl" "$out/rows.jsonl"
            for kind in plain trace replay; do diff -qr "$anchor/$kind" "$out/$kind" > "$raw/$group-$kind.parity"; done
        fi
        date -u +%FT%T.%NZ > "$raw/$group-$arm.check"
        if [[ "$group" == abstain ]]; then
            bash "$panel/recipe/abstain-grade-wick.sh" "$panel" "$out" "$r/grades/$group-$arm" "$raw/abstain-native"
        else
            baseline="$r/grades/$group-native/rows.json"
            if [[ "$arm" == native ]]; then baseline="$r/grades/$group-anchor/rows.json"; fi
            bash "$panel/recipe/grade-wick.sh" "$panel" "$group" "$out" "$r/grades/$group-$arm" "$baseline"
        fi
    done
done
(cd "$raw" && sha256sum */{raw.sha256,runtime.sha256,dispatch.tsv} *.check *.policy *.parity *.reached > streams.sha256)
(cd "$r/grades" && sha256sum *-{previous,wording,native,correct,swapped}/grade.sha256 > candidate.sha256)
date -u +%FT%T.%NZ > "$raw/end.utc"
