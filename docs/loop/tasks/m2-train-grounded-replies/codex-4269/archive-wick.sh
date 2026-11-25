#!/usr/bin/env bash
# Preserve the executable evidence on Wick and upload only the compact private packet.
set -euo pipefail

digest() { sha256sum "$1" | cut -d' ' -f1; }
manifest() { (cd "$1" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 -r sha256sum); }
verify_archive() { manifest "$1/payload" | cmp "$1/files.sha256" -; }
recipe=$(realpath "$(dirname "$0")")
mode=${1:?seal, pack, verify, publish, or replay}
shift

case "$mode" in
seal)
    test "$#" -ge 3
    run=$(realpath "$1")
    predecessor=$(realpath "$2")
    archive=$(realpath -m "$3")
    shift 3
    test "$(findmnt -no FSTYPE --target "$run")" = zfs
    (cd "$predecessor/signed" && sha256sum --strict --quiet -c SHA256SUMS)
    zstd -qt "$run/authority/source.tar.zst"
    sha256sum --strict --quiet -c "$run/authority/source.sha256"
    sha256sum --strict --quiet -c "$run/authority/clean-replay.sha256"
    (cd "$run/models-v1" && sha256sum --strict --quiet -c models.sha256)
    (cd "$run/panel/frozen-v2" && sha256sum --strict --quiet -c freeze.sha256)
    for arm in stock previous; do
        test -s "$run/ordinary-v1/$arm/raw/held/dispatch.sha256"
        head -n3 "$run/ordinary-v1/$arm/raw/held/dispatch.sha256" | sha256sum --strict --quiet -c -
    done
    test ! -e "$archive"
    stage=$(mktemp -d "$archive.pending.XXXXXX")
    mkdir "$stage/payload"
    data="$stage/payload"
    cp -al "$predecessor/signed" "$data/signed"
    ln "$predecessor/fit/legacy-admit.d11" "$data/signed/legacy-admit.d11"
    mkdir "$data/instrument" "$data/delivery" "$data/panel"
    cp "$recipe"/{archive-wick.sh,RESTORE.md,ORDER.md,PRE-RUN.md} "$data/delivery/"
    cp "$recipe/audit/FIT.md" "$data/delivery/"
    cp -a "$recipe/panel" "$data/delivery/panel"
    for arm in stock previous; do
        read -r _ executable < "$run/ordinary-v1/$arm/raw/held/dispatch.sha256"
        ln "$executable" "$data/instrument/$arm-uor-chat"
    done
    ln "$run/build/target/release/"{uor-chat,window-bridge} "$data/instrument/"
    ln "$run/build/parity-target/release/window-bridge" "$data/instrument/window-bridge-int"
    ln "$run/build/ending-target/release/ending-differential" "$data/instrument/"
    ln "$run/pair-build-v1/"{pair-cuda,target/release/window-pair} "$data/instrument/"
    ln "$run/ending-build-v1/ending-device" "$data/instrument/"
    (cd "$run" && cp -al --parents build/*.log build/*.time "$data/")
    cp -al "$run/"{authority,ending-finite-v1,ending-fit-v1,frames-v1,launches,models-v1,pair-finite-v1,pair-fit-v1} "$data/"
    cp -al "$run/"{bridge-replay-v1,ending-build-v1,ending-int-scan-v1,ending-fit-int-v1,frames-int-v1,pair-int-build-v1,pair-finite-int-v1,pair-fit-int-v1,repacked-int-v1,teacher-int-build-v1} "$data/"
    cp -al "$run/panel/"{train-v3,frozen-v2,novelty-v1,train-novelty-v1,grade-check-v2,readback-finite-v2} "$data/panel/"
    for member in "$@"; do
        case "$member" in /*|../*|*/../*|*/..|..) exit 2 ;; esac
        (cd "$run" && cp -al --parents -- "$member" "$data/")
    done
    test -z "$(find "$data" ! -type f ! -type d -print -quit)"
    manifest "$data" > "$stage/files.sha256"
    verify_archive "$stage"
    chmod --reference="$data" "$stage"
    mv -T --no-clobber "$stage" "$archive"
    test ! -e "$stage"
    ;;
