# Restore the native release-action evidence

The private packet preserves the frozen cases and split, raw CUDA capture, feature and score rows, both learned head files, cold ordinary-client responses and traces, and independent grades. It includes the exact ordinary client, head fitter and scorer, CUDA capture runner and SM89 cubin, grader and data materializer. The underlying step-3422 checkpoint remains in its earlier immutable training archive.

## Verify the packet

Run from a fresh private directory with GNU tar, GNU coreutils, Zstandard, jq and an authenticated Hugging Face CLI. Set `receipt` to the absolute path of [the immutable receipt](evidence/restore.json).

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
(cd restored/frozen && sha256sum --strict -c members.sha256)
(cd restored/frozen/cases && sha256sum --strict -c members.sha256)
for stage in device fit served grades tail; do
    (cd "restored/$stage" && sha256sum --strict -c members.sha256 && test -s COMPLETE)
done
(cd restored/runtime/client && sha256sum --strict -c client.sha256 source-overlay.sha256)
(cd restored/fit && sha256sum --strict -c frozen-heads.sha256)
```

Use `restored/PACKET.md` to locate the runtime binaries, captures, original invocation arguments, artifacts and grade files. Ordinary-client `argv.nul` files preserve the exact original invocations. Their paths refer to the original Wick layout.

## Restore the frozen prior dependencies

The earlier archives remain independently checksum-pinned in the receipt. Verify the checkpoint file itself after unpacking its exact archive member.

```bash
mkdir parent capture-upstream explicit previous
parent_archive=$(fetch .upstream.parent)
checkpoint=./result/matched-human-weights/train/steps/0089/model.uorbfy03
zstd -dc "$parent_archive" | tar -C parent -xf - "$checkpoint"
base_sha=$(jq -er .frozen_model_sha256 "$receipt")
printf '%s  %s\n' "$base_sha" "parent/$checkpoint" | sha256sum --strict -c -

capture_archive=$(fetch .upstream.capture)
zstd -dc "$capture_archive" | tar -C capture-upstream -xf -
(cd capture-upstream && sha256sum --strict -c PACKET.sha256)

explicit_archive=$(fetch .upstream.explicit)
zstd -dc "$explicit_archive" | tar -C explicit -xf -
(cd explicit && sha256sum --strict -c PACKET.sha256)
(cd explicit/cases && sha256sum --strict -c members.sha256)

previous_archive=$(fetch .upstream.previous)
zstd -dc "$previous_archive" | tar -C previous -xf -
(cd previous && sha256sum --strict -c PACKET.sha256)
(cd previous/inputs/natural/cases && sha256sum --strict -c members.sha256)
```

The capture archive contains the historical probe's checkpoint at `capture-upstream/assets/model.uorbfy03`. The current cold model sidecars are under `restored/runtime/assets/`. Open the current and prior human cases within the same private custody boundary.
