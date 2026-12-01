# Restore the native release comparison

The private custody packet preserves the original QuAC messages, source pins and expected IDs, the frozen and fitted endpoint captures, native routes and grader output, the fit diagnostics and the actual cold endpoint receipts. The frozen runtime, original checkpoint and moments, and constructed regression inputs are referenced by earlier immutable custody receipts. The two new checkpoints and both Adam moment arrays are lossless Zstandard deltas against the exact starting state. Each reconstructed endpoint is checked against the original fit manifest and the model and moment SHA-256 values on its cold receipt.

## Restore from private custody

Use GNU tar, jq, Zstandard 1.5.7 or a compatible version with `--patch-from`, and the authenticated Hugging Face CLI. Run in a fresh private directory with `receipt` pointing to [the immutable restore receipt](evidence/restore.json).

```bash
set -euo pipefail
umask 077
mkdir download restored parent runtime regression

fetch() {
    local selector=$1 repo path revision sha
    selector=${selector%.}
    repo=$(jq -er "$selector.repository" "$receipt")
    path=$(jq -er "$selector.path" "$receipt")
    revision=$(jq -er "$selector.revision" "$receipt")
    sha=$(jq -er "$selector.sha256" "$receipt")
    hf download --repo-type dataset --revision "$revision" --force-download \
        "$repo" "$path" --local-dir download >&2
    printf '%s  %s\n' "$sha" "download/$path" | sha256sum --strict -c - >&2
    printf 'download/%s\n' "$path"
}

packet_archive=$(fetch .)
zstd -dc "$packet_archive" | tar -C restored -xf -
manifest=$(jq -er .packet_manifest_sha256 "$receipt")
printf '%s  %s\n' "$manifest" restored/PACKET.sha256 | sha256sum --strict -c -
(cd restored && sha256sum --strict -c PACKET.sha256)

parent_archive=$(fetch .upstream.parent)
upstream_step=./result/matched-human-weights/train/steps/0089
zstd -dc "$parent_archive" | tar -C parent -xf - \
    "$upstream_step/model.uorbfy03" "$upstream_step/adam-m.i32le" \
    "$upstream_step/adam-v.u64le" "$upstream_step/receipt.json"
step=$(realpath "parent/$upstream_step")
parent_manifest=$(realpath restored/upstream/step3422.sha256)
(cd "$step" && sha256sum --strict -c "$parent_manifest")

for arm in aligned exchanged; do
    endpoint="restored/evidence/fit/$arm/endpoint"
    for file in model.uorbfy03 adam-m.i32le adam-v.u64le; do
        zstd -d --patch-from="$step/$file" \
            "restored/deltas/$arm/$file.zst" -o "$endpoint/$file"
    done
    jq -er '"\(.model_sha256)  model.uorbfy03\n\(.adam_m_sha256)  adam-m.i32le\n\(.adam_v_sha256)  adam-v.u64le"' \
        "$endpoint/receipt.json" | (cd "$endpoint" && sha256sum --strict -c -)
done
for capture in frozen aligned exchanged fit; do
    (cd "restored/evidence/$capture" && sha256sum --strict -c members.sha256 && test -s COMPLETE)
done
(cd restored/inputs/natural/cases && sha256sum --strict -c members.sha256)

runtime_archive=$(fetch .upstream.runtime)
zstd -dc "$runtime_archive" | tar -C runtime -xf -
(cd runtime && sha256sum --strict -c PACKET.sha256)
regression_archive=$(fetch .upstream.constructed_cases)
zstd -dc "$regression_archive" | tar -C regression -xf -
(cd regression && sha256sum --strict -c PACKET.sha256)
```

The restored runtime includes the original ordinary client, tokenizer, historical replay fixture and device runner. Regression cases are under `regression/cases/`, and the natural cases are under `restored/inputs/natural/cases/`. The raw endpoint captures, original dispatch arguments, and independent parity tooling are under `restored/evidence/`. Paths in the recorded arguments refer to the original Wick workspaces. For replay, map them to these verified restored files and preserve the same case, model and executable identities.

The two raw final model-and-optimizer states are also retained directly on Wick. The receipt gives the ZFS packet path and native artifact identities.