pack)
    test "$#" -ge 2
    archive=$(realpath "$1")
    packet=$(realpath -m "$2")
    shift 2
    verify_archive "$archive"
    data="$archive/payload"
    mkdir "$packet" "$packet/members" "$packet/upload"
    members="$packet/members"
    mkdir "$members/"{models,prefixes,fit}
    jq -n --arg sha256 "$(digest "$archive/files.sha256")" --argjson files "$(wc -l < "$archive/files.sha256")" \
        '{sha256:$sha256,files:$files}' > "$members/zfs-manifest.json"
    cp "$data/delivery/"{ORDER.md,PRE-RUN.md,FIT.md} "$members/"
    cp "$recipe/archive-wick.sh" "$members/"
    cp "$data/models-v1/"{manifest.json,models.sha256,config.json} "$members/models/"
    mkdir "$members/panel"
    cp "$data/panel/frozen-v2/"{design.json,freeze.utc} "$members/panel/"
    digest "$data/panel/frozen-v2/freeze.sha256" > "$members/panel/freeze-manifest-sha256.txt"
    cp "$data/authority/"{fit-config.json,ending-train-differential.json,ending-held-differential.json,frame-eligibility.json,train-inputs.sha256,clean-replay.sha256,source-revision.txt} "$members/fit/"
    digest "$data/authority/source.tar.zst" > "$members/fit/source-tar-sha256.txt"
    (cd "$data" && cp --parents pair-{finite,fit}-int-v1/*.json ending-fit-int-v1/fit.json* frames-int-v1/frames.json "$members/")
    for member in "$@"; do
        case "$member" in
            /*|../*|*/../*|*/..|..) exit 2 ;;
            *.json|*.sha256|*.tsv|*.txt|*.md|*.utc) (cd "$data" && cp --parents -- "$member" "$members/") ;;
            *) exit 2 ;;
        esac
    done
    parent="$data/signed/parent.d11"
    base=$(stat -c %s "$parent")
    printf '%s\n' "$base" > "$members/prefixes/parent-size.txt"
    digest "$parent" > "$members/prefixes/parent-sha256.txt"
    jq -er '.[] | [.arm,.bytes,.sha256] | @tsv' "$members/models/manifest.json" > "$members/models/arms.tsv"
    while read -r arm size hash; do
        model="$data/models-v1/$arm.d11"
        test "$(digest "$model")" = "$hash"
        test "$(stat -c %s "$model")" = "$size"
        test "$size" -gt "$base"
        cmp "$parent" <(tail -c "$base" "$model")
        head -c "$((size-base))" "$model" > "$members/prefixes/$arm.prefix"
    done < "$members/models/arms.tsv"
    manifest "$members" > "$packet/upload/MEMBERS.sha256"
    (cd "$members" && tar --sort=name --mtime='1970-01-01 UTC' --owner=0 --group=0 --numeric-owner -cf - .) |
        zstd -q -T2 -3 -o "$packet/upload/measured.tar.zst"
    (cd "$packet/upload" && sha256sum MEMBERS.sha256 measured.tar.zst > SHA256SUMS)
    ;;
verify)
    test "$#" -eq 3
    upload=$(realpath "$1")
    parent=$(realpath "$2")
    restored=$(realpath -m "$3")
    (cd "$upload" && sha256sum --strict --quiet -c SHA256SUMS)
    mkdir "$restored" "$restored/members" "$restored/models"
    zstd -qdc "$upload/measured.tar.zst" | tar -xf - -C "$restored/members"
    members="$restored/members"
    manifest "$members" | cmp "$upload/MEMBERS.sha256" -
    test "$(digest "$parent")" = "$(cat "$members/prefixes/parent-sha256.txt")"
    test "$(stat -c %s "$parent")" = "$(cat "$members/prefixes/parent-size.txt")"
    jq -er '.[] | [.arm,.bytes,.sha256] | @tsv' "$members/models/manifest.json" | cmp "$members/models/arms.tsv" -
    cmp -s <(cut -f1 "$members/models/arms.tsv" | LC_ALL=C sort) \
        <(printf '%s\n' native-all native-left native-right ordered-all ordered-left ordered-right permuted-all)
    while read -r arm size hash; do
        model="$restored/models/$arm.d11"
        cat "$members/prefixes/$arm.prefix" "$parent" > "$model"
        test "$(stat -c %s "$model")" = "$size"
        test "$(digest "$model")" = "$hash"
    done < "$members/models/arms.tsv"
    ;;
