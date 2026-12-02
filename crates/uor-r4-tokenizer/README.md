# uor-r4-tokenizer

The shared Hugging Face **byte-level BPE** engine and the stable tokenizer identity used by every
run and every served artifact.

A tokenizer is part of the artifact's identity. Training and serving compare the pinned SHA-256, and
a checkpoint or a request with a different tokenizer is refused rather than silently decoded with
the wrong vocabulary.

## What it does

- Loads and runs byte-level BPE tokenizers.
- Carries the tokenizer identity (hash and vocabulary) through training and export.
- Provides the tokenizer tooling used by the data pipeline.

## The pin matters

The 8k corpus line pins
`7d1d0ce286ad0ed190272410d6add285a2d74f3be09ce05342b3d3ef8547603b`; `train-in-space` refuses any
other `tokenizer.json`. There are two 4,096-token tokenizers on `main` (different EOS/BOS
conventions), which is why cross-lab panels are sealed as text rather than as token ids.

## Build and test

```sh
cargo check --locked -p uor-r4-tokenizer
cargo test  --locked -p uor-r4-tokenizer
```

See [data and tokenizer](../../docs/model/data-and-tokenizer.md) and the
[backend handoff](../../docs/labs/one-model-end-to-end/HANDOFF-BACKEND.md).
