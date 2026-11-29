# [codex] Visible D87 conversational completions

The source is the registered 4,060 groups selected from D87 TRAIN. The builder verifies the exact archived records and tokenizer bytes. It reads the original user prompt and the donor's final visible answer. Detached reasoning is discarded. Neither the reference answer nor donor provenance enters the client projection. The complete answer is re-encoded in the product literal-role protocol and must append to the exact ordinary assistant prefix, with all answer positions masked on and EOS inside the cap.

Each selected response has at least four alphabetic words and a later lexical target whose original token ID is absent from the prompt. The 1,078-token prefix bound is the existing full trainer capacity. Select the seeded SHA-ranked groups in source round robin, deduplicate normalized prompts and answers across both splits, and distribute alternate draws to fit and development. These are development records from the production TRAIN corpus. A group omitted from this update may have occurred in pretraining. The original sources include user dialogue and mathematical questions. Each reference is donor-generated and other replies can be valid.

On Wick use the released product tokenizer and archived structured records as inputs to the Rust binary. A second invocation must reproduce the first panel byte-for-byte. After merging both domains, replay the paired-panel assembly and compare the manifest.

```sh
cargo build --offline --release --locked --manifest-path donor/Cargo.toml
v4-natural-donor-panel RECORDS_JSONL TOKENIZER_JSON NEW_DOMAIN_DIR
bash assemble.sh SQUAD_DIR DONOR_DIR NEW_PAIRED_DIR
```

The companion `ballot` binary reads the combined panel and the ordinary captures. It uses private randomization across A/B/C within each held donor prompt and writes the ballot and decoding key to separate files. The grader can score an alternative plausible answer for task fulfillment, factual support, coherence and completion. An empty ballot contains no human-grade result. The real response bytes, including invalid UTF-8 if present, remain in the sealed captures.