publish)
    test "$#" -eq 4
    upload=$(realpath "$1")
    parent=$(realpath "$2")
    repo=$3
    receipts=$(realpath -m "$4")
    mkdir "$receipts"
    sum=$(digest "$upload/measured.tar.zst")
    rel="results/codex/window-pair-ending-20261125-${sum:0:12}"
    repo_state=$(hf datasets info "$repo" --expand private,siblings,sha --json |
        jq -ec --arg prefix "$rel/" 'select(.private == true and (.siblings | type == "array")) |
            {revision:.sha, exists:any(.siblings[]; (.rfilename | startswith($prefix)))}')
    if [[ $(jq -r '.exists' <<< "$repo_state") == true ]]; then
        revision=$(jq -r '.revision' <<< "$repo_state")
    else
        HF_HUB_DISABLE_PROGRESS_BARS=1 hf upload "$repo" "$upload" "$rel" --repo-type dataset --private \
            --commit-message "Codex: window pairs and single-prompt ending measurements" > "$receipts/upload.log"
        url=$(rg -o "https://huggingface\\.co/datasets/$repo/commit/[a-f0-9]{40}" "$receipts/upload.log" | sort -u)
        revision=${url##*/}
    fi
    [[ $revision =~ ^[0-9a-f]{40}$ ]]
    hf datasets info "$repo" --revision "$revision" --expand private,sha --json |
        jq -e --arg rev "$revision" '.private == true and .sha == $rev' >/dev/null
    bytes=0
    for name in MEMBERS.sha256 SHA256SUMS measured.tar.zst; do
        hf download "$repo" "$rel/$name" --repo-type dataset --revision "$revision" --local-dir "$receipts/download" >/dev/null
        cmp "$upload/$name" "$receipts/download/$rel/$name"
        bytes=$((bytes + $(stat -c %s "$upload/$name")))
    done
    bash "$recipe/archive-wick.sh" verify "$receipts/download/$rel" "$parent" "$receipts/restored"
    jq -n --arg revision "$revision" --arg path "$rel" --arg packet "$sum" --argjson bytes "$bytes" \
        --argjson members "$(wc -l < "$upload/MEMBERS.sha256")" \
        '{revision:$revision,path:$path,private:true,bytes:$bytes,sha256:$packet,files:3,members:$members,
          downloaded_and_verified:true,reconstructed_models:7}' > "$receipts/result.json"
    ;;
replay)
    test "$#" -eq 4
    archive=$(realpath "$1")
    models=$(realpath "$2")
    out=$(realpath -m "$3")
    raw_dir=$4
    verify_archive "$archive"
    data="$archive/payload"
    mkdir "$out"
    witness="$data/preservation-v1/ordered-permuted-witness.json"
    cmp "$witness" "$models/../members/preservation-v1/ordered-permuted-witness.json"
    if jq -e '.selected == true' "$witness" >/dev/null; then
        jq -er '.pair.rows[]' "$witness" > "$out/cases.txt"
    else
        jq -er '[.[] | select(.admission_pair != null)] | group_by(.admission_pair) |
            map(select(length == 2 and (map(.admission)|sort) == ["defer","take"])) | first | .[] | .id' \
            "$data/panel/frozen-v2/held/reference.json" > "$out/cases.txt"
    fi
    test "$(wc -l < "$out/cases.txt")" -eq 2
    test "$(sort -u "$out/cases.txt" | wc -l)" -eq 2
    for arm in ordered-all permuted-all; do
        {
            digest "$data/instrument/uor-chat"
            digest "$models/$arm.d11"
            digest "$data/signed/tokenizer.json"
        } | cmp - <(head -n3 "$data/$raw_dir/$arm/raw/held/dispatch.sha256" | cut -d' ' -f1)
    done
    checks=0
    while read -r id; do
        [[ $id =~ ^[A-Za-z0-9_-]+$ ]]
        for arm in ordered-all permuted-all; do
            for format in plain trace; do
                flags=()
                if [[ $format == trace ]]; then flags=(--question-reader-trace); fi
                target="$out/$arm-$format-$id"
                raw="$data/$raw_dir/$arm/raw/held/$format/$id"
                code=0
                "$data/instrument/uor-chat" --discrete "$models/$arm.d11" --tokenizer "$data/signed/tokenizer.json" \
                    --protocol 2 --max-tokens 48 --script "$data/panel/frozen-v2/held/scripts/$id.json" "${flags[@]}" \
                    > "$target.json" 2> "$target.stderr" || code=$?
                test "$code" -eq 0 && test "$code" = "$(cat "$raw.exit")"
                cmp "$target.json" "$raw.json"
                cmp "$target.stderr" "$raw.stderr"
                checks=$((checks+1))
            done
        done
    done < "$out/cases.txt"
    test "$checks" -eq 8
    jq -n --argjson checks "$checks" --arg archive "$(digest "$archive/files.sha256")" \
        --rawfile cases "$out/cases.txt" --arg witness "$(digest "$witness")" \
        '{ordinary_processes:$checks,all_stdout_stderr_exit_equal:true,zfs_manifest:$archive,witness_sha256:$witness,
          pair_members:($cases | split("\n") | map(select(length>0)))}' \
        > "$out/readback.json"
    ;;
*)
    printf '%s\n' \
        'Usage: archive-wick.sh seal RUN PREDECESSOR_PAYLOAD NEW_ARCHIVE [RUN_MEMBER ...]' \
        '       archive-wick.sh pack ARCHIVE NEW_PACKET [ARCHIVED_RECEIPT ...]' \
        '       archive-wick.sh verify UPLOAD SIGNED_PARENT NEW_RESTORE' \
        '       archive-wick.sh publish UPLOAD SIGNED_PARENT PRIVATE_DATASET NEW_RECEIPTS' \
        '       archive-wick.sh replay ARCHIVE RESTORED_MODELS NEW_REPLAY ORDINARY_CAPTURE' >&2
    exit 2
    ;;
esac
