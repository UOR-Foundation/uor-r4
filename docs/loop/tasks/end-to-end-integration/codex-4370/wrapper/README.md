# Pair 89 maximum-length capacity wrapper

Use `build.sh REPO NEW_STAGE` to materialize a private build tree. It extracts the original driver, #4364 patch, #4369 build and guarded launch, and their Rust dependencies from commit `13b5fb4e6ccfbe9eb3df8d74840433969d41dfd7`. The #4370 wrapper supplies the executable entry, source receipt parser, and readout. The generated Cargo manifest and lock retain the pinned dependencies.

In a fresh checkout, fetch the pinned source object before running the build script.

```sh
git fetch origin 13b5fb4e6ccfbe9eb3df8d74840433969d41dfd7
git cat-file -e '13b5fb4e6ccfbe9eb3df8d74840433969d41dfd7^{commit}'
```

If the new remote no longer serves the object after branch cleanup, recover it from the read-only historical PR with `git fetch https://github.com/UOR-Foundation/uor-r4.git refs/pull/4369/head` and verify the same pinned commit.

On the Linux staging host, build with the independently checked #4364 strongest-rival cubin.

```sh
UOR_PRIOR_OPENING_CUBIN=/absolute/path/to/legacy.sm89.cubin \
  cargo build --locked --release --features cuda \
  --manifest-path docs/loop/tasks/end-to-end-integration/codex-4370/wrapper/Cargo.toml
```

The host check reads and validates the exact receipt and unpacked tapes without touching CUDA.

```sh
paired-human-capacity --check-input receipt.json tokens.u16le mask.u8

CUDA_DISABLE_PTX_JIT=1 paired-human-capacity \
  base.uorbfy03 paired.sm89.cubin receipt.json tokens.u16le mask.u8
```

The physical entry requires an RTX 4090 SM89 with the driver kernel-timeout attribute clear. It stages one legacy strongest-rival launch and one guarded zero-gain launch on the same engine and checkpoint. It compares all 22,261,760 activation workspace words, including the derivative region, and all 15,130,880 gradient words. The independent writer launch checks greedy tokens and target masses at all 60 supervised positions. At both openings it compares the saved physical prehead with ordinary native hidden words, then lets the guarded kernel independently authenticate the two native head scores. Carry and shift history are compared across the full causal tape. The report includes the two accepted visit records and the complete strongest-rival trace.

The wrapper drops the guarded gradient without applying AdamW. It checks original weights, Adam moments and the zero committed gradient before emitting `uor-paired-human-capacity/1` with `verdict=PASS` on stdout. Stderr holds numeric status receipts. Wall times surround the driver operations and synchronous readbacks. Memory values are physical context free/total samples at the named points, including while staged gradients are live.
