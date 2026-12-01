# Ordinary V3 original-occurrence state capture

The input is one JSON object per line with a unique string `case_id` and
`messages` containing one real user role/content object. Use the intake's
`grade/ordinary-messages.jsonl` and its trusted SHA-256. The capture accepts
only those fields and reads no pair memberships, labels, annotated answer
ranges, passage boundaries or generated response tokens.

Both backends independently use the ordinary client's
`encode_discrete_messages` under the pinned literal-roles V2 tokenizer. The
same serializer provides the user content range, and the capture checks its
full encoding and the ending assistant marker against the ordinary prefix.
The primary candidate set is every token position in that user content range,
including the question and any ordinary metadata. The serializer's leading
space belongs to the content encoding. Repeated token IDs keep separate
absolute positions. BOS, structural role markers and the separator before the
pending assistant turn are outside this candidate range.

## State and exchange

Each candidate and the query record `position` (zero-based original prefix
index), `token_id`, `role` and `tokens_seen`. The convention
`final_layer_post_commit_carry_q15` means that the position's token has been
consumed exactly once and `tokens_seen = position + 1`. Candidate role is
`user_source_content`. The query role is `assistant_marker` and its position
is the last original prefix index. No assistant token has been generated at
that point.

The 512 signed Q15 words come from the last recurrent layer's carry. The
portable implementation observes `ButterflyV3Model::step` and reads
`session.carry.last()`. On CUDA, the existing SM89 compact replay kernel
writes each layer's recurrent words at `carry_gl + layer * dim`. Its original
driver splits the readback in ascending layer order. Capture selects the last
layer at offset `(layers - 1) * 512` after each teacher-forced **input**
segment. Both paths share the capture map and serialization. The output head
projection, `ButterflyV3StepOutput.hidden_q15`, is a distinct vector.

Both recurrent implementations store `hn` through `round_shift_q15`, which
clips each word to `[-2^22, +2^22]`. Capture rejects words outside this range
and writes the signed i32 values directly. A subsequent global factor of 256
maps the full source range to `[-2^30, +2^30]` in signed i32. It belongs to the
Q31 adapter.

`uor-r4.v3-occurrence-state/1` rows contain `case_id`, deployed checkpoint
and tokenizer SHA-256, `convention`, original `prefix`,
`prefix_u16le_sha256`, the half-open `candidate_prefix_range`, ascending
`candidates` and a final `query`. Each snapshot contains the raw
`carry_q15` array, its `carry_i32le_sha256`, and a `state_sha256` in the
existing client's field order. The latter hashes all layer carries and then
all layer shift history words as i32 little-endian, followed by the
u64 little-endian consumed-token count. Map mode emits
`uor-r4.v3-occurrence-prompt-map/1` with the prefix and range alone and
opens no model or CUDA driver.

## Commands

From this directory, set the Cargo target directory to a lab-owned build
directory.

```sh
cargo test --locked --features cuda
cargo build --release --locked --features cuda
v3-occurrence-state-capture map TOKENIZER INPUT_JSONL INPUT_SHA256 \
  > map.jsonl 2> map.receipt.json
```

Run trained-checkpoint capture only after the unit's independent FIT and
top-session GO. Use the established exclusive Wick lease and the already
qualified AOT cubin. The executable verifies the pinned original V3 serving
manifest, checkpoint, tokenizer, input and CUDA cubin. Use the paths in
[4378's dispatch](../../codex-4378/run/run-wick.sh).

```sh
v3-occurrence-state-capture portable TOKENIZER INPUT_JSONL INPUT_SHA256 MANIFEST CHECKPOINT \
  > portable.jsonl 2> portable.receipt.json
CUDA_DISABLE_PTX_JIT=1 CUDA_VISIBLE_DEVICES=0 \
  v3-occurrence-state-capture cuda TOKENIZER INPUT_JSONL INPUT_SHA256 MANIFEST CHECKPOINT CUBIN \
  > cuda.jsonl 2> cuda.receipt.json
cmp portable.jsonl cuda.jsonl
```

Require both commands to exit successfully, verify the tape SHA-256 and
row/candidate/query counts in each stderr receipt, and compare the streams
byte for byte. The CUDA receipt also records the validated AOT cubin,
device name and compute capability. Publish any mismatch as an instrument
failure before fitting. Each mode writes source-state evidence only.
