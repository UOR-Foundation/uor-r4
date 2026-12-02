#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?registered Wick run}")
out=$(realpath -m "${2:?new raw directory}")
fit=${3:?detached dispatch digest}
frozen="$r/panel/frozen"
test -s "$r/panel/anchor-complete.utc"
(cd "$r/evidence" && echo "$fit  dispatch.sha256" | sha256sum --strict --quiet -c - &&
  sha256sum --strict --quiet -c dispatch.sha256)
(cd "$r/build/source" && sha256sum --strict --quiet -c "$r/evidence/source.sha256")
mkdir "$out"; cd "$out"
date -u +%FT%T.%NZ > start.utc
for arm in native wording correct swapped; do
    for group in fresh regress historical; do
        state="$out/$group-$arm"
        bash "$frozen/recipe/run-wick.sh" "$frozen" "$group" "$r/build/target/release/uor-chat" "$state" "$arm"
        (cd "$state" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
        jq -es --slurpfile ref "$frozen/$group/reference.json" '
          (map(.id)|sort)==($ref[0]|map(.id)|sort) and
          all(.[];if .exit==0 then ((.record.turns|length)>=1 and (.record.turns|length)<=2)
                    else .record==null end)' "$state/rows.jsonl" > "$group-$arm.coverage"
        jq -es --rawfile dispatch "$state/dispatch.tsv" '
          ($dispatch|split("\n")|map(select(length>0)|[scan("[^[:space:]]+")]|{key:.[0],value:.[1]})|from_entries) as $choices |
          all(.[];. as $case|$choices[.id] as $choice|$choice!=null and
            ($case.exit!=0 or all(.record.turns[];
             .question_reader_trace.selection==(if $choice=="none" then "verified_entry_and_opening"
               else {home_release:$choice} end))))' "$state/rows.jsonl" > "$group-$arm.policy"
        if [[ "$arm" == native ]]; then
            prior="$r/panel/anchor-$group"
            (cd "$prior" && sha256sum --strict --quiet -c raw.sha256)
            cmp "$prior/rows.jsonl" "$state/rows.jsonl"
            for kind in plain trace replay; do diff -qr "$prior/$kind" "$state/$kind" > "$group-$kind.check"; done
        fi
    done
done
sha256sum */{raw.sha256,runtime.sha256,dispatch.tsv} ./*.coverage ./*.check ./*.policy > streams.sha256
date -u +%FT%T.%NZ > end.utc
