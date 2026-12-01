# Grade designated partner credit

This host-only grader checks two new cold rank arms against independent 4383 stock-score outputs and recomputes all three historical 4384 rank arms against the pinned 4383 predictions. Grading uses the frozen 4383 TRAIN question and answer addresses. Keep the rank and prediction exports, fit steps, and pair-level grades private. The outputs include one comparison row per pair in `pair-transitions.jsonl`.

```sh
unit=docs/loop/tasks/end-to-end-integration/codex-4385
export CARGO_TARGET_DIR="$PWD/local/codex/4385-score-target"
cargo build --release --locked --offline --manifest-path "$unit/score/Cargo.toml"
cargo test --locked --offline --manifest-path "$unit/../codex-4384/score/Cargo.toml"
umask 077
"$CARGO_TARGET_DIR/release/paired-source-credit-grade" \
  "$verified_4383_packet" "$historical_4384_ranks" \
  "$new_fit_packet" "$sealed_member_manifest_sha256" "$fresh_output"
```

The new evidence directory supplies these names under its sealed `packet.sha256` member manifest.

| Member | Required evidence |
|---|---|
| `fit.json` | Original designated-fit manifest produced on the physical device |
| `fit-steps.jsonl` | Device/reference parity trace for both passes in original execution order |
| `schedule.jsonl` | Byte-identical copy of the sealed original `fit-schedule.jsonl` |
| `ranks.jsonl` | Concatenated cold rank tapes with the original `aligned` and `exchanged` names |
| `predictions.jsonl` | Concatenated independent stock score outputs with the original arm names |

The grader requires a verified historical packet and a verified physical run receipt from the release workflow. The CLI verifies its input member hashes and binds the new trace to the fit manifest, identical schedule and initial head, every intermediate gate digest, both pass boundaries, and the final per-arm head digests. It checks each designated target and rival's role, original coordinate, ID, causal position and one-based ordinal in the actual prompt, including the exchanged training labels. The cold rank join independently recomputes every full-field winner with the latest-position tie rule.

The summary maps the historical `aligned` and `exchanged` names to stock strongest-wrong credit. The new `partner_aligned` and `partner_exchanged` names identify designated credit. The five-arm grade includes recoveries, losses and remainders by pair scope. The integer interaction reports the difference between the two policy effects under aligned and exchanged labels. Each effect is recoveries minus losses at the same eligible pairs. The archived per-pair rows retain the native source ranks, strict switches and third-site competitions for every arm. Unscheduled questions on the reused passages are still TRAIN.
