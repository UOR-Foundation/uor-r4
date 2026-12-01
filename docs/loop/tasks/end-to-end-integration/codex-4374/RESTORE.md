# Restore the complete-span release evidence

[codex] The private custody packet contains the frozen cases and authored references, both raw CUDA captures, the ordinary client commands and traces, the independent grades, and the sources used to build and run the unit. The packet points to the upstream binary and model archives by immutable revision and SHA-256.

Run from a fresh private directory using an authenticated Hugging Face CLI. Pass the path to [the restore receipt](evidence/restore.json) as `receipt`.

```sh
umask 077
repo=$(jq -er .repository "$receipt")
path=$(jq -er .path "$receipt")
revision=$(jq -er .revision "$receipt")
sha=$(jq -er .sha256 "$receipt")
manifest=$(jq -er .packet_manifest_sha256 "$receipt")
mkdir download restored
hf download --repo-type dataset --revision "$revision" --force-download \
  "$repo" "$path" --local-dir download
printf '%s  %s\n' "$sha" "download/$path" | sha256sum --strict -c -
zstd -dc "download/$path" | tar -C restored -xf -
printf '%s  %s\n' "$manifest" restored/PACKET.sha256 | sha256sum --strict -c -
(cd restored && sha256sum --strict -c PACKET.sha256)
(cd restored/cases && sha256sum --strict -c members.sha256)
(cd restored/capture && sha256sum --strict -c members.sha256)
test -s restored/capture/COMPLETE
```

`restored/PACKET.md` maps the inputs, captures, locked tools, and prior artifact paths. The Wick ZFS copy is recorded in the restore receipt.
