#!/usr/bin/env bash
# Package the completed Wick study and check it from a clean extraction.
set -euo pipefail
export LC_ALL=C
groups=(fresh regress stops)
arms=(stock baseline {native,job,home}-{native,correct,swapped})

check_seal() {
    (cd "$1" && sha256sum --strict --quiet -c "$2")
}

# Check an original manifest against the relocated files in their recorded order.
check_relocated() {
    local manifest=$1
    shift
    cmp <(cut -d' ' -f1 "$manifest") <(sha256sum "$@" | cut -d' ' -f1)
}

verify_restore() {
    local archive=$1 restored=$2 group arm raw grades reference count total=0 streams=0
    local id home third dispatch mode code cases=0 trace_count=0 view binary script extension
    local options=() checks=() action=() flags=()
    local model=portable/model.d11 codec=portable/tokenizer.json
    local panel=panel/frozen
    cd "$archive"
    sha256sum --strict --quiet -c archive.sha256
    mkdir "$restored"
    zstd -dq -c evidence.tar.zst | tar -C "$restored" -xf -
    cd "$restored"
    sha256sum --strict --quiet -c "$archive/files.sha256"
    sha256sum --strict --quiet -c evidence/dispatch.sha256
    mkdir -p readback/{grades,replay}
    check_seal portable portable.sha256
    check_seal "$panel" freeze.sha256
    check_seal panel/frozen-before-dispatch-revision freeze.sha256
    check_seal panel/frozen-dispatch-parse-failure freeze.sha256
    check_seal . build.sha256
    check_seal checks checks.sha256
    check_seal attempts/preflight-v1 preserved.sha256
    check_seal anchor.stock anchor.sha256
    check_seal anchor.recovered anchor.sha256
    check_seal raw streams.sha256
    check_seal grades grades.sha256
    check_seal results results.sha256
    check_seal audit audit.sha256
    check_seal reconciliation agreement.sha256
    check_seal published published.sha256
    check_relocated "$panel/stock.sha256" portable/signed-stock
    check_relocated "$panel/recovered.sha256" portable/signed-development
    sed -n '2,3p' "$panel/fixed.sha256" > readback/model-codec-binding.sha256
    check_relocated readback/model-codec-binding.sha256 "$model" "$codec"

    printf 'group\tarm\trows\trows_sha256\tsummary_sha256\n' > readback/grades.tsv
    for group in "${groups[@]}"; do
        reference="$panel/$group/reference.json"
        case "$group" in fresh) count=128 ;; regress|stops) count=16 ;; esac
        for arm in "${arms[@]}"; do
            raw="raw/$group/$arm"
            grades="grades/$group/$arm"
            view="readback/grades/$group/$arm"
            mkdir -p "$view"
            check_seal "$raw" raw.sha256
            check_seal "$grades" grade.sha256
            check_relocated "$grades/inputs.sha256" "$panel/freeze.sha256" "$raw/raw.sha256" "$reference"
            test ! -s "$raw/replay-mismatches.txt"
            jq -es --argjson count "$count" 'length==$count and all(.[]; .exit==0 and (.record.turns|length)==2)' \
                "$raw/rows.jsonl" >/dev/null
            jq -en --argjson test false --slurpfile reference "$reference" --slurpfile raw "$raw/rows.jsonl" \
                --slurpfile codec "$codec" -f "$panel/recipe/grade.jq" > "$view/rows.json"
            jq -e --slurpfile reference "$reference" -f "$panel/recipe/summary.jq" "$view/rows.json" > "$view/summary.json"
            cmp "$view/rows.json" "$grades/rows.json"
            cmp "$view/summary.json" "$grades/summary.json"
            cmp <(sed -n '/  \.\/rows\.json$/p; /  \.\/summary\.json$/p' "$grades/grade.sha256") \
                <(cd "$view" && sha256sum ./rows.json ./summary.json)
            printf '%s\t%s\t%s\t%s\t%s\n' "$group" "$arm" "$count" \
                "$(sha256sum "$view/rows.json" | cut -d' ' -f1)" \
                "$(sha256sum "$view/summary.json" | cut -d' ' -f1)" >> readback/grades.tsv
            total=$((total+count))
            streams=$((streams+1))
        done
    done
    test "$streams" = 33
    test "$total" = 1760

    # Replay two opposite-action pairs covering both declaration orders.
    # The sealed dispatch contains only the recorded control policy, as at exposure.
    jq -er '.[0].wording as $wording | [.[]|select(.fact==0 and .wording==$wording)] |
        if length!=4 or ([.[].order]|sort)!=[0,0,1,1] or
           ([group_by(.order)[]|map(.completion)|sort])!=[["home","stop"],["home","stop"]]
        then error("expected two matched pairs in both fact orders")
        else .[].id end' "$panel/fresh/reference.json" > readback/sampled-ids.txt
    printf 'arm\trow\tmode\tjson_sha256\tstderr_sha256\texit_sha256\n' > readback/replay.tsv
    for arm in "${arms[@]}"; do
        raw="raw/fresh/$arm"
        view="readback/replay/$arm"
        mkdir -p "$view"/{plain,trace}
        if [[ $arm == stock ]]; then binary=binaries/stock; else binary=binaries/development; fi
        check_relocated "$raw/runtime.sha256" "$binary" "$model" "$codec" \
            "$panel/fresh/runtime-ids.txt" "$panel/oracle/fresh.json" "$panel/recipe/run-wick.sh"
        mapfile -t options < "$raw/ablation.txt"
        options=("${options[@]:1:${#options[@]}-3}")
        while IFS= read -r id; do
            dispatch=$(awk -v id="$id" '$1==id { print; rows++ } END { if (rows!=1) exit 1 }' "$raw/dispatch.tsv")
            read -r _ home third <<< "$dispatch"
            script="$panel/fresh/scripts/$id.json"
            action=()
            case "$home" in
                none) ;;
                stop|repeat) action+=(--question-reader-home-action "$home") ;;
                *) return 1 ;;
            esac
            case "$third" in
                none) ;;
                native|stop|home) action+=(--question-reader-third-release "$third") ;;
                *) return 1 ;;
            esac
            for mode in plain trace; do
                flags=()
                if [[ $mode == trace ]]; then flags=(--question-reader-trace); fi
                code=0
                "$binary" --discrete "$model" --tokenizer "$codec" --protocol 2 --max-tokens 48 \
                    "${options[@]}" "${action[@]}" --script "$script" "${flags[@]}" \
                    > "$view/$mode/$id.json" 2> "$view/$mode/$id.txt" || code=$?
                printf '%s\n' "$code" > "$view/$mode/$id.exit"
                test "$code" = 0
                for extension in json txt exit; do
                    cmp "$view/$mode/$id.$extension" "$raw/$mode/$id.$extension"
                    if [[ $mode == trace ]]; then
                        cmp "$view/$mode/$id.$extension" "$raw/replay/$id.$extension"
                    fi
                done
                mapfile -t checks < <(sha256sum "$view/$mode/$id".{json,txt,exit} | cut -d' ' -f1)
                printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$arm" "$id" "$mode" "${checks[@]}" >> readback/replay.tsv
            done
            jq -e '(.turns|length)==2 and all(.turns[]; .question_reader_trace.first|type=="array")' \
                "$view/trace/$id.json" >/dev/null
            cmp <(jq -Se . "$view/plain/$id.json") \
                <(jq -Se 'del(.turns[].question_reader_trace)' "$view/trace/$id.json")
            cases=$((cases+1))
            trace_count=$((trace_count+1))
        done < readback/sampled-ids.txt
    done
    test "$cases" = 44
    test "$trace_count" = 44
    printf 'Verified %s archived files. Regraded %s streams (%s rows). Replayed %s plain and %s traced two-turn conversations.\n' \
        "$(wc -l < "$archive/files.sha256")" "$streams" "$total" "$cases" "$trace_count" > readback/restore.check
    (cd readback && sha256sum restore.check grades.tsv replay.tsv sampled-ids.txt > readback.sha256)
    cat readback/restore.check
}

