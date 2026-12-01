# Historical Butterfly comparison

Run only after the historical-input release and the V4 physical/client parity gate. Run from a restored, checksum-verified Codex 4361 custody archive for the historical inputs and baseline rows. The archive and its published restore receipt bind the raw historical files. The grader checks the tokenizer, tape, message and original CoQA digests against published pins. It independently joins the original CoQA article and third answer, then verifies history bytes and re-encodes the role prefix and label IDs. It verifies the identity fields of each archived comparator row.

```sh
cargo run --locked --release --manifest-path /path/to/codex-4386/grade/Cargo.toml -- \
  tokenizer.json held.jsonl held-messages.jsonl coqa-train-v1.0.json v4.rows.jsonl \
  frozen.rows.jsonl counts.rows.jsonl > historical-grade.json
```

V4 rows are JSONL objects. Add the historical `id`, `tape_sha256`, and `response_bytes` (an array containing exact client stdout bytes) to each ordinary client trace. The grader also accepts compact captures with the same checkpoint, tokenizer, prefix hash, emitted-token and stop fields. If supplied, the full prefix and `max_tokens` must agree with the independently encoded prefix and cap of 32. Preserve the original parity traces and receipts. This grader does not execute a model, verify physical state parity, or produce human usefulness judgments.

The report marks the earliest divergence from the reference ID sequence at a zero-based index. When a capped stream is a proper prefix of the reference, the first missing token is the divergence and the emitted token field is null. Premature EOS closes the reply before the reference content token length. First content is the first token with any non-ASCII-whitespace byte. First word uses the first ASCII whitespace-delimited decoded field, preserving punctuation and case. Exact bytes compare the complete decoded output, including whitespace, through EOS. A separate trimmed-bytes metric preserves the prior grader’s ASCII edge trimming. The repeat diagnostic marks three consecutive copies of an ID block at the end of the content. It is a surface measure of repetition.

Question-switch eligibility requires the same pinned literal question digest, distinct pinned passage digests, and distinct first content IDs. Both sides must elect their respective first content IDs. The report preserves the eligible denominator even when it is zero. V3 and count results use the published historical comparator trajectories. Their data exposure and deployed bytes differ from V4.
