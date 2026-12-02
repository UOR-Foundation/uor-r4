# Second-period pending-bit controls

The [writer patch](writer.patch) extends the [sealed role-slot writer](../role-slot/README.md) from #4184. Each mode uses the slot-binding opener with its legacy fallback and the same D11 artifact, source-witness gate, stored-row selector, retry policy and terminal policy. The strict packet carries the original prompt, ordinary reply and physical source addresses. The executor uses a constant boolean for each full intervention arm. The evaluator joins intended actions after all raw arms finish.

| Mode | Branch input at the verified second source period |
|---|---|
| `slot-bind` | The native pending-action bit, including a native abstention. |
| `pending-force-true` | True. The inherited branch is `saved_job` for home first and `native_job` for job first. |
| `pending-force-false` | False. The inherited branch schedules the existing terminal attempt immediately. |

In `baseline.passes[].role_handoff.pending_action`, `bit` and `inference` retain the native intake and its spans and abstention status. Each forced arm adds `intervention.forced_bit`. Its `consumption` is null until the existing physical verification accepts the second source period. At that point it records `index` for the following reply slot, `native_bit` for the intake result and `consumed_bit` for the branch input. `opportunity` supplies the physical first and second period addresses and the chosen branch. The inherited `opening`, `reads`, `repeated_period` and `terminal` receipts record later operations. The terminal receipt records the result of the terminal attempt and may carry a token other than EOS. The `slot-bind` trace keeps its original schema.

```bash
for mode in slot-bind pending-force-true pending-force-false; do
    "$WRITER/target/release/direct-retry-writer" "$D11" "$mode" both "$INPUT" > "$mode.json"
done
```

## Historical calibration on Wick

The [build recipe](build-wick.sh) uses the pinned Rust 1.97.1 toolchain and the locked offline release build. The [calibration recipe](calibrate-wick.sh) verifies the predecessor candidate, capture and raw seals. The archived #4184 output, replayed predecessor output and candidate `slot-bind` output were byte-identical on the 512 historical rows.

The [checker](verify-calibration.jq) compared the opening receipts, lane, token IDs and full step records through the second verified period. It checked source addresses against the raw emitted words and the prompt, compared native intake receipts, and checked full pass equality wherever the forced and native bits agreed. Each arm retained 128 native true, 128 native false and 256 native null receipts.

| Arm | Matching prefixes through gate | Branches at gate | Opposite native bit | Consumed native abstention |
|---|---:|---|---:|---:|
| True | 512 / 512 | 256 `native_job`, 256 `saved_job` | 128 | 256 |
| False | 512 / 512 | 512 `terminal` | 128 | 256 |

The historical fixture exercised the initial lane. The reader-runtime suite passed 115 finite tests, including the inherited retry tests and the new test that rejects a counterfeit second-period address before consuming either forced bit. A first setup run exposed a fixture clone error and a jq field-binding error. Its logs and partial historical calibration remain in the Wick writer's `rejected-setup` directory.

The [seal recipe](seal-wick.sh) reconstructs every changed file from the predecessor and patch, verifies the source and calibration digests, and freezes the candidate source and calibration as read-only. The candidate was sealed on 23 November 2026 at 01:32:25 UTC under `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-restate-pending/writer`.

| File | SHA-256 |
|---|---|
| `CANDIDATE.sha256` | `fc0ade99a2ce8d2facaa28bb9d2a82af6b8a839d9a6bce907dd7c5b7bed22896` |
| `source-tree.sha256` | `81fc280b252bcc1eb80cc7b878c0ec75e542c1a61970fbe70702c27effd32780` |
| `calibration/calibration.sha256` | `801955674316fa4a11a857ae735837583a59b56c131e2907e8d1de1fac629ec3` |
| `target/release/direct-retry-writer` | `6b610ecf09b0406017540e0838dc6f06987defe786fd3259591ad03520ecf066` |
