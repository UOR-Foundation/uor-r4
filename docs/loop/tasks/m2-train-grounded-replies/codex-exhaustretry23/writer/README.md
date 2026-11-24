# One selective fallback after exhausted lookup

Run `direct-retry-writer ARTIFACT MODE both BLIND.json`. All modes verify the ordinary reply by generating up to 48 tokens. The independent diagnostic budget controls the actual generation loop on both first and fallback attempts.

| Mode | Diagnostic budget | Post-period intervention | Retry reasons |
| --- | ---: | --- | --- |
| `period-gated` | 48 | Clean | Unresolved miss |
| `exhaust-clean` | 48 | Clean | Unresolved miss or exhausted lookup |
| `suffix-wrong-gated` | 48 | Original job value at next emission | Unresolved miss |
| `exhaust-wrong` | 48 | Original job value at next emission | Unresolved miss or exhausted lookup |
| `cap21-gated` | 21 | Clean | Unresolved miss |
| `cap21-exhaust` | 21 | Clean | Unresolved miss or exhausted lookup |

The decoder records its termination where the branch executes. Emitting EOS sets `Eos` before the loop exits. A lookup with no remaining proposal records both `Exhausted` and the original decision witness. Reaching the loop budget leaves the disposition `Cap`. EOS at the budget’s last slot keeps its EOS disposition. In the extra arms, the first attempt qualifies for a fallback when its recorded disposition is exhausted and the witness points to the first unemitted decision. The pre-existing unresolved-event check runs independently. The normal two-attempt loop retains its second attempt even if that lookup also exhausts.

Only the first pass of an extra arm adds `exhaustion_retry`. Its receipt gives the real stop disposition, budget, lookup witness index, unresolved-miss and exhausted-lookup predicates, retry decision, and reason. Generation, miss accounting, verified period and physical-source records remain comparable across each pair. The baseline’s returned reply and steps belong to its retained attempt.

Ten finite predecessor conversations cover six eligible wrong-source emissions and four unaffected rows. All six perturbed first attempts exhausted before EOS. The extra reason recovered six exact replies, each with an entire fallback trace identical to the sealed predecessor’s independent `suffix-wrong-native` execution. The ordinary 48-step clean pair agreed on all ten records after removing the audit object. At a budget of 21, seven first attempts genuinely capped. Six had no unresolved misses and returned without retry. One had an earlier unresolved miss in both policies, and its fallback also capped at 21. Three other rows emitted EOS. All six modes replayed byte for byte. The two clean/wrong standard configurations reproduced their previous executables and historical records.

The runtime fixture also exercises two consecutive genuinely exhausted lookups, retaining the second without another retry, and a 21-token run that physically emits EOS on its last available step.

Place the three shell scripts, jq check and patch under `$writer/recipe/` on Wick. Reconstruct the source and replay the finite cases:

```bash
runs=/mnt/plexpool/uor-r4-corpus/runs
writer="$runs/20261123-codex-exhaustretry/writer"
prior="$runs/20261123-codex-posthomesource/writer"
bash "$writer/recipe/build-wick.sh" "$writer" "$prior"
bash "$writer/recipe/finite-wick.sh" "$writer" "$prior"
bash "$writer/recipe/seal-wick.sh" "$writer" "$prior"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256)
```

The release build passed 136 runtime tests and the native-space contract check. The three-file patch reconstructed the changed sources against all 23,971 inventoried files. Candidate manifest SHA-256 is `031e1322f41465d398d47aa4d0991d58f852149ce44cecabfe8c60f6ee336b56`. Executable SHA-256 is `2412704856a00634ffd9122bf1dafba3ff1a41ba19a51b562fe9c3d92955e391`.
