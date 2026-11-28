# Physical Wick CUDA replay of the free tail

This check starts from the post-copy `native.after` integer state captured by the pinned compact replay kernel on the RTX 4090. It verifies the state before and after the last copied original ID and the native next ID against each cold ordinary-client trace. It requires the exact ordinary arm set for all three panels. This includes 289 natural, 48 explicit and 36 previous-pair traces.

On Wick at 18:44:05–18:44:12 UTC on 2026-11-28, all 373/373 ordinary traces matched emitted IDs and stop reason. The 163 distinct row and first-ID combinations comprised 66 physical CUDA rollouts with 4,581 proposed IDs and 97 immediate EOS decisions. Across all ordinary arms, 325 ended at EOS and 48 hit the cap. The preceding synthetic device witness passed 27 transitions. [Physical replay result](result.json), [finite witness](finite.json).

For a distinct row and first committed ID, the replayer starts from the captured carry and shift history. EOS and invalid BOS stop immediately. Any content ID is fed back into the frozen checkpoint on CUDA, then the kernel consumes its own native proposals until EOS, invalid BOS or the ordinary 128-content-ID cap. Replay compares the entire sequence of emitted IDs and stop reason for every trace sharing that row and first action. It never reads future reference IDs or refits the release head. The release gate and feature/action comparison are checked upstream. This instrument verifies subsequent free decode conditional on the recorded first action.

The build uses the already verified #4360 compact Rust driver and the matching Rust 1.97.1 dependency cache. The private generated copy adds state deserialization and gives the historical entry point a private name. CUDA uses the original pinned `probe-final.sm89.cubin` without recompilation.

```bash
r=/mnt/plexpool/uor-r4-corpus/runs
coord="$r/20261128-codex-4376-actions.MKjkci3O"
tail=docs/loop/tasks/end-to-end-integration/codex-4376/tail
new_build="$coord/tail-build-fresh"
"$tail/build-wick.sh" "$new_build"
runner="$new_build/replay"
runner_pin=$(sha256sum "$runner" | cut -d' ' -f1)
"$tail/run-wick.sh" "$runner" "$runner_pin" "$coord" "$served" "$served_manifest_pin" "$coord/tail-rollout-fresh"
```

Before dispatch, `run-wick.sh` verifies the model, device capture, served packet, case manifests and prior CUDA snapshots. It runs the raw input/state matcher without opening CUDA. The physical replay then uses the shared Wick GPU lock and records the device, timestamps, full per-arm comparisons and the aggregate. A direct invocation with `--check` performs only input checks. Model and cubin parameters are accepted by that mode for CLI symmetry and are not opened.

The sealed Wick run is `$coord/tail-rollout-v1`. Its nine listed members verified against `members.sha256` with SHA-256 `9112103ffce0a95f0bde4b62f9035c4707db66b18245d36ae937d8d450ce7e40`. The raw 373-row `replay.jsonl` hash is `4ffaf6e7e0e62ec86aab62b3a2317a074d8c68e5c7390a58e31ef2903684cde3`.