if [[ ${1:-} == --verify ]]; then
    archive=$(realpath "${2:?archive directory}")
    restored=$(realpath -m "${3:?new extraction directory}")
    verify_restore "$archive" "$restored"
    cmp "$archive/readback.sha256" "$restored/readback/readback.sha256"
    exit
fi

run=$(realpath "${1:?completed Wick study}")
archive=$(realpath -m "${2:?new Wick archive directory}")
manifest=$(realpath "${3:?pre-run manifest inside the study}")
cd "$run"
test "$(findmnt -n -o FSTYPE --target "$(dirname "$archive")")" = zfs
test "$manifest" = "$run/evidence/dispatch.sha256"
case "$archive" in "$run"|"$run"/*) exit 2 ;; esac
sha256sum --strict --quiet -c "$manifest"
for dir in raw grades results audit reconciliation published; do
    test -d "$dir"
done
check_seal raw streams.sha256
check_seal grades grades.sha256
check_seal results results.sha256
check_seal audit audit.sha256
check_seal reconciliation agreement.sha256
check_seal published published.sha256
mkdir "$archive"
mkdir "$archive/portable"
panel=panel/frozen
mapfile -t fixed < <(sed 's/.*  //' "$panel/fixed.sha256")
cp --reflink=auto "${fixed[1]}" "$archive/portable/model.d11"
cp --reflink=auto "${fixed[2]}" "$archive/portable/tokenizer.json"
cp --reflink=auto "$(sed 's/.*  //' "$panel/stock.sha256")" "$archive/portable/signed-stock"
cp --reflink=auto "$(sed 's/.*  //' "$panel/recovered.sha256")" "$archive/portable/signed-development"
(
    cd "$archive/portable"
    sha256sum model.d11 tokenizer.json signed-stock signed-development > portable.sha256
)

{
    find raw grades results audit reconciliation published anchor.stock anchor.recovered binaries checks logs \
        panel preparation attempts controls-source controls-* audit-source audit-control evidence delivery \
        \( -name '.*' -o -name target \) -prune -o -type f -print
    printf '%s\n' panel/build/target/release/post-home-ordinary-capture
    printf '%s\n' ./*.sh ./*.jq source.sha256 workspace.git-blobs build.sha256 "${manifest#"$run"/}"
    # Archive every input to the original dispatch, including its registered Markdown.
    cut -c67- "$manifest"
    # The recorded Cargo inputs include specific tracked dotfiles, such as .cargo/config.toml.
    cut -d' ' -f2- workspace.git-blobs | sed 's|^|build/source/|'
    printf '%s\n' build/source/rust-toolchain.toml
} | sed 's|^\./||' | sort -u > "$archive/paths.txt"

(
    cd build/source
    cmp <(cut -d' ' -f1 "$run/workspace.git-blobs") \
        <(cut -d' ' -f2- "$run/workspace.git-blobs" | git hash-object --stdin-paths)
    sha256sum --strict --quiet -c "$run/source.sha256"
)
while IFS= read -r file; do
    case "$file" in ''|/*|../*|*/../*|*/..) exit 2 ;; esac
    test -f "$file" && test ! -L "$file"
done < "$archive/paths.txt"
xargs -d '\n' sha256sum < "$archive/paths.txt" > "$archive/files.sha256"
(
    cd "$archive"
    sha256sum portable/{model.d11,tokenizer.json,signed-stock,signed-development,portable.sha256}
) >> "$archive/files.sha256"
tar --no-recursion -cf - -T "$archive/paths.txt" -C "$archive" \
    portable/{model.d11,tokenizer.json,signed-stock,signed-development,portable.sha256} |
    zstd -q -T2 -3 -o "$archive/evidence.tar.zst"
(
    cd "$archive"
    sha256sum evidence.tar.zst files.sha256 paths.txt > archive.sha256
)
verify_restore "$archive" "$archive/restored"
cp "$archive/restored/readback/restore.check" "$archive/restore.check"
cp "$archive/restored/readback/readback.sha256" "$archive/readback.sha256"
(
    cd "$archive"
    sha256sum archive.sha256 evidence.tar.zst restore.check readback.sha256 > archive-identity.sha256
)
