# Matched ordinary captures on Wick

The ordinary comparison uses the pinned protocol-2 integer client, 48-token cap and predecessor take/defer writer. The new adapter keeps the prior capture layout. It holds a study-wide process lock and permits up to four reader workers. Each row records raw integer paths, elapsed/user/system time and peak RSS. Four rows per lane and every historical row compare traced and plain serving. Historical rows never receive a sidecar.

Both isolated arms receive only role and pending on the wire. The baseline is the measured nine-fold predecessor ACT05. The candidate derives from the same fold and must match the baseline artifact's size. The fresh supplied arm uses that writer with all three fields supplied. The scope-swap arm exchanges the affirmed and excluded byte spans. Both arms use the same referenced span, first role, ending and prompt hash. The correct and swapped controls share identical fold-8 bytes.

## Recorded ordinary dispatch

The following paths identify the completed Wick run. The plan TSVs and the sealed capture, grade and audit files are historical inputs. The checks below only read them. For an independent re-execution into a new ZFS directory, use the [offline client reproduction](../RESTORE.md). It covers all folds, both colon-free panels and the 16 unassisted historical cases. The [physical reproduction](../evidence/physical/README.md) checks the full ordinary trace corpus.

| Phase | Recorded plan or input under the study root | Recorded result |
|---|---|---|
| Stock parent, 256 new conversations | `stock-plan.tsv`, `panel-design-v1` | `capture-stock-v1`, then stock-bound `panel-v2` |
| Correct and swapped scope | `controls-plan.tsv` | `capture-controls-v1`, `grade-controls-v1` |
| Isolated baseline | `baseline-plan.tsv`, nine original folds | `capture-baseline-v1`, `grade-baseline-v1` |
| Isolated candidate | `candidate-plan.tsv`, nine equal-byte folds under `models` | `capture-candidate-v1`, `grade-candidate-v1` |
| Paired ordinary scoring | Both sealed per-case grades | `ordinary-comparison-v1`, `ordinary-visible-v1` |
| Trace identity across both artifacts | Both sealed captures | `ordinary-identity-v1` |

```sh
set -eu
r=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
for arm in controls baseline candidate; do
    (cd "$r/capture-$arm-v1" && sha256sum --quiet --strict -c SHA256SUMS)
    (cd "$r/grade-$arm-v1" && sha256sum --quiet --strict -c SHA256SUMS)
done
for receipt in ordinary-comparison-v1 ordinary-identity-v1 ordinary-visible-v1; do
    (cd "$r/$receipt" && sha256sum --quiet --strict -c SHA256SUMS)
done
```

The capture adapter validates model, tokenizer, source-panel and plan identities. The per-case wire file supplies only role and ending for the baseline and candidate. Each grade distinguishes exact original fact addresses, explicit DEFER, stock fallback, cap and EOS. The paired comparison joins first-attempt and returned results by the same frozen case ID. The full trace comparison removes the changed outer artifact hash from the two JSON records and expects every remaining field to agree. [Capture](capture-wick.sh) · [Grader](grade-wick.sh) · [Paired comparison](compare-wick.sh) · [Identity check](identity-wick.sh) · [Measured results](MEASURED.md)
