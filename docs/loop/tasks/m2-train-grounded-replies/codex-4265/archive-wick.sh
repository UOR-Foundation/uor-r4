#!/usr/bin/env bash
# Seal measured files on Wick and reproduce the ordinary readback from a new directory.
set -euo pipefail
export LC_ALL=C
recipe=$(realpath "$(dirname "$0")")
arms=(stock token joint)
cohorts=(held role-order regress stops prior)

manifest() (
    cd "$1"
    find . -type f -print0 | sort -z | xargs -0 sha256sum
)

digest() {
    sha256sum "$1" | cut -d' ' -f1
}

verify_restore() (
    archive=$1 destination=$2
    (cd "$archive" && sha256sum --strict --quiet -c archive.sha256)
    mkdir "$destination"
    mkdir "$destination/payload"
    cp -a --reflink=auto "$archive/payload/." "$destination/payload/"
    mkdir "$destination/readback"
    cd "$destination/payload"
    test -z "$(find . ! -type f ! -type d -print -quit)"
    manifest . | cmp "$archive/files.sha256" -
    portable="$PWD/portable"
    panel="$PWD/panel/frozen-v2"
    result="$destination/readback"
    (cd "$portable" && sha256sum --strict --quiet -c portable.sha256)
    (cd "$panel" && sha256sum --strict --quiet -c freeze.sha256)
    sha256sum --strict --quiet -c preflight/vast/teardown.sha256
    (cd device-replay && sha256sum --strict --quiet -c replay.sha256)
    for cohort in "${cohorts[@]}"; do
        (cd "device-replay/$cohort" && sha256sum --strict --quiet -c outcome.sha256)
    done
    (cd results && sha256sum --strict --quiet -c measurements.sha256)
    bash delivery/restore-models.sh restore "$portable/model.d11" "$PWD/prefixes" "$destination/models"
    cp prefixes/models.sha256 "$result/models.sha256"
    test "$(digest "$portable/model.d11")" = "$(jq -er .parent_sha256 trained/train.json)"
    test "$(digest trained/fit-config.json)" = "$(jq -er .binding.fit_config_sha256 trained/train.json)"
    test "$(digest trained/fit.words)" = "$(jq -er .fit_words_sha256 trained/train.json)"
    test "$(digest trained/fit.project.words)" = "$(jq -er .fit_projected_words_sha256 trained/train.json)"
    test "$(digest prefit/fit.request)" = "$(jq -er .fit_request_sha256 trained/train.json)"
    test "$(digest prefit/prefit.json)" = "$(jq -er .prefit_sha256 trained/fit-config.json)"
    test "$(digest dispatch/vast-inputs/bin/device)" = "$(jq -er .device_sha256 trained/fit-config.json)"
    test "$(digest "$panel/train/teacher.jsonl")" = "$(jq -er .binding.train_sha256 trained/train.json)"
    for arm in token joint; do
        for suffix in d11 reader; do
            key=sha256
            if [[ $suffix == reader ]]; then key=reader_sha256; fi
            expected=$(jq -er --arg arm "$arm" --arg key "$key"                 '.artifacts[]|select(.arm==$arm)|.[ $key ]' trained/train.json)
            test "$(digest "$destination/models/$arm.$suffix")" = "$expected"
        done
    done

    mkdir "$destination/grading"
    mkdir "$result"/{grades,replay}
    jq -er '
        .[0].pair as $pair
        | map(select(.pair == $pair)) as $rows
        | if ($rows | map(.completion) | sort) == ["home","stop"]
            then $rows | sort_by(.completion)[] | [.pair,.completion,.id] | @tsv
          else error("first held action pair must contain one stop and one home") end
    ' "$panel/held/reference.json" > "$result/pair.tsv"

    rows=0
    for arm in "${arms[@]}"; do
        if [[ $arm == stock ]]; then
            binary="$portable/signed-stock"
            model="$portable/model.d11"
        else
            binary="$PWD/bin/uor-chat-role-action-final"
            model="$destination/models/$arm.d11"
        fi
        for cohort in "${cohorts[@]}"; do
            raw="$PWD/raw/$arm/$cohort"
            original="$PWD/grades/$arm/$cohort"
            rebound="$destination/grading/$arm/$cohort"
            grade="$result/grades/$arm/$cohort"
            mkdir -p "$(dirname "$rebound")" "$(dirname "$grade")"
            (cd "$raw" && sha256sum --strict --quiet -c raw.sha256)
            (cd "$original" && sha256sum --strict --quiet -c grade.sha256)
            # Verify every original dispatch role against its clean path before
            # rebinding filenames for the unchanged frozen grader.
            cp -al "$raw" "$rebound"
            sha256sum "$binary" "$model" "$portable/tokenizer.json"                 "$panel/$cohort/runtime-ids.txt" "$panel/recipe/capture-wick.sh"                 > "$rebound/dispatch.rebound"
            cmp <(cut -d' ' -f1 "$raw/dispatch.sha256")                 <(cut -d' ' -f1 "$rebound/dispatch.rebound")
            mapfile -t dispatch < <(cut -c67- "$raw/dispatch.sha256")
            cmp "$raw/args.txt" <(printf '%s\n' "${dispatch[0]}" --discrete "${dispatch[1]}" \
                --tokenizer "${dispatch[2]}" --protocol 2 --max-tokens 48 '--script (individual literal user script)')
            mv -T "$rebound/dispatch.rebound" "$rebound/dispatch.sha256"
            manifest "$rebound" | awk '$2 != "./raw.sha256"' > "$destination/rebound.sha256"
            mv -T "$destination/rebound.sha256" "$rebound/raw.sha256"
            bash "$panel/recipe/grade-wick.sh" "$panel" "$cohort" "$rebound" "$grade"
            for name in rows.json summary.json plain-cost.json capture-wall-ns.txt; do
                cmp "$original/$name" "$grade/$name"
            done
            cmp <(cut -d' ' -f1 "$original/references.sha256")                 <(printf '%s\n' "$(digest "$raw/raw.sha256")" "$(digest "$panel/freeze.sha256")")
            rows=$((rows + $(wc -l < "$raw/rows.jsonl")))
            printf '%s\t%s\t%s\n' "$arm" "$cohort" "$(wc -l < "$raw/rows.jsonl")"
        done

        mkdir "$result/replay/$arm"
        while IFS=$'\t' read -r _ action id; do
            rg -qFx "$id" "$panel/held/runtime-ids.txt"
            for mode in plain trace; do
                base="$result/replay/$arm/$action.$mode"
                expected="$PWD/raw/$arm/held/$mode/$id"
                flags=()
                if [[ $mode == trace ]]; then flags=(--question-reader-trace); fi
                status=0
                "$binary" --discrete "$model" --tokenizer "$portable/tokenizer.json"                     --protocol 2 --max-tokens 48 --script "$panel/held/scripts/$id.json"                     "${flags[@]}" > "$base.json" 2> "$base.stderr" || status=$?
                printf '%s\n' "$status" > "$base.exit"
                test "$status" -eq 0
                jq -e '.turns | length == 2' "$base.json" >/dev/null
                for suffix in json stderr exit; do
                    cmp "$expected.$suffix" "$base.$suffix"
                    if [[ $mode == trace ]]; then
                        cmp "$PWD/raw/$arm/held/replay/$id.$suffix" "$base.$suffix"
                    fi
                done
            done
        done < "$result/pair.tsv"
    done > "$result/cohorts.tsv"
    test "$rows" -eq 1632
    cp "$panel/freeze.sha256" "$result/freeze.sha256"

    bash audit/run-wick.sh "$panel" "$PWD/raw" "$result/independent"
    (cd readback && sha256sum --strict --quiet -c readback.sha256)
    cmp readback/readback.sha256 "$result/independent/readback.sha256"
    bash audit/check-wick.sh "$panel" "$result/controls"

    # Receipt compares portable results and excludes regrading references that
    # deliberately name the new clean directory.
    printf '%s\n'         'Verified both reconstructed student artifacts against their measured SHA-256.'         'Regraded 15 arm/cohort captures (1,632 conversations) and reproduced the independent audit.'         'Replayed one held stop/home pair in each arm in both modes (12 ordinary processes).'         > "$result/restore.check"
    (
        cd "$result"
        sha256sum models.sha256 pair.tsv cohorts.tsv freeze.sha256 restore.check             independent/readback.sha256
        find replay -type f -print0 | sort -z | xargs -0 sha256sum
        # jq error diagnostics include the clean input path.
        find controls -type f ! -name '*.stderr' ! -name controls.sha256 -print0 |
            sort -z | xargs -0 sha256sum
        find grades -type f \( -name rows.json -o -name summary.json -o -name plain-cost.json \
            -o -name capture-wall-ns.txt \) -print0 | sort -z | xargs -0 sha256sum
    ) > "$result/readback.sha256"
    (cd "$result" && sha256sum --strict --quiet -c readback.sha256)
)

