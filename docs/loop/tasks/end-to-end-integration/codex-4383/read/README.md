# Frozen V3 occurrence read

This adapter tests selection of an original source address at the ordinary
assistant opening. A key uses the last layer's recurrent carry immediately
after committing its token. The final assistant-marker carry supplies the query
after the full ordinary prompt. The capture producer must independently encode
the ordinary input and derive the complete user-content token range. The input
map retains the original zero-based prefix index, role and token ID at each
candidate. The adapter checks the range, row order, token IDs, and one-based
commit counts against the prefix. Training supervision enters separately.

The conversion convention is `v3-q15-i32-left8/v1`. Both V3 recurrence paths
round and clip each signed Q15 carry coordinate using `round_shift_q15` with
`ACT_CLAMP = 2^22`. The adapter rejects words outside that range, widens each
one to `i64`, and left shifts by a common eight bits. The resulting interval
`[-2^30, 2^30]` leaves a factor of two before the Q31 read's coordinate limit.
Right shift by eight bits and checked narrowing recover each V3 word exactly.
Margin uses the converted address units, 256 per V3 carry word before Q31 gate
rotation and folding. The stock margin update calculates its own exact
batch-wide credit shift from the converted tape. Capture, fit and serving all
use this same conversion.

The shared implementation is `Q31FirstPickRead::{apply,step,train_pick_step}`
in `uor-r4-native-vector`. The physical twins
`NativeVectorEngine::{first_pick_read,read_train_pick_step}` load the
ahead-of-time `native_vector.cu` image from `uor-r4-discrete`. Only the
Q31 query and key gates receive integer margin credit. The operation's legacy
next-token payload is inert for source-start election, using a one-row zero
table, zero payload IDs and zero payload weights. Original token IDs stay in the
typed occurrence map. The operator's one-based pick is an index into that map.
When a batch has different window sizes, padding comes strictly after each
window's real query and gets zero credit.

An optional caller-supplied abstention vector enters as an ordinary scored
competitor before the source keys. It has a nonzero target pick and loses
distance ties to any source occurrence. Zero target means skip credit. Zero
output pick means an empty candidate set. With abstention disabled, a nonempty
candidate set always produces a source address.

Gate bytes are the stock lossless `Q31FirstPickRead::to_bytes` payload. The
execution manifest must bind those bytes to the model, tokenizer, capture
convention, input scale and candidate policy. A finite replay compares stock
batched picks and every output word against incremental replay after loading
those bytes, then verifies the original winning address. Physical qualification
must compare the device and portable picks, output words, rivals, hinge losses,
accept decisions and serialized gate bytes on the same captured stream.

## Reproduction

From the repository root, run the finite synthetic controls without a CUDA
context or model artifact.

```sh
manifest=docs/loop/tasks/end-to-end-integration/codex-4383/read/Cargo.toml
export CARGO_TARGET_DIR="$PWD/local/codex-4383-read-host-target"
cargo test --offline --locked --manifest-path "$manifest"
```

Build the physical executable and ignored finite test on a CUDA build host.
`CARGO_TARGET_DIR` points to a fresh or unit-owned build directory. The
current recipe targets an sm89 RTX 4090. The `image` command reports the
source, PTX, cubin and stable ptxas-report digests without opening the device.

```sh
export UOR_NVCC_ARCH=compute_89 CUDA_DISABLE_PTX_JIT=1
cargo build --offline --locked --release --features cuda --manifest-path "$manifest"
cargo test --offline --locked --release --features cuda --manifest-path "$manifest" --lib --no-run
reader="$CARGO_TARGET_DIR/release/v3-occurrence-read"
"$reader" image
cubin=$(find "$CARGO_TARGET_DIR/release/build" -name native-vector.cubin -print)
cuobjdump --dump-elf "$cubin"
cuobjdump --dump-sass "$cubin" > native-vector.sass
awk -f docs/loop/tasks/end-to-end-integration/codex-4383/read/audit-sm89.awk native-vector.sass
```

After the physical finite release, run the following test under the unit's
exclusive device lease.

```sh
cargo test --offline --locked --release --features cuda --manifest-path "$manifest" \
    --lib tests::device_matches_cold_replay_and_multiwindow_margin_update -- --ignored --exact
```

It compares all output words and picks with portable replay and all update
fields against the stock Rust training oracle. Its three windows exercise
division by a non-power-of-two time and, at width 48, a non-power-of-two
credit stride.

The released fit consumes two separately pinned JSONL files.

```text
v3-occurrence-read fit CAPTURE CAPTURE_SHA LABELS LABEL_SHA MODEL_SHA TOKENIZER_SHA NEW_DIR
v3-occurrence-read score CAPTURE CAPTURE_SHA FIT_JSON FIT_SHA frozen|aligned|exchanged
```

The label file lists one pair per line in strictly ascending `pair_id` order.
The following example uses the same token ID at two original positions.

```json
{"pair_id":"01","a":{"case_id":"a","source":{"prefix_index":10,"token_id":47}},"b":{"case_id":"b","source":{"prefix_index":26,"token_id":47}}}
```

Every question occurs once in the matched schedule. Both original starts
must exist on both prompts, and the histories must agree through the later
start. The capture file can contain additional scoreable cases. Fit executes
two passes, A then B for every pair, and applies one aligned and one
label-exchanged update for each scheduled appearance. Batch size is one,
margin 256 and step shift 8. The frozen head contains the initial gate bytes.
Fit reopens each pass's gate artifact, reloads it, and compares the exact
state before publishing `fit.json`. The manifest binds the three final
gate SHA-256 values, each pass gate, and the step log. A 123-pair schedule
yields 492 opportunities per learned arm and 984 rows in `fit-steps.jsonl`.

Score loads the pinned manifest and the requested head from the same
directory, checks the artifact size and digest, then compares CUDA results
with raw signed words and picks from a portable replay after deserializing
the gate bytes. Score stdout carries the deterministic inference JSONL.
Fit timings go into `fit-timings.jsonl` and score timings go to stderr. They
measure elapsed calls including CUDA transfers and synchronization or portable
reload. The finite reproduction checks that two independent fits produce
byte-identical gate files, fit manifests, step logs and score stdout.

Unit 4385 adds a separately released physical fit using the alternate
answer occurrence as the rival at every supervised query.

```text
v3-occurrence-read finite-partner
v3-occurrence-read fit-partner CAPTURE CAPTURE_SHA LABELS LABEL_SHA MODEL_SHA TOKENIZER_SHA NEW_DIR
```

Run `finite-partner` under the exclusive CUDA lease before fitting. The
JSON receipt binds the device image and records both strict switch
directions, the selected stock third-site rival, the actual designated
ordinals, exact hinges, gate digests and input refusals. The fixture keeps
the third site's folded address fixed while changing its largest word.
The normalized credit changes, although the target and designated rival
are the same. Portable and physical steps, including cold reads, must
match on every output word.

Use a distinct output directory for `fit-partner`. It follows the stock
pair order, pass count, frozen gate, update scale and artifact filenames.
The step log additionally includes `target_pick` and `designated_rival`,
the latter an original `{prefix_index,token_id}` address. On aligned
steps the target is the case's own annotated source and the rival is the
other answer. Exchanged steps reverse those roles. The existing
`rival_pick` reports the actual query rival and must match the resolved
designated address. The stock manifest digest binds the complete step
log. Use the ordinary `score` command with either fit manifest to replay
the full candidate field without labels.
