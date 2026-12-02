# Replaying the addressed successor comparison

On Wick, the run root is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-assistant-next`. The sealed predecessor is the adjacent `20261121-codex-key-swap` run. Use a fresh run root with the sealed capture and reviewer files staged there for a replay. The dispatch and grading scripts create new directories.

1. Reproduce the [stock-client capture](capture/README.md). Each second turn contains the complete genuine first assistant reply from the same process. The two arms take identical strict input. The separately verified, final reference is `audit/reference-final.json` in the Wick packet. Rejected preflight material stayed outside the held cohort.
2. Follow the [writer build and historical calibration](../../../../labs/question-causal-state/assistant-next/README.md) against the predecessor source. Pin the executable in the [final FIT](FIT.md). Supply it to the [dispatch script](evidence/dispatch-wick.sh) along with the run root, the #4154 executable and the definitive FIT manifest. This runs native and authenticated Next in both constant third-period states and checks the predecessor's same and swap modes. [Sealed output hashes](evidence/raw.sha256)
3. Run [grade-wick.sh](evidence/grade-wick.sh) with the run root and a new output directory. The first comparison checks that the frozen predecessor gives the same native trajectories on a row-by-key basis and the prefix through the addressed opener is identical between arms. The grader reconstructs the assistant start from the ordinary transcript and compares the home tokens through their period to the separate current-user source spans. A historical scorer control removes only the value's first source address while preserving its surface text and full-reply EOS. [Grade source](evidence/grade.jq) · [Provenance control](evidence/grader-controls.sh)
4. Replay the [native fallback observer](../../../../labs/question-causal-state/assistant-next-fallback/README.md) to distinguish stored rows from internal addressed reads after the writer drops provenance. Use the paired ledger with the two fully graded arms to examine individual first and retained streams.

```sh
out=/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-assistant-next/grade
recipes=docs/loop/tasks/m2-train-grounded-replies/codex-assistnext21/evidence
jq --slurpfile native "$out/native.json" -f "$recipes/paired.jq" "$out/next.json"
```

The published paired ledger adds the complete first and returned token sequences to the archived projection. Both projections use the same sealed grades. The published dispatch recipe also checks the supplied file hashes against the recorded identities before launching the binaries.

The compressed raw evidence lives in `/mnt/plexpool/uor-r4-corpus/archives/codex-assistant-next-20261121/` on Wick ZFS. The verified laptop mirror is `~/uor-r4/local/codex/assistant-next-20261121/`. [Archive SHA-256](evidence/archive.sha256) · [Archive readback](evidence/archive-check.txt) · [Independent audit](AUDIT.md)

The archive contains 1,010 files. Extraction on Wick compared each file to the original and rechecked the nested seals. The mirror passed the same archive SHA-256. The private Hugging Face dataset rejected this upload because the account reached its private storage limit.
