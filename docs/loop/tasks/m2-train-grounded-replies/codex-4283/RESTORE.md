# Verified restoration

Wick's study root is `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-governing-source-pairs`. The compact private package holds the nine new D11 prefixes, measured evidence, and the supplemental source fit words. It contains three download objects totaling **62,356 bytes**. The signed 120 MB parent already exists in the predecessor archive. Wick downloaded the package at its pinned revision, reconstructed all nine envelopes exactly and reproduced 17 complete ordinary-client records byte for byte. Those records include all 16 unassisted historical conversations and one held scope case. [Private pinned package](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/9ff3f1f4424c7d84ddfbd4950b8ee3db9648a82c/results/codex/governing-source-pairs-20261125-fdce4ca914a9) · [Download receipt](evidence/private-restore.json) · [Ordinary record hashes](evidence/restored-ordinary.tsv)

The signed parent is `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. The pooled fitted D11 is `5c843187d34c3a6ca94560a161c8d82c3655d16dd65e283c36753d1e9f55e7b8`. The config that binds its build, teacher, packet, review, fit, codec and split is `c85d0f6d9c128f858313602be44e603b7388edce5de4c6200101dff47b735397`. The original device fit ledger is `87654793b8d48104cbfcaed792b3167d7ccb33ba7e74b3d77e0bd95a4170b8fd`. The final research branch contains the source for the test and its scoring tools. The primary runtime remains the pinned ordinary D11 client on the integration stack. [Registration ledger](evidence/config-v1.sha256) · [Model identities](evidence/models.jsonl) · [Source and replay contracts](artifact/README.md)

The sibling `-archive/payload` holds 37,011 measured input, output and source files totaling 3,879,938,774 logical bytes. Both the original and the archive verified against the same file manifest. The archive uses the same Wick ZFS pool. The first copy attempt encountered read-only destination directories and remains in `-archive-partial-v1`. The completed copy populated its own destination directories and preserved the sealed sources. A fresh restore from the completed archive reproduced the same seventeen record hashes, digest `440cfea9a31e8a937189ba34b12ccf7cb5cf03f475c4bf01c6e4936cdee73cc5`. [ZFS receipt](evidence/zfs.json)

For an independent recheck on Wick, use a new scratch destination on ZFS. The two verified prefix restores can use the same immutable signed parent.

```bash
set -euo pipefail
base=/mnt/plexpool/uor-r4-corpus/runs
study="$base/20261125-codex-governing-source-pairs"
prior="$base/20261125-codex-bound-instruction-state-archive/payload"
methods="$base/20261125-codex-within-prompt-scope-margin/repo-methods-v1/docs/loop/tasks/m2-train-grounded-replies/codex-4281"
data="$study-archive/payload"
work=$(mktemp -d "$study-replay.XXXXXXXX")
(cd "$data" && sha256sum --strict --quiet -c "$study-archive/files.sha256")
bash "$methods/preserve-wick.sh" restore "$data/portable-packet-v1/upload" \
    "$prior/custody-v1/signed/parent.d11" "$work/restored"
bash "$methods/preserve-wick.sh" replay "$work/restored/models" "$data/held/primary/capture-candidate-v1" \
    "$data/held/primary/panel-v1" "$prior/clients/v4/uor-chat" \
    "$prior/custody-v1/signed/tokenizer.json" "$work/ordinary"
cmp "$work/ordinary/identical.tsv" "$data/portable-replay-v1/identical.tsv"
```
