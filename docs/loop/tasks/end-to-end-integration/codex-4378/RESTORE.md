# Restore the two-time scope experiment

The private packet preserves the split and source-authority data, both physical CUDA carry captures for each split, all four signed integer head artifacts and fit tapes, the ordinary client and its build overlay, the full client token traces, independent grades, and physical CUDA tail replay. It includes finite control outputs, rejected-input receipts and the exact tools and sidecars used on Wick. The original QuAC passages and histories stay under private custody.

## Verify the packet

Use GNU tar, GNU coreutils, Zstandard, jq and an authenticated Hugging Face CLI. From a fresh private directory, set `receipt` to the absolute path of the [restore receipt](evidence/restore.json).

```bash
set -euo pipefail
umask 077
mkdir download restored

fetch() {
    local selector=$1 repo path revision sha
    repo=$(jq -er "$selector.repository" "$receipt")
    path=$(jq -er "$selector.path" "$receipt")
    revision=$(jq -er "$selector.revision" "$receipt")
    sha=$(jq -er "$selector.sha256" "$receipt")
    hf download --repo-type dataset --force-download --revision "$revision" \
        "$repo" "$path" --local-dir download >&2
    printf '%s  %s\n' "$sha" "download/$path" | sha256sum --strict -c - >&2
    printf 'download/%s\n' "$path"
}

packet=$(fetch .)
zstd -dc "$packet" | tar -C restored -xf -
manifest=$(jq -er .packet_manifest_sha256 "$receipt")
printf '%s  %s\n' "$manifest" restored/PACKET.sha256 | sha256sum --strict -c -
(cd restored && sha256sum --strict -c PACKET.sha256)
while IFS=$'\t' read -r stage sha; do
    (
        cd "restored/$stage"
        printf '%s  members.sha256\n' "$sha" | sha256sum --strict -c -
        sha256sum --strict -c members.sha256
    )
done < <(jq -r '.stage_manifests_sha256 | to_entries[] | [.key,.value] | @tsv' "$receipt")
(cd restored/fit && sha256sum --strict -c frozen-heads.sha256)
(cd restored/runtime/client && sha256sum --strict -c source-overlay.sha256 client.sha256)
(cd restored/runtime/assets && sha256sum --strict -c identity.sha256)
```

`restored/PACKET.md` describes the archive layout. Recorded absolute paths identify the original Wick paths.

## Recover the pinned upstream checkpoints

The [#4376 evidence](../codex-4376/RESTORE.md) contains the original release-action cases and the archive chain. The current receipt pins that chain to exact immutable HF revisions. The ordinary tokenizer and cold model manifest are already in `restored/runtime/assets/`.

```bash
mkdir checkpoint historical prior
model_packet=$(fetch .upstream.checkpoint)
model=./result/matched-human-weights/train/steps/0089/model.uorbfy03
zstd -dc "$model_packet" | tar -C checkpoint -xf - "$model"
printf '%s  %s\n' "$(jq -er .frozen_model_sha256 "$receipt")" "checkpoint/$model" \
    | sha256sum --strict -c -

historical_packet=$(fetch .upstream.capture)
zstd -dc "$historical_packet" | tar -C historical -xf -
(cd historical && sha256sum --strict -c PACKET.sha256)
printf '%s  historical/assets/model.uorbfy03\n' "$(jq -er .historical_probe_model_sha256 "$receipt")" \
    | sha256sum --strict -c -

prior_packet=$(fetch .upstream.release_action)
zstd -dc "$prior_packet" | tar -C prior -xf -
(cd prior && sha256sum --strict -c PACKET.sha256)
```
