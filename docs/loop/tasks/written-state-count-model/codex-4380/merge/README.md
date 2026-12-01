# Cross-shard count merge

Build `merge.cu` on Wick with AOT nvcc for `sm_89`. The unit's
[build script](../build-wick.sh) builds the production command. Run under the
shared Wick GPU lease with PTX JIT disabled.

```sh
merge MAX_TABLE_BYTES OUTPUT.bin SHARDS.list [GLOBAL.cells]
```

The list contains one regular file path per line. Paths relative to the
working directory are supported. Each shard consists of strictly increasing
rows in numeric order by order, full chronological suffix, and successor ID.
Each record contains one u8 for the order, that many u16 suffix IDs, one u16
successor ID, and one positive u64 count. All multibyte fields are
little-endian. The caller checks the input manifest and verifies that the list
covers the expected shard assignment; this command rejects missing files,
duplicate file identities, malformed rows, zero counts, and u64 reduction
overflow. Shards can be empty. Both output paths must be new; the optional raw
global output must be on the same filesystem as the artifact.

A heap merges at most 128 open shard streams at once. Up to 4,096 shard files
take at most two merge levels. The first level writes candidate counts,
including all successors. The final level reduces all candidate counts and
elects each complete suffix's highest-support successor, breaking ties by
lower original successor ID. Both integer operations run on the GPU and
there is no host fallback. Global candidate groups fit in one reduction
batch because each open stream contributes at most one record per candidate.
Suffixes can cross reduction batches. Election waits for the complete suffix
and its separate batch can extend to accommodate the full u16 successor
alphabet.

The host ranks only the final GPU winners for byte retention. Each tier keeps
at most the number of rows that tier could fit if it received all bytes
after the header. This upper bound permits the same equal shares,
longest-order redistribution, ranking and exact key order as the finite
4379 packer. Host memory is bounded by these tier heaps, the fixed I/O and
batch buffers, and the shard path list. The final artifact stages beside the
requested output and is published only after all parsing, device operations
and packing complete. The optional raw output is for finite differential
checks and adds a full global candidate stream to working storage.

The stderr metrics distinguish source rows, intermediate rows streamed,
global cells, suffix winners, retained rows, artifact bytes, written
intermediate and optional global bytes, reduction/election batches, device
allocation bytes, physically reported GPU memory before and after fixed
allocations, and elapsed wall/device-transfer time. Device time measures
host-observed copies and dispatch through synchronization. It excludes CUDA
context initialization, external manifest verification, and host pack work.

## Additional finite stress cases

Compile `finite.rs` with `rustc --edition=2021 -O -D warnings` and run in a
new scratch directory under the same Wick GPU lease, passing the absolute
paths of `merge`, the 4379 Rust `exact-suffix-count` tool, and the 4379 AOT
CUDA `replay` reader. The harness generates all fixture inputs in that
directory. It compares the complete globally reduced candidate stream and
all packed bytes at four budgets and three decompositions, including a
130-file input. It checks a globally winning ID that lost in each populated
shard, a two-step cold trace through EOS in both readers, a suffix spanning
a reduction boundary with all 65,536 successors, and invalid input and
overflow refusals.
