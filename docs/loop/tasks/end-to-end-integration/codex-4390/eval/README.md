# Paired V4 rank and ordinary reply evaluator

Build the locked Rust package on Wick with `cargo build --locked --offline
--release --features physical --manifest-path eval/Cargo.toml` from the unit's
parent. Use a new Wick ZFS target. `physical` adds the canonical 4386 SM89
replay host. It includes that source directly and uses the same published
`bfy_v4_eval_records_kernel` for every arm. No device inference is part of the
build or finite unit tests.

## Before model execution

Build and pin the shipping `uor-chat` with `butterfly-v4-client`. Stage the
original TRAIN tape, role records, 4382 candidate digest ledger, and released
tokenizer on Wick. Project the pinned inputs into a fresh directory.

```text
v4-paired-eval project TOKENIZER TRAIN_TAPE ROLES CANDIDATES NEW_PROJECT_DIR
```

The projector checks input hashes, ordered IDs and pair membership, exact final
question equality, literal role rendering, and the 4382 prefix and message
hashes on every row. `projection.json` holds the ordered IDs and causal token
prefixes for physical replay. The 178 individual `*.messages.json` files contain
only role and content for `uor-chat`. Keep these textual messages on Wick. The
projector does not read answer fields into its types.

After the fit has produced its final sealed artifacts, bind its exact frozen,
true and exchanged checkpoint hashes to the top-session evaluation release.
The trusted release hash is an external argument. The file schema is
`uor-r4.4390-eval-release/1`. Its fields are `schema`, `projection_sha256`,
`chat_sha256`, `physical_sha256`, `cubin_sha256`, `gpu_uuid`, and
`checkpoints`. `checkpoints` maps `frozen`, `true`, and `exchanged` to their
own SHA-256 values. The evaluator requires the original frozen checkpoint
digest and the exact published 4386 cubin digest. Take trained arm pins from
the checksum-verified fit completion record. One leased UUID must match the
release; the canonical replay also requires both CUDA JIT disables.

## After release

Run these once per arm. Create the parent directories ahead of time, leaving
the arm directory absent.

```text
v4-paired-eval capture RELEASE RELEASE_SHA CHAT ARM CHECKPOINT TOKENIZER ROLES PROJECT_DIR ORDINARY_ROOT/ARM
v4-paired-eval physical RELEASE RELEASE_SHA ARM CHECKPOINT TOKENIZER PROJECTION CUBIN PHYSICAL_ROOT/ARM
```

The ordinary harness cold-starts the shipping client separately for each role
history and permits up to 32 self-fed content steps. It verifies the framed
prefix and all client manifest and trace identities. It admits natural EOS or
the registered cap. A BOS or another unregistered stop fails the instrument.
The primary capture includes decoded response bytes, committed IDs through
termination and the carry and shift-history SHA-256 at every proposal or cap
boundary.

Send the GPU host only the executable, label-free token projection, checkpoint
bytes, release, tokenizer and published cubin. The GPU independently generates
every trajectory and captures the same committed IDs, bytes and boundary hashes.
Download and verify the complete GPU output before using it in the grader.

```text
v4-paired-eval grade RELEASE RELEASE_SHA TOKENIZER TRAIN_TAPE ROLES PROJECTION FIT_ROOT ORDINARY_ROOT PHYSICAL_ROOT NEW_GRADE_DIR
```

Before opening annotations, the grader requires all 534 ordinary and physical
rows to agree on IDs, stop, reply bytes and all state boundaries. It independently
rebinds both gold sequences to the authentic role serialization, reopens each
checkpoint, checks its configuration and permutation against frozen, and records
both own and exchanged grades. The one pair with a verbatim prior assistant
answer is identified from the original roles. It remains in the total. A second
summary contains the other 88 pairs.

The rank diagnostic recomputes exact integer head dots from the prepared
terminal hidden vectors. It checks the reconstructed full-field greedy winner
against the ordinary and physical capture. It retains all eligible coarse
scores and all eligible fine scores in the winning, own and partner cells.
It records the strongest rival and its signed score, strict rank, count of ties
and native rank with the lower slot tie rule. Fine-score comparisons between
own and partner are defined only within the same cell. Any after-space diagnostic
marks whether ID 223 actually committed and whether either reference began with
it. A reference-only step is a separately reported intervention and never
changes a captured reply. For emitted ID 223, the resulting state boundary and
next ID must also match the captures.

The final grades record first original ID, first ID after standalone space,
first incorrect offset and actual/reference IDs, and exact IDs and bytes through
natural EOS. Full reply grading uses both original and exchanged references
without altering any output. The suite verifies on TRAIN only, so its results
measure learned behavior on those examples and do not establish transfer.
