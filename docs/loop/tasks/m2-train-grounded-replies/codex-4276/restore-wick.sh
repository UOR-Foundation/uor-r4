#!/usr/bin/env bash
set -euo pipefail
test "$(hostname -s)" = wick
mode=${1:?publish or replay}
shift
sha() { sha256sum "$1" | cut -d' ' -f1; }
case "$mode" in
publish)
    upload=$(realpath "${1:?packet upload directory}")
    archive=$(realpath "${2:?sealed ZFS archive}")
    out=$(realpath -m "${3:?new download and restore directory}")
    store="$archive/payload/stage/store-wick.sh"
    parent="$archive/payload/bound-inputs-v1/signed/parent.d11"
    hf=${UOR_HF_CLI:-$HOME/.local/bin/hf}
    repo=caseyallard/uor-r4-store
    mkdir "$out"
    date -u +%FT%T.%NZ > "$out/start.utc"
    (cd "$upload" && sha256sum --strict --quiet -c SHA256SUMS)
    sum=$(sha "$upload/measurement.tar.zst")
    path="results/codex/admission-quartets-20261125-${sum:0:12}"
    export HF_HUB_DISABLE_PROGRESS_BARS=1 HF_HUB_DISABLE_TELEMETRY=1
    "$hf" datasets info "$repo" --expand private,siblings,sha --json | jq -ec --arg prefix "$path/" '
      select(.private==true and (.siblings|type=="array")) |
      {private,revision:.sha,exists:any(.siblings[];.rfilename|startswith($prefix))}' > "$out/private-check.json"
    if [[ $(jq -r .exists "$out/private-check.json") == true ]]; then
        revision=$(jq -er .revision "$out/private-check.json")
    else
        "$hf" upload "$repo" "$upload" "$path" --repo-type dataset --private \
            --commit-message 'Codex: admission quartet and relation restore evidence' > "$out/upload.log"
        revision=$(rg -o "https://huggingface\\.co/datasets/$repo/commit/[0-9a-f]{40}" "$out/upload.log" | sort -u | sed 's|.*/||')
    fi
    [[ $revision =~ ^[0-9a-f]{40}$ ]]
    printf '%s\n' "$revision" > "$out/revision.txt"
    printf '%s\n' "$path" > "$out/path.txt"
    for name in measurement.tar.zst MEMBERS.sha256 SHA256SUMS; do
        "$hf" download "$repo" "$path/$name" --repo-type dataset --revision "$revision" --local-dir "$out/download" >/dev/null
        cmp "$upload/$name" "$out/download/$path/$name"
    done
    bash "$store" verify "$out/download/$path" "$parent" "$out/restored"
    cmp <(cut -f1,2,4 "$out/restored/members/models.tsv") "$out/restored/reconstructed.tsv"
    members=$(wc -l < "$out/download/$path/MEMBERS.sha256")
    length=$(stat -c %s "$upload/measurement.tar.zst")
    bytes=$(stat -c %s "$upload"/{measurement.tar.zst,MEMBERS.sha256,SHA256SUMS} | awk '{n+=$1} END{print n}')
    jq -n --arg repo "$repo" --arg revision "$revision" --arg path "$path" --arg digest "$sum" \
        --arg parent "$(sha "$parent")" --arg models "$(sha "$out/restored/reconstructed.tsv")" \
        --argjson bytes "$bytes" --argjson archive "$length" --argjson members "$members" \
        '{repo:$repo,private:true,revision:$revision,path:$path,bundle_sha256:$digest,bytes:$bytes,compressed_archive_bytes:$archive,
          members:$members,parent_sha256:$parent,reconstructed_d11:36,reconstruction_sha256:$models,pinned_download_verified:true}' > "$out/download-receipt.json"
    ;;
replay)
    archive=$(realpath "${1:?sealed ZFS archive}")
    reconstructed=$(realpath "${2:?verified download and reconstruction directory}")
    out=$(realpath -m "${3:?new replay directory}")
    payload="$archive/payload"
    bound="$payload/bound-inputs-v1"
    frozen="$bound/frozen-v2"
    codec="$bound/signed/tokenizer.json"
    mkdir "$out"
    date -u +%FT%T.%NZ > "$out/start.utc"
    pids=()
    export UOR_ROLE_ACTION_WORKERS=1
    for arm in capped uncapped matched displaced; do
        (
            case "$arm" in
                capped|uncapped)
                    original="$payload/ordinary-serving-v1/$arm-regress/fold-8/raw"
                    client="$bound/bin/uor-chat-fixed"
                    ;;
                matched|displaced)
                    original="$payload/relation-ordinary-v1/$arm/regress/fold-8/raw"
                    client="$payload/relation-build-v1/target/release/uor-chat"
                    ;;
            esac
            model="$reconstructed/models/$arm-8.d11"
            expected=$(awk -F '\t' -v arm="$arm" '$1==arm&&$2==8{print $3}' "$reconstructed/reconstructed.tsv")
            (cd "$original" && sha256sum --strict --quiet -c raw.sha256)
            test "$(sha "$model")" = "$expected"
            grep -q "^$(sha "$client")  " "$original/dispatch.sha256"
            grep -q "^$expected  " "$original/dispatch.sha256"
            grep -q "^$(sha "$codec")  " "$original/dispatch.sha256"
            bash "$frozen/recipe/capture-wick.sh" "$frozen" regress "$client" "$model" "$codec" "$out/$arm"
            cmp "$original/rows.jsonl" "$out/$arm/rows.jsonl"
            for mode in plain trace replay; do
                diff -qr --exclude='*.resources' "$original/$mode" "$out/$arm/$mode"
            done
            test "$(wc -l < "$out/$arm/rows.jsonl")" -eq 16
            printf '%s\t%s\t%s\t16\n' "$arm" "$expected" "$(sha "$out/$arm/rows.jsonl")" > "$out/$arm.tsv"
        ) > "$out/$arm.log" 2>&1 &
        pids+=("$!")
    done
    code=0
    for pid in "${pids[@]}"; do wait "$pid" || code=1; done
    test "$code" = 0
    cat "$out"/{capped,uncapped,matched,displaced}.tsv > "$out/identical.tsv"
    jq -R -se 'split("\n")|map(select(length>0)|split("\t")|
        {arm:.[0],artifact_sha256:.[1],raw_rows_sha256:.[2],conversations:(.[3]|tonumber),plain_trace_and_repeats_byte_identical:true}) |
        select(length==4 and (map(.conversations)|add)==64)' "$out/identical.tsv" > "$out/arms.json"
    date -u +%FT%T.%NZ > "$out/complete.utc"
    (cd "$out" && sha256sum start.utc complete.utc arms.json identical.tsv ./*/raw.sha256 > replay.sha256)
    ;;
*) exit 2 ;;
esac
