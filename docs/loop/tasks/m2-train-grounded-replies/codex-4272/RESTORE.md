# Restore the joint-fit experiment

Wick ZFS holds the whole-family study, both supplemental GPU executions of the fit, both ordinary fit arms, the signed and stock baselines, and the full writer replay. Its verified snapshot contains 23,662 files and 3,847,812,729 logical bytes. The primary physical Wick queue records subsequent evidence separately. [Archive receipt](evidence/zfs.json) · [Fresh exposure decision](evidence/exposure-decision.json)

The private restore packet has three files totaling 67,361 bytes. It contains the 18 D11 prefixes, study results, evidence and replay instructions. The previously stored signed parent supplies the common tail. Wick downloaded the three files at the pinned revision, verified every member, reconstructed all 18 artifacts, and served all 16 retained conversations again with each full artifact. The restored raw rows match the original comparisons byte for byte. [Pinned packet](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/bb939fafb940caf19a28b297d0319f575c926e14/results/codex/joint-paired-margins-20261125-e36dbd15fadc) · [Download verification](evidence/private-restore.json)

```bash
run=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-joint-paired-margins
archive=${run}-archive
(cd "$archive/payload" && sha256sum --strict --quiet -c ../files.sha256)
# The downloaded folder contains measured.tar.zst, MEMBERS.sha256 and SHA256SUMS.
bash "$archive/payload/delivery/archive-wick.sh" verify downloaded "$archive/payload/input/parent.d11" reconstructed
```

The source revision that produced the compact report is `33cb8c43d5b97bf9517aa82f04146771c36d21cf`. The archive pins every executed binary, raw conversation, model, selected prototype, distance, slot and source witness. The directory `$run/primary-readback-v1` holds the independent physical Wick receipt when the primary queue runs. Its `physical-fit.json` verifies a byte-identical numerical fit. Its `writer-summary.json` records all 18 ordinary replay cohorts.
