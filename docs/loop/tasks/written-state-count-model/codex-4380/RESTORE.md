# Restore the suffix-count pilot

[codex] The private Hugging Face revision and the held Wick ZFS snapshot contain the same 26,872,166-byte archive. Independent extraction from each copy verified all 615 manifest-listed file paths. The forced revision download also verified the 83 original measured-output hashes and the release source, binary and selected-intake manifests. The packet uses tar hardlinks for byte-identical staging files. Extraction yields regular files at each original path. [Receipt](evidence/restore.json)

[codex] The packet includes the measured pilot and small outputs, the checked source and both binary builds, finite and multilevel fixtures and results, the original SASS rejection, the selected input shards and intake provenance, and the FIT, GO and measured summary. The upstream 100M source corpus and its supporting ledgers remain in their original custody. The intake source receipt supplies their original paths and hashes. The archive uses the pilot release source cut, with the later receipt and report kept in Git.

## Verify the private revision

Set `receipt` to the absolute path of `evidence/restore.json`. In a fresh work directory with jq, GNU coreutils, GNU tar, zstd and an authenticated Hugging Face CLI, run the following.

```bash
set -euo pipefail
umask 077
mkdir download restored
repo=$(jq -er .repository "$receipt")
path=$(jq -er .path "$receipt")
rev=$(jq -er .revision "$receipt")
hf download --repo-type dataset --revision "$rev" --force-download \
    --local-dir download "$repo" "$path"
packet="download/$path"
```

For the Wick copy, create a fresh work directory, run `mkdir restored`, and set `packet=$(jq -er .wick.path "$receipt")` instead of downloading. Then verify and extract either copy.

```bash
set -euo pipefail
umask 077
test "$(stat -c %s "$packet")" -eq "$(jq -er .bytes "$receipt")"
printf '%s  %s\n' "$(jq -er .sha256 "$receipt")" "$packet" | sha256sum --strict -c -
zstd -dc "$packet" | tar --no-same-owner -C restored -xf -
manifest_sha256=$(jq -er .manifest_sha256 "$receipt")
members=$(jq -er .members "$receipt")
measured_members=$(jq -er .measured_members "$receipt")
cd restored
printf '%s  PACKET.sha256\n' "$manifest_sha256" | sha256sum --strict -c -
sha256sum --strict -c PACKET.sha256
test "$(find intake release run -type f | wc -l)" -eq "$members"
test -z "$(find intake release run ! -type d ! -type f -print -quit)"
test -f run/measured/COMPLETE
test "$(wc -l < run/measured/members.sha256)" -eq "$measured_members"
(cd run/measured && sha256sum --strict -c members.sha256)
(cd run/integer-src && sha256sum --strict -c ../integer-source.sha256)
(cd run/build && sha256sum --strict -c binaries.sha256)
(cd run/integer-build && sha256sum --strict -c binaries.sha256)
(cd intake/confirmed && sha256sum --strict -c inventory.sha256)
(cd intake/confirmed/small && sha256sum --strict -c SHA256SUMS)
(cd intake/confirmed/pilot && sha256sum --strict -c SHA256SUMS)
```

The measured launch logs and source-provenance receipts retain their original absolute paths. Use the relative packet manifests above to verify after relocation. This readback verified custody of the existing evidence.
