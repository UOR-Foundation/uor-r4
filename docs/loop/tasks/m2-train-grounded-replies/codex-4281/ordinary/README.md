# Matched ordinary captures on Wick

The ordinary comparison uses the pinned protocol-2 integer client, 48-token cap and predecessor take/defer writer. The new adapter keeps the prior capture layout. It holds a study-wide process lock and permits up to four reader workers. Each row records raw integer paths, elapsed/user/system time and peak RSS. Four rows per lane and every historical row compare traced and plain serving. Historical rows never receive a sidecar.

Both isolated arms receive only role and pending on the wire. The baseline is the measured nine-fold predecessor ACT05. The candidate derives from the same fold and must match the baseline artifact's size. The fresh supplied arm uses that writer with all three fields supplied. The scope-swap arm exchanges the certain affirmed and excluded byte spans with the referenced span, role, pending and prompt hash held fixed. The correct and swapped controls share identical fold-8 bytes.

## Dispatch sequence after review

Set the following variables on Wick. The recipe was staged at `panel-methods-v2` under the study root.

```bash
R=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
R0=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
P="$R/panel-methods-v2/docs/loop/tasks/m2-train-grounded-replies/codex-4281"
source "$R0/panel-input/predecessor-paths.sh"
baseline="$R0/fit-physical-v1/models"
ordinary="$R0/clients/v4/uor-chat"
panel="$R/panel-v2"
```

Capture the stock parent before binding state files. The stock client is the same signed normal-saved-reader entry used to bind the predecessor.

```bash
printf 'stock\tfresh\t%s\n' "$stock_model" > "$R/stock-plan.tsv"
"$P/ordinary/capture-wick.sh" "$client" "$R/panel-design-v1" "$R/stock-plan.tsv" "$R/capture-stock-v1"
"$P/panel/bind-stock-wick.sh" "$R/capture-stock-v1" "$panel"
```

Capture on the bound inputs. Use an exact sealed candidate model directory below the study root.

```bash
for cohort in dev natural fresh regress; do
    printf 'baseline\t%s\t%s\n' "$cohort" "$baseline"
done > "$R/baseline-plan.tsv"
printf 'correct\tfresh\t%s\nscope-swap\tfresh\t%s\n' "$baseline" "$baseline" > "$R/controls-plan.tsv"
"$P/ordinary/capture-wick.sh" "$ordinary" "$panel" "$R/baseline-plan.tsv" "$R/capture-baseline-v1"
"$P/ordinary/capture-wick.sh" "$ordinary" "$panel" "$R/controls-plan.tsv" "$R/capture-controls-v1"

for cohort in dev natural fresh regress; do
    printf 'candidate\t%s\t%s\n' "$cohort" "$candidate_models"
done > "$R/candidate-plan.tsv"
"$P/ordinary/capture-wick.sh" "$ordinary" "$panel" "$R/candidate-plan.tsv" "$R/capture-candidate-v1"
```

Grade the sealed raw lanes with the bound references. The grader verifies original addresses against the returned integer read cursor, first and returned token IDs including EOS, actual first-turn history and stock payload. Each first wrong step has a one-based position, expected and actual ID, pieces, and a reason. The summary counts explicit zero-output DEFER against stock fallback, false TAKE, caps, retries and strictly addressed polarity pairs, fresh clause-order pairs and quartets. Scope-swap rows retain both their original-ground and intervened scores.

```bash
for arm in baseline controls candidate; do
    "$P/ordinary/grade-wick.sh" "$panel" "$R/capture-$arm-v1" "$R/grade-$arm-v1"
done
```

The crossover checks complete identical ordered case sets. It reports paired gains and losses for addressed scope, exact replies, false admissions and retries. It retains first-error changes by case before and after retry, with aggregate pair, quartet and wording-family effects.

```bash
P="$R/panel-methods-v3/docs/loop/tasks/m2-train-grounded-replies/codex-4281"
"$P/ordinary/compare-wick.sh" "$R/grade-baseline-v1" "$R/grade-candidate-v1" "$R/ordinary-comparison-v1"
```

After a complete capture, `identity-wick.sh` verifies the raw records with only the outer artifact SHA-256 removed from each. `visible.jq` reads a graded JSON array and reports EOS pairs by visible result, with exact stock fallback included. The actual supplied and isolated executions used `panel-methods-v2` and `panel-methods-v3` respectively. The raw identity and visible analyses are staged at `ordinary-audit-v1-method`.

```bash
A="$R/ordinary-audit-v1-method"
"$A/identity-wick.sh" "$R/capture-baseline-v1" "$R/capture-candidate-v1" "$R/ordinary-identity-v1"
jq -e -f "$A/visible.jq" "$R/grade-candidate-v1/candidate/fresh.json"
```
