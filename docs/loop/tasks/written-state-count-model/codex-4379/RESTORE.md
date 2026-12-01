# Restore the finite count comparator

[codex] Both independent Wick ZFS readback and a forced download from the pinned private dataset verified all 128 files in the initial packet and all 132 in the confirmation packet. The packet contains the synthetic original IDs and both device executables. Historical input custody stays in the [original exposure record](../../end-to-end-integration/codex-4371/evidence/count-exposure.json). The packet retains only derived extent metadata for the real TRAIN size calculation.

[codex] The [confirmation receipt](evidence/confirmation.json) identifies the repeat after naming the integer support field for the static gate. Its source tree and 88 compared outputs reproduce the same experiment. Use either receipt in the commands below.

From a new private directory, set `receipt` to the absolute filename of the [restore receipt](evidence/restore.json). Requires jq, GNU coreutils and tar, zstd and the authenticated Hugging Face CLI.

```bash
set -euo pipefail
umask 077
mkdir download restored
repo=$(jq -er .repository "$receipt")
path=$(jq -er .path "$receipt")
rev=$(jq -er .revision "$receipt")
hf download --repo-type dataset --revision "$rev" --force-download \
    --local-dir download "$repo" "$path"
printf '%s  %s\n' "$(jq -er .sha256 "$receipt")" "download/$path" | sha256sum --strict -c -
zstd -dc "download/$path" | tar -C restored -xf -
cd restored
printf '%s  PACKET.sha256\n' "$(jq -er .manifest_sha256 "$receipt")" | sha256sum --strict -c -
sha256sum --strict -c PACKET.sha256
(cd final && sha256sum --strict -c artifacts.sha256)
```

[codex] `final/fixture/traces.tsv` names the artifact, cap, EOS ID, initial prompt and expected trace for each of the eleven replay cases. `final/pair/` contains the two same-bag prompt encodings, the two budgeted tables and each arm's output. To rebuild on Wick, run the unit's `qualify-wick.sh` from the restored source tree with a new output directory. Both GPU entry points acquire the shared lease and record the physical preflight.
