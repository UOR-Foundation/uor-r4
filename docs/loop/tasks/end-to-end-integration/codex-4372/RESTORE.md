# Restore the Wick V3 release evidence

The private custody archive preserves the original byte streams from both physical RTX 4090 endpoints and all 1,788 ordinary client invocations. It also contains the frozen source cases, argv, traces and exit status, independent input reader, finite and historical device witnesses, graders, build and launch receipts, and tested Wick Linux binaries. The checkpoint files and the older stock runs are referenced by their original immutable archive revisions and hashes. [Verified restore receipt](evidence/restore.json)

In a fresh private directory, with an authenticated Hugging Face CLI, `jq`, `sha256sum`, `zstd` and `tar` available, use the immutable revision in the receipt. Paths under `restored/` contain private TRAIN material.

```sh
receipt=/absolute/path/to/restore.json
repo=$(jq -er .repository "$receipt")
path=$(jq -er .path "$receipt")
revision=$(jq -er .revision "$receipt")
sha=$(jq -er .sha256 "$receipt")
manifest=$(jq -er .packet_manifest_sha256 "$receipt")
umask 077
mkdir download restored
hf download --repo-type dataset --revision "$revision" --force-download \
    "$repo" "$path" --local-dir download
printf '%s  %s\n' "$sha" "download/$path" | sha256sum --strict -c -
zstd -dc "download/$path" | tar -C restored -xf -
printf '%s  %s\n' "$manifest" restored/PACKET.sha256 | sha256sum --strict -c -
(cd restored && sha256sum --strict -c PACKET.sha256)
```

The packet's `PACKET.md` identifies the raw captures and commands. Restore the #4360, #4371 fit and #4371 independent TRAIN archives only for replay steps that use them. The exact archive references and original checkpoint, cubin, runner and tokenizer digests are in `prior-pins/bindings.json`. The ZFS capture and checksum-verified compressed copy remain on Wick.
