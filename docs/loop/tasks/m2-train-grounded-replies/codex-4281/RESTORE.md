# Restore the scope-margin comparison

Wick ZFS holds the closed run at `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin`. The sibling `-archive/payload` was checked against the original for all 22,902 archived files, representing 4,251,896,735 logical bytes. Its file manifest is `476874c02df5c10842f8db619de8ab36fa1825e5ec0cef6c2cfa18f06322073d`. The archive uses hard links on the same ZFS pool. [ZFS verification](evidence/zfs.json)

The original matched models, client, BPE codec, teacher and signed parent were preserved in the earlier `20261125-codex-bound-instruction-state-archive/payload`. Its file-manifest hash is `e63806322cbe04788280516bb82596c1c3d56068a2f7e4df9ae32d22637c6f3d`. New folded D11 envelopes each have a different provenance hash. The nine fitted readers themselves reproduce the corresponding original reader bytes. [Per-fold measured identities](evidence/models.jsonl) · [Predecessor restoration](../codex-4278/RESTORE.md)

The private packet has three files totaling **29,153 bytes**, including a 26,257-byte compressed prefix-and-evidence archive. Its pinned download restored all nine D11s and reproduced 26 complete ordinary records, covering every excluded-family fold, both colon-free panels and all 16 bare historical cases. The full nine D11s are 1,087,281,213 bytes in aggregate. [Pinned private packet](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/39239e42b3a9bd6deaba856a02705d03c102cadd/results/codex/within-prompt-scope-20261125-828b64725721) · [Private restore receipt](evidence/private-restore.json) · [Reply hashes](evidence/restored-replies.tsv)

For an independent offline replay, use two new sibling directories on the same ZFS dataset. The archived panel, candidate captures and restored models suffice to reproduce the 26 selected outputs. The original absolute paths in the dispatch ledgers identify their measured inputs. The archived methods and inputs reconstruct the replies using the paths supplied below.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
a="$r-archive/payload"
p=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state-archive/payload
m="$a/repo-methods-v1/docs/loop/tasks/m2-train-grounded-replies/codex-4281"
(cd "$a" && sha256sum --quiet --strict -c "$r-archive/files.sha256")
bash "$m/preserve-wick.sh" restore "$a/portable-packet-v1/upload" \
    "$p/custody-v1/signed/parent.d11" "$r-offline-models"
bash "$m/preserve-wick.sh" replay "$r-offline-models/models" "$a/capture-candidate-v1" \
    "$a/panel-v2" "$p/clients/v4/uor-chat" "$p/custody-v1/signed/tokenizer.json" "$r-offline-replies"
cmp "$a/portable-ordinary-v1/identical.tsv" "$r-offline-replies/identical.tsv"
```

Wick ran that offline command sequence from the two archived payloads. Its 26-row digest list matched the pinned-download run byte for byte, with SHA-256 `992badbf544b0dbe2fa2ebdcc79382d90ca821985d793df27d69a27769261ec3`. A separate measured repack regenerated the training packet from the signed teacher, read the sealed 18-file dispatch configuration, and reproduced every D11 and binding byte. Its full ledger digest was `c72be3b521290d37fb7ace121644f55670bd7b4dfebe757e45c301b2563cf466`. [Checked nine-model repack](fit/verify-repack-wick.sh)

For device refitting, the measured configuration, TRAIN packet, exact compiler build, pinned fit binary and matched baseline model hashes are preserved under the study. The registered hash of the dispatch configuration is `00ac7dbe16722b10dbedf029e6c0aee7ae708172f9dcccb6f60273ebe86c99e5`. An exact second fit and a fresh emitter round-trip must pass before using a rebuilt artifact. [Fit and pack commands](fit/README.md) · [Registration components](evidence/fit-config.sha256) · [Physical qualification](evidence/physical/README.md)
