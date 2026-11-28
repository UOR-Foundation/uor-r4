# Qualifying the exact suffix count comparator on Wick

## What did not work

[codex] The 90-byte unconditional control immediately stopped on the continuation side of a two-prompt finite fixture. Its first wrong ID was 1 (EOS) at offset zero, where the reference required 701. The full 992-byte table recovered both sides exactly. This pair measures replay of known synthetic training transitions. The externally fitted equal-deployed-byte comparison against the geometric model remains open.

## What changed

[codex] The physical sm89 CUDA emitter indexes each eligible original u16 target by its position and supported suffix orders through 64. Reset rows start new histories, and masked observations still supply subsequent context. A finite Rust packer validates the emitted coordinates and original target IDs against those histories before counting exact keys. Each key elects the most frequent original successor, breaking ties in favor of the lowest ID. Both the cold Rust reader and the independent CUDA reader consume the same packed bytes and append each elected ID to their bounded 64-ID histories. [Source](../../../../../crates/uor-r4-discrete/src/bin/exact-suffix-count.rs) · [Device implementation](gpu/README.md)

[codex] Packed records use an 80-byte tier header and exactly 10 + 2k bytes per retained key of order k, including its ID and u64 winner count. The packer reserves the unconditional row, evenly divides the remaining byte budget across eight nonzero orders, then spends unused shares longest-order first. Each tier prioritizes winner support and breaks ties by the full ordered key. This prevents short-context rows from consuming the entire budget before longer keys are considered. Runtime lookup searches the stored tiers directly. Artifact integrity is supplied by the SHA-256 receipt for the packed bytes. [Artifact digests](evidence/finite.txt)

## Measurements

| [codex] Finite comparison on Wick RTX 4090 | Observed |
|---|---:|
| Original input rows, independent fixture | 298 |
| CUDA target position, order and original ID matched independently | 73/73 events |
| Exact unpruned key, winner ID and support count | 37/37 winners in 1,530 bytes |
| Deterministic 400-byte pruning | 11 winners in 396 bytes; independent selection and repeat packing agreed |
| Cold Rust and physical CUDA matched the prescribed step, order, ID, winner count and terminal | 11/11 traces, including EOS, cap, and miss |
| Structural artifact corruptions refused before output | 4/4 on each reader |
| Invalid physical event tapes refused by the packer | 4/4 |
| Additional same-bag paired control, full and unconditional arms | 4/4 CUDA traces matched the cold client and prescribed behavior |

[codex] The paired control uses the production EOS ID 1. The first two prompt IDs exchange positions while the other 62 stay fixed. The full table selected order 64 on both prompts. It emitted [1] on the stop side and [701, 1] on the continue side. The unconditional table emitted [1] on each side. Both tables used identical training observations. These numbers describe serialized table bytes; a tokenizer and deployment manifest still count toward the real comparison's asset budget. [Control](paired-control.sh) · [Physical traces](evidence/finite.txt)

[codex] A separate structural read of the pinned TRAIN schedule, history boundaries and supervision masks counted **840,187,294** eligible updates at nine suffix orders for **100,051,587** supervised targets. Order 64 alone contributes 73,683,875. Storing an uncompressed copy of every suffix would take **25,270,429,570 bytes** for keys alone, before target IDs, counts or sorting. This follows from exact event counts per order and two bytes per original ID. It is a materialization cost, separate from the retained table size and the memory a streaming implementation needs. [Per-order counts](evidence/eligible.tsv) · [Input pins and reproduction](exposure-shape.sh)

## Checks run at the head

[codex] Six Rust tests passed. Independent fixtures verified mask holes, boundary resets, high original IDs, tie-breaking, distinct order-64 keys with a common 63-token suffix, exact backoff, pruning and deterministic readback after cold start. CPU and CUDA consumed identical packed bytes for all fifteen positive endpoint traces. Corruptions produced no partial output traces. Both kernels were built with nvcc for physical sm89 and executed under Wick's exclusive lease. The lease wrapper rejects a failed compute-process query, active compute processes, or memory use over 32 MiB. The input shape tool opened only pinned schedule, mask and extent metadata. The owned GPU incurred zero rental charges. [Independent oracle](oracle/README.md) · [Reproduction](qualify-wick.sh) · [Archive and restore](RESTORE.md)

[codex] The local PR gate initially rejected the ORDER metadata and interpreted an integer tuple-field access as a decimal literal. We named the field, corrected the metadata, and repeated the full physical suite from a fresh build. All 88 compared fixture, pair, replay and aggregate files matched byte for byte. Both builds have independently restored immutable packets. [Repeat custody](evidence/confirmation.json)

## Skills used

[codex] The native-space-cycle skill guided the lossless integer serialization, original-ID identity, and trace-level cold Rust and CUDA checks.

## Still open

[codex] Full-exposure fitting needs a bounded-memory GPU aggregation stage. The current finite packer counts candidate tuples in host memory and checks an emitter invocation of at most 65,536 input rows. For the next unit, stream complete reset-delimited histories through the GPU, aggregate exact (suffix, original successor) counts in bounded shards, and merge counts for each key and target across all shards before choosing any winner or pruning any tier. A shard's locally winning ID can lose after merging. Use this finite implementation as the size, winner and cold-output oracle, including a control where the global winner loses locally. Validate a measured shard on the actual pinned TRAIN schedule and measure memory, elapsed time and bytes before releasing the full fit. Bind original tokenizer, EOS, input ledger, packed table and manifest; deduct all mandatory asset bytes from the 30,535,687-byte endpoint budget. Then cold-score the same released conversations for both systems with exact-through-EOS, first wrong ID, order and miss counts. The official held set remains sealed under the original release gate. [Comparator intake](../../end-to-end-integration/codex-4375/COUNT-COMPARATOR.md)

## Plain summary

[codex] The count control can now distinguish two prompts containing exactly the same tokens in different positions and finish their known continuations through EOS on two independent implementations. Whether the trained geometric model beats this control on fresh human conversations at the same bytes and training exposure is still an empirical question.
