# Fixed-state selector probe

Post-capture diagnostic on Wick. The [helper](selector_probe.rs) cold-loaded the exact joint D11 from the sealed held dispatch, linked the Wick runtime's existing integer library, and called its actual Reader::select. The [result](selector-probe-result.json) is a separate single-decision receipt.

Case 08895e65669aa8489d2c695e3392984f8975fa95038a8784130a71413c961ad1 was selected as the lexicographically first frozen proceedings horizon-four case. The helper verified artifact, tokenizer, teacher and fit bindings, the original user frame and generated assistant history, the reprojected instruction key, and all 30 preceding trace words, states and canonical source addresses. The third release at output offset 29 read period token 16 at address 43. Its released state has completed count 3 and absent recent tokens, cursor and period. Incoming count 2 and recent IDs [2097, 315] were each rejected by the probe's captured-state check, and the native distance returned no comparison across those phase changes.

| Query at output offset 30 | Selected action | Token ID | Match distance | Votes | Source / period |
|---|---|---:|---:|---:|---|
| Observed instruction | STOP [3, 0, 0] | 1 | 220 | 16 | absent / absent |
| Exact TRAIN announcement / job / 3 key | STOP [3, 0, 0] | 1 | 0 | 16 | absent / absent |
| Exact TRAIN bulletin / job / 4 key | LITERAL [1, 617, 0] | 617 | 0 | 16 | absent / absent |

The original selection also matches the saved decision's candidate, state, and 11 replay words. The observed key sits at L1 220 and 224 from the two substituted keys, respectively. Substituting just the key produces the expected action flip. The independently resolved home declaration starts at source 52 with ID 2537 and closes at period address 58. The counterfactual tests only the first continuation literal. It evaluates no generated fourth span, resulting EOS, fresh generalization, or change to the frozen canonical grades.

The joint artifact SHA-256 is 0cb1cfa3560f20b5b02a4421dbc125bb15701897ed1cacaa9c1e1549e4743cd1. The runtime integer library SHA-256 is a02495605f9e63fbdc022c323160e38e9e01779953c82cce0b54b76a6da0f812. The derived fixture SHA-256 is 2fc621f5fa5b032ff14d13703104d9f969cb2c76eef48dfb5ed5eafb0f8fa9b2. The result SHA-256 is c0f2b35f155c596b4ba9fe8d9e88f479f7ba92988ea1ebaa08046739ce74cee9.

On Wick, stage the [runner](selector-probe-wick.sh), helper, and [TRAIN map](train-key-map.json) in a diagnosis directory. Then call the runner with the experiment root and that diagnosis directory.

```sh
run=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-learned-role-action
probe="$run/diagnosis/selector-probe"
bash "$probe/selector-probe-wick.sh" "$run" "$probe"
```
