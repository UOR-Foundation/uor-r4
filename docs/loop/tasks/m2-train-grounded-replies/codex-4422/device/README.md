# Question-relative span fit

This is the device-side scope of the [question-span order](../ORDER.md). The previous scored 4337 CUDA implementation supplies the fixed optimizer and score replay. The new client supplies causal question-relative addresses for the same native wire. The table comprises 16 banks of 256 signed little-endian i16 coordinates. Every candidate touches one coordinate per bank. Original position pairs are half-open and capped at eight IDs. NoRead is candidate zero, and each subsequent candidate is ordered by its original start and end. Scores are i32 sums, with a tie going to the earliest candidate.

The fit starts both arms at zero, visits the same train rows in the same stored order over 32 epochs, and charges 32 times the eligible row count to each arm. An aligned arm uses its own label. A permuted arm exchanges the labels within reciprocal common-passage pairs in the same coordinate system. Any unmatched rows retain their labels. The trainer requires each target to be an actual candidate in both rows. If a group fails that condition, retain an explicit denominator and exclusion record before freezing the fit roster. The CUDA trainer applies unit signed coordinate updates for the target and strongest wrong candidate, skipping already strict wins, with bounds of ±4096. Both arms train twice from zero for byte-for-byte repeatability of table words and update counts. The zero control runs the same gold-blind device evaluation.

Freeze and authenticate one label-blind fixture before release. Include overlapping or repeated sources, a NoRead case and a tie control where available. Reopen each packaged arm and compare every signed score, immutable candidate address and key, winning span and NoRead score against separate CUDA replay on the same input fixture. The test fails on any mismatch. These checks qualify the instrument. Transfer requires complete ordinary decoded answer bytes and the exact cursor-supplied EOS, an advantage for aligned over permuted training on prospective passages, no loss of either preserved incumbent reply and a separately reported unsupported false-claim count. If the aligned fit cannot transfer or loses either protected reply, stop this approach. If the client selects the correct complete span but fails to deliver the reply, report that as a generation failure. Leave the trained writer and other client state fixed.

Use one RTX 4090 (SM 8.9) under the exact leased UUID, with no competing CUDA process. The CUDA executable and extracted device-image evidence are checked against the original 4337 seals. The host tape validator builds offline from the tracked 4337 source, which accepts an empty exclusion manifest. Allow roughly two minutes for the bounded device workload. The approved lease governs cost. Train and fixture tapes are the only work dispatched by the fit release. Keep held truths outside the release packet. Copy released words, raw scores, both repeats, authorization and elapsed device time back to verified custody before releasing the lease.

## Prepare on Wick

```sh
bash "$UNIT/device/stage.sh" "$STAGE" "$TRACKED_4337_FIT_SOURCE"
bash "$STAGE/prepare.sh" "$FEATURES" "$FEATURES_SHA" "$TRAIN_GOLD" "$TRAIN_GOLD_SHA" \
    "$FIXTURE_FEATURES" "$FIXTURE_SHA" "$STAGE_SHA" "$INPUTS"
```

Use fresh Wick roots named `private-question-span-device.*` and `private-question-span-inputs.*`. The inputs have one roster, one train tape containing both label assignments, score-only tapes, and zero words. The duplicated JSON geometry records satisfy the dormant second-arm slot in the unchanged 4337 host reader. Both outputs use only the geometry slot for tape preparation and replay.

## Release on the reviewed host

```sh
bash "$STAGE/go.sh" "$INPUTS" "$ORDER" "$SHEET" "$GPU_UUID" "$FRESH_OUTPUT" > "$GO"
bash "$STAGE/release.sh" "$GO" "$GO_SHA" "$INDEPENDENT_FIT" "$FIT_SHA"
```

The output basename begins `question-span-fit.`. The reviewer file uses `{"schema":"uor-r4.question-span-fit/1","go_sha256":"…","reviewer":"…","verdict":"FIT"}`. The GPU UUID and reviewed exact paths must be resolvable on the execution host. On a rental, create the proposed GO after moving the prepared packet, and have the non-author review that same proposed scope. This command does not allocate a device, hire a pod or generate a FIT.

## Restore words and compare ordinary inputs

```sh
bash "$STAGE/package.sh" "$RESULTS/aligned.words" "$WORDS_SHA" "$GEOMETRY" "$ATTACHMENT"
bash "$STAGE/parity.sh" "$INPUTS" "$INPUTS_SHA" "$RESULTS" "$RESULTS_SHA" \
    aligned fixture "$REOPENED_FEATURES" "$REOPENED_SHA" "$FRESH_REPORT"
```

Repeat for `permuted` and `zero`, and for the training score-only replay if needed. The bundle binds the immutable geometry resource and the 8192 unchanged weight bytes, then authenticates the entire body. The preserved incumbent runs under its original attachment footprint.
