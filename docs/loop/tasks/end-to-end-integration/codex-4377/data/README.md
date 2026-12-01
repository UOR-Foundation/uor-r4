# Fixed-source instruction contrast

The 16 pairs cross four original QuAC public TRAIN source passages with two command families and both clause orders. The source passages and genuine dialogue histories come from four continuation rows already measured in #4376's reserved partition. The 32 current instructions are newly constructed. These observations do not add four previously unseen source components.

| Prior #4376 case | Article | Completed QuAC user–assistant turns | Expected reply IDs including EOS, stop / continue | Source successor ID |
|---:|---|---:|---:|---:|
| 50 | Herbert Sutcliffe | 4 | 40 / 58 | 2440 |
| 58 | Norah Jones | 2 | 45 / 61 | 287 |
| 66 | Rory Gallagher | 2 | 18 / 45 | 287 |
| 72 | Joe Montana | 3 | 34 / 68 | 287 |

The materializer checks the article and section, speaker roles, original questions and annotated earlier answers byte for byte against the pinned QuAC input. It checks the original current answer against the contiguous first-user article span and its BPE IDs. Each selected original answer has two consecutive complete sentences. The shared instruction names a unique opening phrase for the first sentence and defines **One** as that sentence and **Both** as that sentence plus the following one. The final two clauses assign those scope words using **Use / Ignore** or **Select / Reject**. Both clause orders occur on every article. Within each pair swapping the scope words changes exactly two prompt positions. The instruction and full-prefix BPE multisets, lengths, first sentence range and release position are equal. The stop target is the first sentence and EOS. The continue target begins with the authorized original successor and contains the full second sentence followed by EOS. [Per-pair tokenizer receipt](gate.json).

Ordinary-client inputs are the unchanged genuine history with the new current instruction in `messages.json`, plus the authentication binding in `true.json` and the successor input. Reference targets live in the grading fixtures. The 4376 row schema uses `split: train` for compatibility with the generic driver. These 32 cases have zero fit weight. All cases have `wrong_occurrence: null`.

The first host build hit private tokenizer fields and the next host check exposed a one-byte mismatch caused by the first-user encoder's synthetic initial space and the copied span's source leading space. These were preparation errors. The corrected materializer checks the byte position and exact decoded slices. No model executed during data preparation.

## Reproduce on Wick

The sealed input directory is `/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4377-data.GKRDwlXq/sealed`. Its outer `members.sha256` digest is `1a71a7ef404d1ca102f52a4963253e0faf91bc143223b5fc80cebb2627625b89`. Both manifests verify and the independently materialized directory compares byte for byte.

```bash
base=/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4377-data.GKRDwlXq
unit=docs/loop/tasks/end-to-end-integration/codex-4377/data
"$unit/run-wick.sh" "$base/replay-new"
diff -qr "$base/sealed" "$base/replay-new"
(cd "$base/replay-new" && sha256sum --strict -c members.sha256)
(cd "$base/replay-new/cases" && sha256sum --strict -c members.sha256)
```
