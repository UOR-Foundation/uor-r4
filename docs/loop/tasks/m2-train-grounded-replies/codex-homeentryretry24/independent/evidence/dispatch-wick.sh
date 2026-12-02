#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?independent run}")
out=$(realpath -m "${2:?new capture directory}")
fit=${3:?detached FIT digest}
panel="$r/panel/frozen"
original=$(dirname "$r")/20261124-codex-homeentryretry
anchor=$(dirname "$r")/20261124-codex-rolecursor/build/target/release/uor-chat
candidate="$r/build/target/release/uor-chat"
conditional="$original/build/target/release/uor-chat"
test -s "$original/raw/end.utc"
echo "fcabfefe8e5d849f8103092ea79a6e8e2a24217afb6b8b20309d493dc3522b04  $conditional" |sha256sum --strict --quiet -c -
echo "8be721e21bcf5b1bc353d26c8d9394d0937d675093c929a1036846673eeff60e  $anchor" |sha256sum --strict --quiet -c -
(cd "$r/evidence" && echo "$fit  FIT.sha256" |sha256sum --strict --quiet -c - && sha256sum --strict --quiet -c FIT.sha256)
(cd "$r/build/source" && sha256sum --strict --quiet -c "$r/evidence/source.sha256")
mkdir "$out"; cd "$out"
date -u +%FT%T.%NZ > start.utc
base=(--question-reader-pair-agreement --question-reader-role --question-reader-cursor)
for label in baseline entry opener both wrong_entry wrong_opener conditional_opener conditional_both; do
    arm=$label; client=$candidate
    if [[ $label == conditional_* ]]; then arm=${label#conditional_}; client=$conditional; fi
    case "$arm" in
        baseline) name=question_role_and_cursor; flags=() ;;
        entry) name=verified_entry; flags=(--question-reader-home-entry) ;;
        opener) name=retained_opening; flags=(--question-reader-keep-opening) ;;
        both) name=verified_entry_and_opening; flags=(--question-reader-home-entry --question-reader-keep-opening) ;;
        wrong_entry) name=wrong_entry; flags=(--question-reader-home-rival) ;;
        wrong_opener) name=wrong_entry_and_opening; flags=(--question-reader-home-rival --question-reader-keep-opening) ;;
    esac
    for group in fresh regress; do
        state="$out/$group-$label"
        bash "$panel/recipe/run-wick.sh" "$panel" "$group" "$client" "$state" "$arm"
        cmp "$state/ablation.txt" <(printf '%s\n' "$client" "${base[@]}" "${flags[@]}")
        (cd "$state" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
        jq -es --arg name "$name" --slurpfile ref "$panel/$group/reference.json" '
          (map(.id)|sort)==($ref[0]|map(.id)|sort) and
          all(.[]; .exit!=0 or ([.record.turns[].question_reader_trace.selection]|all(.==$name)))' \
          "$state/rows.jsonl" > "$group-$label.selection"
        if [[ $arm == baseline ]]; then
            prior="$r/panel/anchor-$group"
            (cd "$prior" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
            cmp "$prior/ablation.txt" <(printf '%s\n' "$anchor" "${base[@]}")
            cmp "$prior/rows.jsonl" "$state/rows.jsonl"
            for kind in plain trace replay; do diff -qr "$prior/$kind" "$state/$kind" > "$group-$kind.check"; done
        fi
    done
done
sha256sum */{raw.sha256,runtime.sha256,ablation.txt} ./*.selection ./*.check > streams.sha256
date -u +%FT%T.%NZ > end.utc
