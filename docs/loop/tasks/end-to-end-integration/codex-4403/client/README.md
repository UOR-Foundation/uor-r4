# Ordinary V4 source captures

Build the checkout's ordinary executable and the capture collector.

```sh
cargo build --release --locked -p uor-r4-integer --bin uor-chat \
  --no-default-features --features butterfly-v4-client
cargo build --release --locked --manifest-path \
  docs/loop/tasks/end-to-end-integration/codex-4403/client/Cargo.toml
```

The collector reads inference-only JSONL records containing a unique numeric
`id` and a `messages` array of ordinary role/content objects. It sends only
the serialized messages to the executable and uses the ID to join the
result to the grader. Pass the identical prompt file, model, tokenizer,
manifest and output cap to every arm.

```sh
collect-v4-source "$CHAT" "$MANIFEST" "$MANIFEST_PIN" "$CHECKPOINT" \
  "$TOKENIZER" "$PROMPTS" 32 stock "$OUTPUT"

collect-v4-source "$CHAT" "$MANIFEST" "$MANIFEST_PIN" "$CHECKPOINT" \
  "$TOKENIZER" "$PROMPTS" 32 matched "$OUTPUT" "$READER" "$READER_PIN"
```

Available arms are `stock`, `matched`, `matched_eos`, `exchanged` and
`exchanged_eos`. Each learned arm uses one authenticated reader artifact
for the entire prompt file. The collector labels the arm. The caller pins
the applicable artifact. Every capture preserves the ordinary client's
raw stdout bytes and full emitted-ID and recurrent-boundary trace. An
existing output file is refused.

The client interprets an ordinary current user turn ending in a question
mark by looking for the last punctuation-and-whitespace sentence boundary
before it. The split must coincide with an original token boundary, and the
question keeps the separating whitespace. Both ranges are half-open and
refer to the original prefix. A missing or unaligned boundary abstains.
This heuristic can split on punctuation inside a question or fail to find
a boundary after an unpunctuated passage. Measure exact split coverage
against grader metadata that stays outside the client.

Learned events record the absolute selected prefix address, the next
relative source cursor, the original source ID and both the vocabulary
proposal and accepted ID. The primary arms release into the live
vocabulary proposal. The EOS diagnostic arms accept EOS at the predicted
end of a selected span. Each copied ID is committed to the same ordinary
V4 recurrence. An abstention accepts stock proposals through normal
termination.
