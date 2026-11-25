# Restore the admission quartet study

Wick’s sibling ZFS archive holds **48,236 files and 8,836,053,295 logical bytes**. Its manifest was checked independently against both the archive and the original run. It includes the closed raw captures for all four treatments, their signed, stock and preceding joint controls, native fit and CUDA replay evidence, original signed parent and tokenizer, exact executables and source used on Wick, test results, and failed attempts. The archive uses ZFS hardlinks where possible. Its logical size counts every enrolled artifact and file. [ZFS receipt](evidence/zfs.json) · [Preservation recipe](preserve-wick.sh)

The private Hugging Face packet has **three files totaling 215,975 bytes**. It carries 36 D11 prefixes and compact measured receipts. The archived signed parent supplies the common tail. Wick downloaded each file at revision `3e2f25a989dcebba9ae648521f4640bafa8c3668`, verified the 67 members and reconstructed every D11 against the original SHA-256. [Pinned private packet](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/3e2f25a989dcebba9ae648521f4640bafa8c3668/results/codex/admission-quartets-20261125-5f315ee7c367) · [Private restore receipt](evidence/private-restore.json)

To verify the Wick archive and reconstruct the models from the pinned download, run the following on Wick. `packet` is the directory containing the three downloaded files and `restored` and `replay` are new directories on Wick ZFS.

```bash
run=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-admission-quartets
archive=${run}-archive
(cd "$archive/payload" && sha256sum --strict --quiet -c ../files.sha256)
bash "$archive/payload/stage/store-wick.sh" verify "$packet" \
  "$archive/payload/bound-inputs-v1/signed/parent.d11" "$restored"
bash "$archive/payload/stage/restore-wick.sh" replay "$archive" "$restored" "$replay"
```

The four restored full models produced **64 of 64 byte-identical conversation records** using the two exact ordinary clients archived with the measurement. This covers the traced aggregate and per-conversation plain, traced and repeated traced JSON, stderr and exit status. The new execution timings and restored model paths have separate receipts under `$run/private-restore-replay-v1`. The experiment authority, closed raw outputs and product source that generated them are under `payload/authority`, `payload/ordinary-serving-v1`, `payload/relation-ordinary-v1` and `payload/relation-build-v1/source`. The archive path list and all 36 original model digests are in `payload/custody-v1`.

The sibling `${run}-verification-archive` preserves the subsequent six-reader joined token ledger, post-admission first-error analysis, final public tokenizer binding, executable, unit-test logs and 1,090 ordinary comparison records. Its verified manifest covers 2,237 files and 17,522,920 logical bytes. The measured D11 files are identical before and after adding the public binding check. [Supplementary archive receipt](evidence/verification-zfs.json) · [Final source and replay seals](relation/RESULT.md)
