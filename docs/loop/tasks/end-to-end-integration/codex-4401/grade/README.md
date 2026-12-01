# [codex] Finality tape grader

The grader checks the pinned fit, held-wording and archived 4398 guard truth. Each of the 15 ordinary and stock-device tape pairs must agree in original IDs, response bytes, stop, source intervention, vocabulary proposal and every carry and shift boundary. It requires all 64 registered cases in each tape, both members of each finality pair, and one full pair per registered factorial cell. The supplied opening must match the original source address, and the stock opening proposal and prefix state must match the corresponding unassisted case. Every comparison must pass before the grader writes results.

The summary separates exact replies through natural EOS, complete exact pairs, opening matches, requested stop versus any valid continuation, and the exact requested successor conditional on the opening matching. Synthetic strata include both instructions, both colors, both factual assignments and their combinations. A complete factual assignment switch requires both instruction variants to be exact under both color assignments. The guard is scored by its archival domain, including the 32 previously opened SQuAD TRAIN replies under `squad_train`. The per-reply tape preserves the actual and expected IDs and the index and IDs at the first mismatch.

The supplemental paired-action count requires both openings to match before classifying whether the short arm stopped and the long arm continued. It reports both the any-valid-token and exact-successor criteria.

```sh
set -eu
runs=/mnt/plexpool/uor-r4-corpus/runs
root="$runs/codex-4401-finality.wEwkT8oD"
(cd "$root/grade-source" && sha256sum -c "$root/grade-source.sha256")
"$root/grade-target/release/v4-finality-grade" \
  "$root/panel-v2/truth-fit.jsonl" "$root/panel-v2/truth-dev.jsonl" \
  "$runs/codex-4398-fit.WLhbTp7V/panel/truth.jsonl" \
  "$ORDINARY" "$PHYSICAL" "$GRADE"
jq -es -f "$root/paired-actions.jq" "$GRADE/replies.jsonl" > "$GRADE/paired-actions.json"
```
