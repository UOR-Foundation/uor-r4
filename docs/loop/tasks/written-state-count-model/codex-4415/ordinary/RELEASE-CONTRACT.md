# 4415 ordinary frequency capture and grader

Host-only Rust collector/grader for the twelve already-opened 4413 TRAIN
histories. This stage neither fits nor runs a model during build/test.

## Fixed roster

The collector invokes one exact GO-pinned `uor-chat` binary with literal
role protocol 2, cap 32, and a fresh process for every arm/history:

1. `frozen`
2. `zero`
3. `geometry-441400`
4. `ordered-441400`
5. `geometry-441401`
6. `ordered-441401`
7. `frequency-additive` using `--p4-frequency frequency.bin
   --p4-frequency-mode additive-q32`
8. `frequency-count-first` using the same byte-identical file and
   `--p4-frequency-mode count-first`

The 4414 controls are freshly captured, then compared exactly with the
GO-pinned sealed 4414 cold capture. No control is synthesized or silently
copied into the ordinary result.

## Commands

```text
p4-4415-frequency-ordinary preflight GO GO_SHA FIT FIT_SHA STAGE_MEMBERS_SHA
p4-4415-frequency-ordinary capture   GO GO_SHA FIT FIT_SHA STAGE_MEMBERS_SHA
p4-4415-frequency-ordinary grade     GO GO_SHA FIT FIT_SHA STAGE_MEMBERS_SHA CAPTURE CAPTURE_MEMBERS TRUTH TRUTH_SHA
p4-4415-frequency-ordinary grade-with-device GO GO_SHA FIT FIT_SHA STAGE_MEMBERS_SHA CAPTURE CAPTURE_MEMBERS TRUTH TRUTH_SHA DEVICE_MANIFEST DEVICE_MANIFEST_SHA
```

`capture` opens only the GO-pinned blind messages/prefixes. It never opens
truth. `grade` is a later, separate command and cannot create or modify a
capture. Both commands require a distinct-reviewer FIT bound to the exact GO
and this stage manifest.

The GO schema is `uor-r4.4415-frequency-ordinary-go/1`, scope
`train-12-frequency-two-mode`. It pins artifact, tokenizer, client, blind
input, five equal-byte lexical attachments, the single 584-byte
`UORFQ002` frequency attachment, the fit/device manifests, the archived
4414 capture manifest, output directory, cap, and
`capture_parallelism`/`min_mem_available_kib`.

The GO's `collector` pin must name the canonical TRAIN-v2 executable
`/mnt/plexpool/uor-r4-corpus/runs/private-4415-frequency-train-v2.NKEzFO6f/target/release/uor-p4-frequency-train`
with SHA-256
`5b87549f4b1d7346d72dd6f90bfd9bb6c317bfc31631aa0527225daf9c85ffd0`.
The superseded TRAIN-v1 digest is rejected before any capture.

Parallelism is release-bound to 1 or 2. Two-way launch requires at least
12 GiB `MemAvailable` immediately before every batch; the reading and
bound parallelism are written into every process receipt. Processes share
no messages payload or mutable state, and canonical arm-major/history-major
ordering is preserved.

## Readout contract

Capture schema: `uor-r4.4415-frequency-ordinary-capture/1`.

Grade schema: `uor-r4.4415-frequency-ordinary-grade/1`.

For every arm, the grader reports exact replies through EOS, EOS/cap totals,
complete articles, complete first-error records with expected/observed IDs,
affected edited/original exact pairs, repeated-original errors, invariant
exact pairs, raw edit changes, and per-article/per-direction results.

The device join requires
`uor-r4.4415-frequency-device-replay/1`, exactly 72 authenticated archived
4414 control rows and 24 live frequency rows. It compares every committed
ID, stop, extent, P4 prior field, prior winner token/mass/ties, count mode,
four bank addresses/frequencies, count sum, prior score and additive score.
Outer count-row addresses/carry must be null; count addresses live only in
the nested `frequency` object. Active banks are determined from the exact
current history length and orders `[1,4,202,289]`; active banks may have a
zero count, while inactive banks must be null with zero count.

Only `grade-with-device` can evaluate the preregistered fresh-test trigger:
`min(geometry-441400, geometry-441401) complete_articles >
max(frequency-additive, frequency-count-first) complete_articles`.
`grade` is descriptive, explicitly records GPU parity as not run, and
cannot satisfy that trigger. Even a true trigger does not authorize a launch.

The result exposes authentic per-mode counts and a transparent strict
directional-efficacy boolean (all four affected and four invariant exact
pairs, and affected performance above frozen). It does not auto-launch a
new run. `full_native_parity_qualified` remains false because this bounded
readout does not establish unrecorded historical native fields or a wider
training/serving qualification.

No held input, real-data expansion, model execution, GPU launch, or quality
claim occurs in this stage.
