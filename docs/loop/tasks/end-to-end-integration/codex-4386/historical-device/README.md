# Frozen V4 historical device evaluator

Run these commands through the unit's historical release wrapper. The Wick projection verifies the held tape, held role history and tokenizer against compiled-in SHA-256 values. It independently serializes each five-turn conversation with the ordinary `literal_roles_v2` protocol, checks the result against the tape and writes a deterministic projection with only the ordered row IDs and their tokenized prefixes. The projection also carries the three input digests. The run receipt binds the projected bytes to these inputs.

```text
v4-historical-device project TOKENIZER TAPE MESSAGES
v4-historical-device fixtures CHECKPOINT CUBIN TOKENIZER ENGINEERING_TRACES_JSON
v4-historical-device historical CHECKPOINT CUBIN TOKENIZER PROJECTION PROJECTION_SHA256
```

The two GPU modes verify the frozen D512/L10 artifact, tokenizer and SM89 cubin before creating a CUDA context. Device admission and exclusivity are the wrapper's responsibility. The released process requires one visible physical GPU UUID and disabled JIT. There is no portable scoring backend.

The unchanged published `bfy_v4_eval_records_kernel` starts every record with zero carry and history. Each round runs one block per active row. Offsets, input buffers and workspaces keep rows independent. The kernel reads the full prefix and any committed continuation IDs, then emits one greedy ID at the masked target. EOS and invalid BOS terminate without a commit. At the cap, the device consumes the final content ID on a last round. Weights, vocabulary permutations and workspace allocations are reused throughout the batch.

The fixture mode compares all four released engineering executions in a mixed-length batch, with the block order reversed, and individually. It checks the emitted IDs, stop reason, reply bytes, and 66 state boundaries using SHA-256 over the little-endian i32 carry and history words.

Historical mode admits 222 ordered rows and writes one JSONL object per row. The row includes the original prefix and its little-endian u16 digest, the actual device emissions through stop or cap 32, decoded response bytes, and the checkpoint, cubin, tokenizer, tape and projection digests. No labels or raw role text reach the GPU runner.
