# One fallback on a verified terminal-action mismatch

Run `direct-retry-writer ARTIFACT MODE both BLIND.json` on Wick. The six primary modes preserve the same artifact, 48-emission ceiling per attempt, routing, physical copy, instruction checker, and first-pass home-period and exhausted-lookup policies.

| Mode | Live fault | Additional mismatch reason |
| --- | --- | --- |
| `terminal-check` | Clean | Observe only |
| `terminal-swap-check` | First attempt | Observe only |
| `mismatch-persistent-observe` | Every reached attempt | Observe only |
| `mismatch-clean` | Clean | Enabled |
| `mismatch-transient` | First attempt | Enabled |
| `mismatch-persistent` | Every reached attempt | Enabled |

The four new modes run the existing checker on each attempt that reaches a physical terminal decision. The checker rereads the original prompt, identifies the selected row, and checks the complete executed suffix through EOS. The policy admits an additional reason when the actual decoder exited on EOS and the checker reported a complete mismatch. The persistent intervention arms the predecessor’s one-shot action inversion separately on each attempt. The fallback locates its own physical home or repeated-job boundary before changing its live terminal destination.

Each new-mode pass includes `mismatch_retry`, even when no terminal opportunity could be checked. The receipt records the attempt number, policy setting, checker status, verified mismatch, unresolved and exhausted predicates, active causes, budget availability and retry decision. The inherited `exhaustion_retry` describes the earlier two-cause policy in isolation. `mismatch_retry.retry` and `discarded` reflect the combined decision. On the second attempt, causes and checker status are retained with the reply, while the two-attempt bound prevents another retry.

The finite packet contains four matched stop/continue pairs. It crosses whether another job sentence was owed and whether the verified period gate ran. Both untouched baselines reproduced the predecessor executables and archived records. All eight transient first passes produced a complete alternate reply. With mismatch retry enabled, all eight recovered the original exact reply on fallback. With the persistent fault enabled, both attempts produced the complete alternate on all eight. All eight returned fallbacks were checked and marked mismatch. Four fallback traces additionally retained unresolved misses. The independent `exhaust-wrong` predecessor supplied a matching full fallback for the four rows on which it retried, after removal of only the added observation and policy metadata.

Two additional finite controls exercise the inherited causes. `mismatch-cap21` supplies a genuine 21-emission budget on both attempts, and `mismatch-exhaust` reuses the earlier live wrong-source fault. Their selects and traces reproduced the predecessor controls after removing new metadata. At budget 21, two incomplete terminal checks reported unverified and did not cause a retry. Four unavailable checks retained their existing unresolved-miss retries, and two complete matches returned normally. The zero-attempt fixture and all eight finite modes replayed exactly.

Place the scripts, jq checks and patch under `$writer/recipe/` and reconstruct on Wick:

```bash
runs=/mnt/plexpool/uor-r4-corpus/runs
writer="$runs/20261124-codex-mismatchretry/writer"
prior="$runs/20261124-codex-actionswap/writer"
bash "$writer/recipe/build-wick.sh" "$writer" "$prior"
bash "$writer/recipe/finite-wick.sh" "$writer" "$prior"
bash "$writer/recipe/seal-wick.sh" "$writer" "$prior"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256)
```

The build passed 137 runtime tests and the native-space contract check. The two-file patch reconstructed against the predecessor’s 23,971-file source inventory. Candidate manifest SHA-256 is `f0d32ad86d0b6c9109adb24a449b52b8128a1526be2fef228a96cf1b1fdcae47`. Executable SHA-256 is `5ce6dae78568824dfad8b01962389d965c55f0b65091bf86899c5bc74441e225`.
