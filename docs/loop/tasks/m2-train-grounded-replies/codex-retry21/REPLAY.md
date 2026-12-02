# Replay the retry comparison on Wick

The serving work ran in `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-unresolved-retry` on Wick's UOR ZFS dataset. The previous instrument and its raw capture are in the sibling directory `20261121-codex-remaining-form`. D11 SHA-256 is `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. The bound tokenizer is `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Start from the exact package and patch in the [writer instructions](../../../../labs/question-causal-state/unresolved-retry/README.md).

The [capture recipe](capture/README.md) seals both scripts and target strings before generation. The writer receives one packet with the supplied original job source, form IDs, real prompts, and ordinary replies used only for parity. It never receives the desired reply, stop/continue class or pair IDs. The same native pass generator runs for both retry policies. Each prompt receives the no-state, nothing-remains and home-remains arms.

To grade from completed native predictions with a freshly built research panel package on Wick, pass an unused grade directory:

```sh
runs=/mnt/plexpool/uor-r4-corpus/runs
run="$runs/20261121-codex-unresolved-retry"
unit=docs/loop/tasks/m2-train-grounded-replies/codex-retry21
"$unit/evidence/grade-wick.sh" "$run/capture" "$run/results/blanket.json" "$run/results/selective.json" "$OUT/grade" "$run/independent/target/release"
```

The Rust grader replays original user job entries and genuine first-turn assistant history, compares the old combined writer, checks corresponding generated passes across policies, and scores the returned ID sequence including EOS. The per-case disposition calculation compares each returned reply to its own initial generated pass. Use the separate [audit](FIT.md) to independently reproduce the grade and check each miss witness.

To enumerate eligible earlier native pointer stands on the *historical* exact stops, run `jq --slurpfile grades "$runs/20261121-codex-remaining-form/grade/grades.json" -f "$unit/evidence/historical.jq" "$run/fixture/historical-blanket.json"`. This evidence is separate from every fresh grade. The pointer's source-search interval, equal token pair, reach and anchor are checked from the actual prompt and generated history.

## Custody

The full prediction packets, historical witness replays, fresh ordinary transcripts, source package, independent grading receipts and stock predictions are retained in a compressed archive on the separate Wick ZFS dataset. Its location is `/mnt/plexpool/uor-r4-corpus/archives/codex-unresolved-retry-20261121/evidence.tar.zst`. Archive SHA-256 is `1c88d144500a0d2010599aa91b2f432b1cd8a1e41143350ddb6a881905751350`. The compressed archive passed integrity checks on Wick and on local readback; extracting the full selective prediction packet reproduced its original SHA-256. The raw working directory also retains both independent clean predictions and the separate build targets. The private Hugging Face dataset rejected this unit's backup because its private storage quota is full. Git records the fresh paired grades, step-by-step evidence for the historical target set, capture and source. [Archive checksum](evidence/archive.sha256) · [Independent receipts](evidence/receipts.sha256)
