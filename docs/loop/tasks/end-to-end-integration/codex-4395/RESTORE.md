# [codex] Restore the full-reply experiment

[codex] The full ZFS archive contains the three checkpoints, optimizer states, released inputs, the trainer, cold capture driver and teacher diagnostic executables, source-only message projection, fit and finite releases, ordinary and physical captures, teacher outputs, blind sample and its key. The private Hub file contains aggregate measurements and the hash and location of the full archive. Both were read back. [Restore receipt](evidence/restore.json)

[codex] Re-executing the ordinary arm also requires the separately retained shipping client, `uor-chat`, in the 4388 Wick build. The evaluation release binds that executable. The command below checks its identity separately from archive integrity. Regrading saved outputs uses the scorer from this Git revision.

On Wick, read the archive name and both expected hashes from the receipt in the checkout. Use an empty private directory.

```bash
set -euo pipefail
umask 077
receipt=$(realpath docs/loop/tasks/end-to-end-integration/codex-4395/evidence/restore.json)
scratch=$(mktemp -d /mnt/plexpool/uor-r4-corpus/runs/4395-restore.XXXXXXXX)
cd "$scratch"
repo=$(jq -r .hub_aggregate.repository "$receipt")
rev=$(jq -r .hub_aggregate.revision "$receipt")
key=$(jq -r .hub_aggregate.path "$receipt")
hf download --repo-type dataset --revision "$rev" --force-download --local-dir hub "$repo" "$key"
printf '%s  %s\n' "$(jq -r .hub_aggregate.sha256 "$receipt")" "hub/$key" | sha256sum --strict --check -
archive=$(jq -r .wick_zfs.path "$receipt")
printf '%s  %s\n' "$(jq -r .wick_zfs.sha256 "$receipt")" "$archive" | sha256sum --strict --check -
chat=/mnt/plexpool/uor-r4-corpus/runs/codex-4388-v4-fast-compat.OE9cmVBv/target/release/uor-chat
printf '%s  %s\n' 67b0d5b04f3e789f30eb9fb6313a23f0631733d7f0c5d3c170d569d66f418005 "$chat" | sha256sum --strict --check -
tar --zstd --no-same-owner --no-same-permissions -xf "$archive"
(cd dispatch && sha256sum --strict --check inventory.sha256)
for dir in finite fit fit/frozen fit/true fit/exchanged completion.*; do
  (cd "$dir" && printf '%s  members.sha256\n' "$(cat SEALED)" | sha256sum --strict --check - && sha256sum --strict --check members.sha256)
done
```
