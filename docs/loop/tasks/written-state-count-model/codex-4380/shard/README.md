# Bounded CUDA suffix count shard

Each input is a nonempty stream of at most 131,072 four-byte rows in the
format `u16le original_id, u8 reset, u8 mask`. Both flags are binary and the
first row resets. Reset rows and unsupervised rows contribute context. Only
non-reset rows with mask 1 contribute votes. A vote at order \(k\) requires
\(k\) previous IDs in the same reset segment. Orders are 0, 1, 2, 4, 8, 16,
24, 32, and 64. If splitting inside a segment, supply up to 64 preceding
rows as overlap at the start of the next shard. Force the first overlap row
to reset and set all overlap target masks to 0. Preserve real resets in
the overlap and in the owned rows. The row limit includes overlap.

Every output record consists of `u8 order, order × u16le context_id, u16le
successor_id, u64le count`. The stream has no header or padding. Records
sort by numeric order, then lexicographic numeric original IDs from oldest
to newest, then numeric successor ID. Each record has a positive count.
An input with no eligible targets generates a zero-byte stream. The stream
includes every competing successor and is ready for summation across
shards before global winner selection.

## Build and run on Wick

Stage the source directory under `codex-4380/shard/` and preserve the
relative path to the existing `codex-4379/gpu/wick-lease.sh`. Run these
commands from the shard directory in a fresh private staging tree.

```sh
bash build-wick.sh
bash qualify-wick.sh
bash run-wick.sh INPUT.bin OUTPUT.cells
```

The build uses `nvcc` and emits native `sm_89` code. The runner verifies
the build manifest, acquires the shared Wick lock, and checks physical GPU
identity and idle status through the 4379 lease script. The wrapper
disables PTX JIT. The build checks every decoded GPU function against an
integer SASS opcode allowlist and fails on unknown opcodes or missing
kernel disassembly. The merge computes run indices and in-run offsets
with shifts and masks to avoid the compiler’s floating-point lowering
of variable integer division. The CLI stages bytes in the output parent directory and
publishes a complete file with an exclusive POSIX hard link. It refuses
to replace an existing path. Use a filesystem that supports hard links.

## Implementation and metering

CUDA measures the legal suffix depth, sorts exact row positions in shared
256-entry tiles, and merges tiles by binary-search ranks. Position breaks
ties in the sort. A separate CUDA kernel compares exact keys and counts
runs, so equal keys share one count regardless of position. The device
reuses three index-sized buffers from one order to the next. The host
passes through CUDA's exact run heads and counts, mapping positions back
to original IDs for serialization.

Standard error reports per-order events, reduced cells, and wall time in
microseconds for sort, count, download, and serialization. It also reports
input, context setup and upload, publication, and process wall time.
Explicit peak device allocation is the sum of all live CUDA buffers
(5 bytes per row plus 12 bytes per row rounded up to a 256-row tile). The
separately reported tile shared memory is per block. Driver/context memory
and allocator bookkeeping are outside the explicit buffer count. The sort
and reduction use local kernels and have no external allocator or sort
scratch.

The finite qualification compares all stream bytes against an independent
Rust map over chronological suffixes. It covers empty output, a partial
final tile, exact order-64 keys that differ while sharing a tail, reset and
mask eligibility, duplicate counts, numeric ordering of high IDs, and the
131,072-row bound. Six malformed inputs and an existing destination exercise
CLI failures. The audit rejects sample floating-point conversions,
reciprocal, arithmetic, and matrix opcodes. These fixtures use synthetic
IDs.
