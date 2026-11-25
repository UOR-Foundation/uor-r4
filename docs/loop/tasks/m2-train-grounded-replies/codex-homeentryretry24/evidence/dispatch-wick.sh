#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
out=$(realpath -m "${2:?new output root}")
fit=${3:?detached FIT digest}
panel="$r/panel/frozen"
bin="$r/build/target/release/uor-chat"
old=$(dirname "$r")/20261124-codex-rolecursor/build/target/release/uor-chat
(cd "$r/evidence" && echo "$fit  FIT.sha256" | sha256sum --strict --quiet -c - && sha256sum --strict --quiet -c FIT.sha256)
(cd "$r/build/source" && sha256sum --strict --quiet -c "$r/evidence/source.sha256")
mkdir "$out"; cd "$out"
date -u +%FT%T.%NZ > start.utc
for arm in baseline entry opener both wrong_entry wrong_opener; do
    case "$arm" in
      baseline) name=question_role_and_cursor; flags=() ;;
      entry) name=verified_entry; flags=(--question-reader-home-entry) ;;
      opener) name=retained_opening; flags=(--question-reader-keep-opening) ;;
      both) name=verified_entry_and_opening; flags=(--question-reader-home-entry --question-reader-keep-opening) ;;
      wrong_entry) name=wrong_entry; flags=(--question-reader-home-rival) ;;
      wrong_opener) name=wrong_entry_and_opening; flags=(--question-reader-home-rival --question-reader-keep-opening) ;;
    esac
    for group in fresh regress; do
        state="$out/$group-$arm"
        bash "$panel/recipe/run-wick.sh" "$panel" "$group" "$bin" "$state" "$arm"
        cmp "$state/ablation.txt" <(printf '%s\n' "$bin" --question-reader-pair-agreement --question-reader-role --question-reader-cursor "${flags[@]}")
        (cd "$state" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
        jq -es --arg name "$name" --slurpfile ref "$panel/$group/reference.json" '
           (map(.id)|sort)==($ref[0]|map(.id)|sort) and
           all(.[]; .exit!=0 or ([.record.turns[].question_reader_trace.selection]|all(.==$name)))' "$state/rows.jsonl" > "$group-$arm.selection"
        if [[ $arm == baseline ]]; then
            anchor="$r/panel/anchor-$group"
            echo "8be721e21bcf5b1bc353d26c8d9394d0937d675093c929a1036846673eeff60e  $old" | sha256sum --strict --quiet -c -
            (cd "$anchor" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
            cmp "$anchor/ablation.txt" <(printf '%s\n' "$old" --question-reader-pair-agreement --question-reader-role --question-reader-cursor)
            cmp "$anchor/rows.jsonl" "$state/rows.jsonl"
            for kind in trace plain replay; do diff -qr "$anchor/$kind" "$state/$kind" > "$group-$kind.check"; done
        fi
    done
done
sha256sum */{raw.sha256,runtime.sha256,ablation.txt} ./*.selection ./*.check > streams.sha256
date -u +%FT%T.%NZ > end.utc
