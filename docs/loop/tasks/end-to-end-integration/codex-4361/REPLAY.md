# Reproduce the matched training and free-running comparison

The [pre-registration](SHEET.md) freezes the contrast, references and decision rule. Use the [cohort recipe](cohort/README.md) and [training instructions](train/README.md) to rebuild. The model-side executable sources, including the ordinary text client and its byte checker, are at `f67507ba0d7de15ca5d395c916f6060db389ec09`. The [training intake](evidence/training.sha256) pins the real starting weights, target tape, binary, kernel and historical fixture. Revision `c70a76f7e18c622001353c6708fc1b369b7ba678` adds the [count correction](COUNT-CORRECTION.md), its integer histogram check and the separate [control dispatcher](correct-count.sh).

## Device and client

From the repository root, set `unit=docs/loop/tasks/end-to-end-integration/codex-4361`. The source for the historical and diagnostic calibration kernel is in [the preceding experiment](../codex-4360/REPLAY.md). Build the additional histogram and CPU programs with the following commands in an isolated checkout.

```sh
nvcc -cubin -arch=sm_89 -O3 "$unit/eval/counts.cu" -o counts.sm89.cubin
cargo build --release --locked --manifest-path "$unit/eval/Cargo.toml"
cargo build --release --locked -p uor-r4-integer --no-default-features \
  --features butterfly-v3-client --bin uor-chat
cargo test --release --locked -p uor-r4-integer --no-default-features \
  --features butterfly-v3-client --bin uor-chat
```

Use the [finite](finite.sh), [TRAIN](training.sh) and [three-article device calibration](calibrate-client.sh) scripts on an owned sm_89 GPU. For a new held run use the three model invocations in the [original dispatch](held.sh) and the integer-only count invocation from the [correction](correct-count.sh). The archived original count cubin was withdrawn before use. Each stage verifies its inputs. A fresh experiment needs a fresh output root. A cold client takes an ordinary JSON message array, an independently trusted manifest SHA-256, and the two assets identified by that manifest. It prints decoded answer bytes on stdout and the termination reason on stderr.

```sh
uor-chat --butterfly-v3 manifest.json "$trusted_manifest_sha256" \
  model.uorbfy03 tokenizer.json messages.json 32 --trace new-trace.json
```

The [cold qualification script](ordinary/qualify.sh) binds each model identity from the TRAIN receipt, checks each byte of its output against the GPU trajectory on the predeclared text inputs, and writes `ordinary-gate.json`. The [client replay](ordinary/replay-held.sh) also checks each encoded prefix, little-endian digest, original output IDs and stop. Release the 222-article device panel only when all three arms pass all three cold conversations. Every device history intervention also reruns with placeholder diagnostic labels. A mismatch aborts scoring.

## Recount the captures on Wick

The private run root is `/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-grounded-reset`. From that root, point the following command at a fresh output directory. It reads recorded trajectories and original references without executing the model.

```sh
umask 077
a=received/panel
(cd "$a" && sha256sum --strict -c members.sha256)
bin/grade inputs/tokenizer.json inputs/held.jsonl \
  cohort/complete-reservation/final/held-messages.jsonl \
  "$a/frozen.rows.jsonl" "$a/reset.rows.jsonl" "$a/full.rows.jsonl" \
  "$a/counts.rows.jsonl" received/attempt02/checkpoints/COMPLETE.json graded-replay
```

The summary is deterministic. Each grading run randomly permutes the three candidate replies separately for each conversation and writes a private key. Use only the blind packet and rubric with graders. Once actual ratings have been collected, retain the particular key generated with the distributed packet. The model weights, reversible token sequences, complete original conversations and per-article key belong in the private archive.