seal() {
    local run archive signed restore payload item file
    run=$(realpath "${1:?measured run directory}")
    archive=$(realpath -m "${2:?new ZFS archive directory}")
    signed=$(realpath "${3:?signed predecessor portable directory}")
    restore=$(realpath -m "${4:?new clean restore directory}")
    test "$(findmnt -n -o FSTYPE --target "$(dirname "$archive")")" = zfs
    for item in "$run" "$signed" "$(dirname "$restore")"; do
        test "$(stat -c %d "$item")" = "$(stat -c %d "$(dirname "$archive")")"
    done
    case "$archive/" in "$run/"*|"$signed/"*) exit 2 ;; esac
    case "$restore/" in "$run/"*|"$archive/"*|"$signed/"*) exit 2 ;; esac
    test ! -e "$restore"
    test -s "$run/identity/ordinary-complete.utc"
    test -s "$run/readback/readback.sha256"
    test -s "$run/trained/train.json"
    test -s "$run/device-replay/replay.sha256"
    test -s "$run/results/measurements.sha256"

    payload="$archive/payload"
    mkdir "$archive"
    mkdir "$payload"
    (
        cd "$run"
        cp -al --parents -- \
            audit bin build/source build/learner-device.cu build/role-action-device* \
            build/learner-target/release/role-action-learner comparison-stock-final \
            dispatch/{fit-return/prefixes,measure-wick.sh,ordinary.log,rental-replay.sh,restore-models.sh,results-wick.sh} \
            dispatch/{runtime,runtime.sha256,vast-inputs,vast-inputs.tgz} \
            device-replay identity \
            panel/builder/{Cargo.lock,Cargo.toml,main.rs,design.json} \
            panel/builder/*.log panel/builder/target/release/post-home-ordinary-capture \
            panel/frozen panel/frozen-v2 panel/saved-first-probe.json \
            panel/compare-parent-wick.sh prefit raw grades readback results stock \
            stock-active.log "$payload/"
        for item in preflight/* preflight/vast/*; do
            case "$item" in preflight/vast|preflight/vast/evacuation) continue ;; esac
            cp -al --parents "$item" "$payload/"
        done
        cp -al --parents preflight/vast/evacuation/{a4265-output.sha256,a4265-rental.sha256,verified.utc} "$payload/"
        (cd preflight/vast/evacuation && sha256sum --strict --quiet -c a4265-rental.sha256)
        realpath preflight/vast/evacuation/a4265-rental.tgz \
            > "$payload/preflight/vast/evacuation/wick-path.txt"
        mkdir "$payload/trained"
        shopt -s nullglob
        for file in trained/*; do
            case "$file" in *.d11|*.reader) continue ;; esac
            cp -al "$file" "$payload/trained/"
        done
    )
    cp -al "$signed" "$payload/portable"
    (cd "$payload/portable" && sha256sum --strict --quiet -c portable.sha256)
    (cd "$payload/dispatch/vast-inputs" && sha256sum --strict --quiet -c inputs.sha256)
    (cd "$payload/dispatch" && sha256sum --strict --quiet -c runtime.sha256)
    cmp "$payload/portable/model.d11" "$payload/dispatch/vast-inputs/parent.d11"
    cmp "$payload/portable/tokenizer.json" "$payload/dispatch/vast-inputs/tokenizer.json"
    cmp "$payload/dispatch/vast-inputs/bin/learner" "$payload/build/learner-target/release/role-action-learner"
    cmp "$payload/dispatch/vast-inputs/bin/device" "$payload/build/role-action-device-sm89"
    (cd "$payload/build/source" && sha256sum --strict --quiet -c "$payload/preflight/runtime-final/source.sha256")
    (cd "$run/trained" && sha256sum --strict --quiet -c fitted.sha256)
    bash "$recipe/restore-models.sh" pack "$payload/portable/model.d11" "$run/trained" "$payload/prefixes"
    diff -qr "$payload/prefixes" "$payload/dispatch/fit-return/prefixes"
    mkdir "$payload/delivery"
    cp "$recipe"/{archive-wick.sh,restore-models.sh,measure-wick.sh,RESTORE.md} "$payload/delivery/"
    cp -al "$payload/build/source/docs/loop/tasks/m2-train-grounded-replies/codex-4265/learner" "$payload/delivery/"
    test -z "$(find "$payload" ! -type f ! -type d -print -quit)"
    manifest "$payload" > "$archive/files.sha256"
    (cd "$archive" && sha256sum files.sha256 > archive.sha256)
    verify_restore "$archive" "$restore"
    cp "$restore"/readback/{restore.check,readback.sha256} "$archive/"
    (cd "$archive" && sha256sum archive.sha256 restore.check readback.sha256 > archive-identity.sha256)
}

packet() (
    archive=$1
    restored=$2
    out=$3
    (cd "$archive" && sha256sum --strict --quiet -c archive-identity.sha256 archive.sha256)
    (cd "$restored/readback" && sha256sum --strict --quiet -c readback.sha256)
    cmp "$archive/readback.sha256" "$restored/readback/readback.sha256"
    mkdir "$out"
    mkdir "$out/contents"
    contents="$out/contents"
    cp "$archive"/{archive-identity.sha256,archive.sha256,files.sha256,restore.check,readback.sha256} "$contents/"
    (
        cd "$archive/payload"
        cp -R --no-preserve=mode,ownership --parents \
            identity portable/portable.sha256 prefixes prefit \
            delivery/{RESTORE.md,restore-models.sh,measure-wick.sh,learner} \
            dispatch/{rental-replay.sh,results-wick.sh,runtime.sha256,vast-inputs/inputs.sha256} \
            preflight/runtime-final/{source,runtime}.sha256 \
            preflight/{base.utc,device.csv,host.txt,nvcc.txt,storage.txt} \
            preflight/vast/{gpu.csv,idle.pids,inputs.sha256,runtime.sha256,staged.utc,finite-preflight.log,finite-v2.log,finite-v2} \
            preflight/vast/{lease.json,teardown.sha256,rental-down.log,rental-release.log} \
            preflight/vast/evacuation/{a4265-output.sha256,a4265-rental.sha256,verified.utc} \
            preflight/vast/fit-launch/{fit-end.utc,fit-start.utc,fit.resources,train-start.utc} \
            panel/frozen-v2/{freeze.sha256,design.check.json,grade-controls,recipe} \
            trained/{fit-config.json,fit.words,fit.project.words,finite,fitted.sha256,train.json} results \
            device-replay/{completed.utc,replay.sha256} \
            readback/*.summary.json readback/*.contrasts.json \
            readback/readback.sha256 audit/{readback,summary,compare}.jq audit/{run,check}-wick.sh \
            comparison-stock-final/{comparison.sha256,retention.check} "$contents/"
        for cohort in "${cohorts[@]}"; do
            cp --parents "device-replay/$cohort/"{replay.json,outcome.sha256} "$contents/"
        done
        for arm in "${arms[@]}"; do
            for cohort in "${cohorts[@]}"; do
                cp --parents "grades/$arm/$cohort/"{summary.json,plain-cost.json,capture-wall-ns.txt,grade.sha256,references.sha256} \
                    "raw/$arm/$cohort/"{args.txt,dispatch.sha256,raw.sha256,failure-ids.txt} "$contents/"
            done
        done
        mkdir -p "$contents/panel/frozen-v2/held/scripts"
        while IFS=$'\t' read -r _ _ id; do
            cp "panel/frozen-v2/held/scripts/$id.json" "$contents/panel/frozen-v2/held/scripts/"
        done < "$restored/readback/pair.tsv"
    )
    mkdir "$contents/clean-readback"
    cp -a "$restored/readback"/{cohorts.tsv,pair.tsv,replay,controls,models.sha256} "$contents/clean-readback/"
    manifest "$contents" > "$out/MEMBERS.sha256"
    (
        cd "$contents"
        tar --sort=name --mtime='1970-01-01 UTC' --owner=0 --group=0 --numeric-owner -cf - .
    ) | zstd -q -T2 -3 -o "$out/measured.tar.zst"
    (
        cd "$out"
        sha256sum measured.tar.zst MEMBERS.sha256 > SHA256SUMS
        test "$(stat -c%s measured.tar.zst)" -lt "$((24 * 1024 * 1024))"
    )
    mkdir "$out/extracted"
    zstd -qdc "$out/measured.tar.zst" | tar -xf - -C "$out/extracted"
    manifest "$out/extracted" | cmp "$out/MEMBERS.sha256" -
)

publish() (
    local packet=$1 receipts=$2 parent=$3 repo rel revision url file bytes
    local files=(measured.tar.zst MEMBERS.sha256 SHA256SUMS)
    repo=caseyallard/uor-r4-store
    rel="results/codex/learned-role-action-20261125-$(digest "$packet/measured.tar.zst" | cut -c1-12)"
    (cd "$packet" && sha256sum --strict --quiet -c SHA256SUMS)
    test "$(digest "$parent")" = "$(cat "$packet/extracted/prefixes/parent-sha256.txt")"
    export PATH="$HOME/.local/bin:$PATH"
    export HF_ENDPOINT=https://huggingface.co
    hf datasets info "$repo" --expand private --json | jq -e '.private == true' >/dev/null
    mkdir "$receipts"
    mkdir "$receipts/upload"
    for file in "${files[@]}"; do cp "$packet/$file" "$receipts/upload/"; done
    HF_HUB_DISABLE_PROGRESS_BARS=1 hf upload "$repo" "$receipts/upload" "$rel" \
        --repo-type dataset --private --commit-message "Codex: measured learned role and action study" \
        > "$receipts/upload.out"
    url=$(rg -o "https://huggingface\\.co/datasets/$repo/commit/[a-f0-9]{40}" "$receipts/upload.out" | sort -u)
    revision=${url##*/}
    [[ $revision =~ ^[a-f0-9]{40}$ ]]
    hf datasets info "$repo" --revision "$revision" --expand private,sha --json |
        jq -e --arg revision "$revision" '.private == true and .sha == $revision' >/dev/null
    for file in "${files[@]}"; do
        hf download "$repo" "$rel/$file" --repo-type dataset --revision "$revision" \
            --local-dir "$receipts/download" >/dev/null
        cmp "$packet/$file" "$receipts/download/$rel/$file"
    done
    (cd "$receipts/download/$rel" && sha256sum --strict --quiet -c SHA256SUMS)
    mkdir "$receipts/extracted"
    zstd -qdc "$receipts/download/$rel/measured.tar.zst" | tar -xf - -C "$receipts/extracted"
    manifest "$receipts/extracted" | cmp "$receipts/download/$rel/MEMBERS.sha256" -
    bash "$receipts/extracted/delivery/restore-models.sh" restore "$parent" \
        "$receipts/extracted/prefixes" "$receipts/models"
    bytes=0
    for file in "${files[@]}"; do bytes=$((bytes + $(stat -c%s "$packet/$file"))); done
    jq -n --arg path "$rel" --arg revision "$revision" --argjson bytes "$bytes" \
        --arg packet "$(digest "$packet/measured.tar.zst")" \
        --arg members "$(digest "$packet/MEMBERS.sha256")" --arg sums "$(digest "$packet/SHA256SUMS")" \
        '{path:$path,revision:$revision,private:true,files:3,bytes:$bytes,packet_sha256:$packet,
          members_sha256:$members,sha256sums_sha256:$sums,download_and_extraction_verified:true,
          signed_parent_student_reconstruction_verified:true}' \
        > "$receipts/restore-hf.json"
)

case "${1:-}" in
    --seal)
        test "$#" -eq 5
        seal "$2" "$3" "$4" "$5"
        ;;
    --verify)
        test "$#" -eq 3
        archive=$(realpath "$2")
        destination=$(realpath -m "$3")
        (cd "$archive" && sha256sum --strict --quiet -c archive-identity.sha256)
        verify_restore "$archive" "$destination"
        cmp "$archive/readback.sha256" "$destination/readback/readback.sha256"
        ;;
    --packet)
        test "$#" -eq 4
        packet "$(realpath "$2")" "$(realpath "$3")" "$(realpath -m "$4")"
        ;;
    --publish)
        test "$#" -eq 4
        publish "$(realpath "$2")" "$(realpath -m "$3")" "$(realpath "$4")"
        ;;
    *) printf '%s\n' 'Usage: archive-wick.sh --seal RUN ARCHIVE SIGNED_PORTABLE RESTORE' \
        '       archive-wick.sh --verify ARCHIVE NEW_RESTORE' \
        '       archive-wick.sh --packet ARCHIVE RESTORE NEW_PACKET' \
        '       archive-wick.sh --publish PACKET NEW_RECEIPTS SIGNED_PARENT' >&2; exit 2 ;;
esac
