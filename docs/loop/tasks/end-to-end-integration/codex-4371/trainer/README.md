# Matched human-source weight fits

`build.sh REPO NEW_STAGE` materializes the pinned #4369 integer CUDA driver, staged update and dependencies. It reuses the #4370 full-row witness with the current pair's source indices and groups. The local delta binds the staged optimizer transition to the launch's validated epoch. Compile the generated trainer manifest on the Linux staging host.

In a fresh checkout, fetch the two pinned source objects before materializing the trainer. Its inputs are pinned Git objects that can be absent from a checkout of this PR alone. Run the following from the checkout root. Set `NEW_STAGE` to a new, absolute staging directory. The build script creates it.

```sh
git fetch origin 13b5fb4e6ccfbe9eb3df8d74840433969d41dfd7 b297baf073fb7d02e4ee7a1cbb5101ec5f95ba1f
git cat-file -e '13b5fb4e6ccfbe9eb3df8d74840433969d41dfd7^{commit}'
git cat-file -e 'b297baf073fb7d02e4ee7a1cbb5101ec5f95ba1f^{commit}'
bash docs/loop/tasks/end-to-end-integration/codex-4371/trainer/build.sh "$PWD" "$NEW_STAGE"
cd "$NEW_STAGE"
```

If the new remote no longer serves these objects after branch cleanup, recover them with `git fetch https://github.com/UOR-Foundation/uor-r4.git refs/pull/4369/head refs/pull/4370/head` from the read-only historical repo. Verify both pinned commits before staging.

```sh
UOR_PRIOR_OPENING_CUBIN=/absolute/path/to/legacy.sm89.cubin \
  cargo build --release --locked --features cuda \
  --manifest-path docs/loop/tasks/end-to-end-integration/codex-4371/trainer/Cargo.toml

matched-human-train --check-input INTAKE
CUDA_DISABLE_PTX_JIT=1 matched-human-train zero PARENT PAIRED_CUBIN INTAKE ZERO_RUN_DIR
CUDA_DISABLE_PTX_JIT=1 matched-human-train paired PARENT PAIRED_CUBIN INTAKE PAIRED_RUN_DIR
```

The input directory needs the four pinned files `aggregate.json`, `row-receipts.jsonl`, `tokens.u16le`, and `mask.u8`. The host check validates all row extents, offsets, prior assistant EOS boundaries, first target IDs, receipt digests and masks. The model permutation must agree with every source group before device execution. Candidate order follows the original source-rejoined tape.

One process owns each arm. Each pair runs the prior native strongest-rival backward, physical writer and ordinary native replay, then the guarded paired backward at gain 0 or 1,048,576. The guard checks the row, epoch, scores, visit, exposure, unchanged strongest-rival traces and zero clipping of the reciprocal term. Both arms use the same margin, rival gains, learning rate and optimizer. They compare all forward activation regions used by the unchanged writer. The zero arm, and every inactive paired hinge, also require exact full activation and gradient equality to the prior backward. One AdamW call follows each validated pair. Full readout and grading run separately.

Per-step receipts are immutable. Full snapshots contain `model.uorbfy03`, `adam-m.i32le`, `adam-v.u64le` and `receipt.json` at steps 1, 16, 32, 48, 64, 80 and 89. They become visible only after the files and directory are synced. `LATEST` holds a four-digit snapshot index and updates atomically. A partial step directory remains available for inspection. Reissuing the same command and run directory after a confirmed interruption checks the run identity and contiguous receipt chain. The trainer validates the latest snapshot's exact bytes and replays from it, comparing any previously retained receipts before advancing. The run directory uses an exclusive process lock.

The endpoint may be consumed only from the final on-disk snapshot at `steps/0089/model.uorbfy03` with `endpoint.json`. That receipt is rebuilt from the checked files and records 89 updates, 5,900 supervised labels, 177,717 transitions, final step 3422 and the exact model and moment digests. Private numeric progress goes to stderr. Endpoint JSON goes to stdout.
