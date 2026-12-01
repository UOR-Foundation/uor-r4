# Frozen V4 one-copy release

Build the ordinary client with `cargo build --locked --release -p uor-r4-integer --features butterfly-v4-client --bin uor-chat`. Build this client with `cargo build --locked --release --features physical` from this directory. The historical evaluator and existing cubin supply the physical transition.

The release schema is `uor-r4.4400-copy-release/1`. Each of `client`, `chat`, `checkpoint`, `tokenizer`, `cubin`, `stock_capture`, `blind`, `grade`, `aligned`, `exchanged` and `frozen` is an object with a `path` and a `sha256`. Supply where to find the original bound role files in `messages_dir` and specify the locked physical device UUID in `gpu_uuid`. The learned selections come from the sealed correct-assignment, exchanged-assignment and no-update reader outputs respectively. The separate grade input supplies only the two diagnostic address controls. All six arms retain every panel row.

```sh
v4-copy-release-client preflight RELEASE RELEASE_SHA256 PREFLIGHT_COUNTS_JSON
v4-copy-release-client ordinary RELEASE RELEASE_SHA256 ORDINARY_OUTPUT
v4-copy-release-client physical RELEASE RELEASE_SHA256 PHYSICAL_OUTPUT ORDINARY_OUTPUT
```

Run preflight before measuring. Dispatch physical capture within the reviewed lease and disable JIT via `CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1` with the specified device as the sole visible UUID. Each command creates a new output path. Ordinary retains literal per-row source and client traces. Both capture modes emit one JSONL per arm with `id`, `prefix_u16le_sha256`, `emitted`, `stop`, `response_bytes`, `state_boundaries`, `vocabulary_proposal`, `copy_source` and `source_action`. `source_action` is one of `copy`, `absent`, `unmappable_fallback` and `abstained_fallback`.

The ordinary client's opt-in `--copy-source` file is JSON null or one original token address. It binds the original message file and prefix digests, absolute prefix token index, original token ID and byte range within the final user turn. The client recomputes those identities through ordinary literal V2 framing and validates the token against that turn's contents. The byte range counts original user bytes and clips the framing space when it belongs to the first user piece. The byte range maps through V2 Unicode trimming and CR/CRLF normalization to the unmodified user message. Trimmed whitespace is outside the valid token ranges. The copy action substitutes one proposal in the normal loop. The copied original ID and every subsequent emitted content ID are committed to the same prepared checkpoint session. V4's original cap semantics commit the eighth token and omit the next proposal.

The physical evaluator replays the original teacher prefix on the canonical SM89 cubin for the vocabulary proposal and pre-copy recurrent boundary. For a copy it replays the teacher prefix with one appended original ID, then requests seven autonomous proposals. The first boundary of that continuation is the post-copy boundary. The comparison covers emitted original IDs, termination, bytes and recurrent carry/shift hashes at every exposed boundary. The cubin does not expose per-step internal route or read choices, and the copy-address check is in the ordinary client. Both absent captures must also match the sealed 4398 true-fit ordinary trace.
