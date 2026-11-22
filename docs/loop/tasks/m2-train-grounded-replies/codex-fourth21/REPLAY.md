# Replaying fourth-home copy and release on Wick

Use the pinned integer D11 of [the preceding third-period experiment](../codex-third21/REPORT.md), SHA-256 `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. The supplied populated third-period choice is held fixed, Nothing on the stop request and Home on the continue request. The native program runs constant states on both prompts; the reference label is used only when grading.

1. Reproduce the [fresh pairs and ordinary transcripts](capture/README.md). Verify original user addresses and shared first assistant turn. Both references start with the same three sentences and fit the 48-token budget.
2. Apply the [fourth-home diagnostic](../../../../labs/question-causal-state/fourth-home-release/README.md) to a private copy of the frozen preceding source. Run both constant third states for each of the four fourth-home policies. Use `results/{nothing,home}-{base,entry,eos,both}.json` for the eight fresh packets.
3. Build the panel's Rust `grade-release` and `check-job-source` under `independent/target/release`. Point the [grading script](evidence/grade-wick.sh) at a new directory. The optional third and fourth arguments select the capture and results when replaying the previous panel.

```sh
n=/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-fourth-home
unit=docs/loop/tasks/m2-train-grounded-replies/codex-fourth21
"$unit/evidence/grade-wick.sh" "$n" "$n/grade-replay"
```

[All returned source addresses and token IDs](evidence/ledger.json) · [First and returned token grades](evidence/grades.json) · [Exact counts](evidence/outcomes.json) · [Independent FIT](FIT.md)

Wick retains the compressed evidence at `/mnt/plexpool/uor-r4-corpus/archives/codex-fourth-home-20261121/evidence.tar.zst` and the workstation retains a verified copy at `~/uor-r4/local/codex/fourth-home-20261121/`. The eight primary packet hashes read back from the archive match the live packets. The archived members of the independent predispatch and final manifests were extracted separately and all 35 and 9 entries, respectively, verified. The independent FIT was written, synced and read back on Wick at 02:03:31 UTC on November 22 before the first held invocation at 02:04:12. The private Hugging Face upload was rejected at the account storage quota. [Archive digest](evidence/archive.sha256) · [Writer seal](evidence/writer-fresh.sha256) · [FIT seal](evidence/PREDISPATCH.sha256) · [Audit seal](evidence/AUDIT.sha256)
