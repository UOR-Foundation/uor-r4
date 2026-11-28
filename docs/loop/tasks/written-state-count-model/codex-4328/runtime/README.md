# Replay the ordinary frozen client on Wick

The runner sends the sealed user texts to the ordinary `uor-chat --discrete --say` command with the artifact-bound tokenizer, literal dialogue protocol 2, greedy decoding and a 12-token cap. Its only input from the panel is `prompts.jsonl`, which holds case IDs and exact user text. The shell preserves trailing newlines in the text. The deterministic grader and supplied-address controls consume the trace separately.

Build the trace CLI in an isolated checkout. Use the existing #4327 generic client as the original executable and verify its digest from the run's input manifest. The unchanged executable provides the uninstrumented replay for default and authenticated copy.

```sh
cargo build --locked --release -p uor-r4-integer \
  --features p1-count-serving,release-factorial-diagnostic \
  --bin uor-chat --bin verify-native-copy --bin verify-native-occurrence
bash "$UNIT/runtime/run.sh" "$WICK_RUNS" "$FRESH_OUTPUT" \
  "$TRACE_CHAT" "$ORIGINAL_CHAT" "$SEALED_PROMPTS" "$PROMPTS_SHA256"
(cd "$FRESH_OUTPUT" && sha256sum --strict -c SHA256SUMS)
```

`WICK_RUNS` is `/mnt/plexpool/uor-r4-corpus/runs`. Create the new output as a child of `$WICK_RUNS/20261127-codex-ordinary-source`. The driver verifies the base, balanced and paired artifact SHA-256, the tokenizer, both client executables, the panel and the runner around collection. The manifests name the original Wick paths. The per-process `.time` rows record case ID, execution mode, wall seconds, user seconds, system seconds and peak RSS in KiB. They include process start, model loading, generation and serialization.

The driver emits a traced and uninstrumented row for every case, artifact and mode. The plain records agree field for field after removing the trace field. Authenticated copy consumes its copy request on the first emitted token. Every following token is a native prediction from the actual self-fed prefix. The default trace checks its observed writer ID against the original production prediction at each step. The diagnostic `--no-native-occurrence` arm runs the existing marker fallback on the same prefix and has no occurrence or copy action at any step. Its uninstrumented replay uses the same diagnostic flag with tracing omitted. The ordinary `--read-mode no_read` option is tested separately on the first four sealed cases and compared to the complete default traced records for all three artifacts.

Each trace records the retained window offset and length, last causal token, occurrence framing and score decision, separately read and claimed original positions and IDs, the native proposal and committed token, whether the claim won the write, and the frozen trace words. `prefix_start + source_pos` is the original token address when the reader selects a source. The runner checks that the exact token at that address matches the native gate token, every commit matches the generated IDs, and the next step sees the actual preceding commit. Source-read framing rejection, exhausted token cap and emitted EOS remain distinguishable in the raw records.
