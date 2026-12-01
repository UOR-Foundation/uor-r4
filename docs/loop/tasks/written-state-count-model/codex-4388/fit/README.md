# Physical V4 exposure-matched suffix fit

Run on Linux with GNU coreutils, Bash, jq, `/usr/bin/time`, flock and an
externally leased SM89 device. The current portable build target is Ubuntu
24.04 with CUDA 12.8.1. Build ahead of time with nvcc and audit the four GPU
binaries' SASS. The build can run with the devices hidden.

```sh
fit/run.sh build NEW_BUILD
fit/run.sh preflight INPUTS TAPE TOKENIZER OUT BUILD BUILD_SHA -
fit/run.sh finite BUILD BUILD_SHA NEW_FINITE_OUT
fit/run.sh preflight INPUTS TAPE TOKENIZER OUT BUILD BUILD_SHA NEW_FINITE_OUT/finite
fit/run.sh full INPUTS TAPE TOKENIZER OUT BUILD BUILD_SHA NEW_FINITE_OUT/finite GO GO_SHA
```

- `INPUTS` contains the authenticated 4387 `COMPLETE.json`, `shards.tsv`
  and all 1,920 shard payloads. `TAPE` is the original 4387 `tape.json`.
  Use the exact tokenizer from the same V4 deployed asset accounting.
- `BUILD_SHA` is the SHA-256 of `BUILD/binaries.sha256`. Keep the source
  tree layout with the build. The driver checks the binaries, SASS receipts
  and source before use, including the integer reader and a separate
  packing verifier.
- The external controller keeps physical GPU ownership for the entire run.
  Set `CUDA_VISIBLE_DEVICES` to the leased UUID. A visible index of `0`
  also works on a node whose `nvidia-smi` reports just that UUID. Set
  `UOR_FIT_LEASE_FILE` and `UOR_FIT_LEASE_SHA256` to a pinned receipt
  with the four lines `lease_status=ACTIVE`, `host=<hostname -s>`,
  `gpu_uuid=<GPU-...>` and `expires_epoch=<UTC epoch seconds>`.
  The driver checks device identity, compute capability and CUDA occupancy
  before starting a finite or full fit. It checks expiry before each
  device step. The controller watches and renews the lease during a long
  operation.
- The final preflight prints `fit_binding_sha256=...` covering the exact
  host, output root, input identities, finite seal and executable set.
  After the independent FIT, the top-session GO contains
  `fit_command=APPROVED`, that complete `fit_binding_sha256=...` line,
  and `lease_sha256=<lease SHA-256>`. Supply the pinned GO SHA-256.
  Exercise wrong binding refusal with a deliberately unequal binding
  field and its correctly recomputed GO digest before starting full work.
- Use the same validated finite receipt and output root for a retry.
  Generate a new GO if the lease receipt changes. Closed shard stages are
  rehashed and their identity and all nine mass rows are rechecked before
  reuse. Interrupted attempts remain separate for diagnosis. If interrupted
  during merge or final verification, retain the partial attempt and rerun
  the merge after verifying scratch capacity.

The finite run checks exact candidate cells against the independent 4380
reference. It uses both disjoint and 64-row masked continuation splits,
reverses the order of continuation files, compares default packing to the
independent finite packer, and compares host and SM89 reads. It refuses a
truncated global cell and wrong candidate inventory. A separate host
fixture exercises the exact production row exchange and independent rank
controls.

The full run derives per-shard opportunities from the authenticated
inventory and reconciles the global sum against the separate 4387 exposure
report. Physical aggregation reduces candidate votes before winner
selection. The verifier scans the global tape independently for mass and
rank. The production UORESC01 decoder and the independent CUDA reader load
the same output table and match three integer traces at cap 32. A complete
result is the `OUT/fit` directory with `OUT/COMPLETE` equal to
`OUT/fit/SEALED`. The deployable files are `table.bin`, `tokenizer.json`
and `manifest.json`. They total 20,661,285 bytes. The default table costs
eight bytes less with the same tokenizer and manifest layout. Raw candidate
cells, shard seals, asset hashes and rank/cold evidence stay with private
custody.

For independent readback of an intact copied fit directory, run from
`OUT/fit` and compare against the handoff's pinned seal SHA-256.

```sh
cmp SEALED ../COMPLETE
printf '%s  members.sha256\n' "$(cat SEALED)" | sha256sum --strict -c -
sha256sum --strict -c members.sha256
```

On the verified raw Wick copy, `fit/summarize-shard-times.sh VERIFIED_FIT_ROOT`
sums the shard executable's diagnostic timings in microseconds. It requires
all 1,920 shard logs and all 17,280 depth rows to agree with the sealed work
list. These are sums of instrumented intervals. They include the operator's
allocation, copies, synchronizations and file work where those actions fall
within each named interval.

The first full physical merge and its independent audits completed before
publication stopped on a relative tokenizer path. The recorded attempt and
its exit status are retained. The task-specific `finalize-recovery.sh`
authenticates those exact retained outputs, reruns the host mass and rank
audits during preflight, and binds the separate finalize authorization.
After that authorization it stages the retained bytes by hardlink, loads
the pinned tokenizer by absolute path, and runs the three cold comparisons
before publication. It does no shard aggregation or global merge.
