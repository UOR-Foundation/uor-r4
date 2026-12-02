# NCQ-001S.12 | Native training path versus explicit source-address contrast

**Status:** isolated owner Mac CPU research, unchanged original frozen NCQ model. Native Rust diagnostic completed on original 32 paired SQuAD question histories (64 sides). Checkpoint SHA-256: `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`. Original Codex-4403 projection/truth hashes and all 128 complete prefix SHA-256 receipts were verified in NCQ-001S.10. This is historically exposed diagnostic data, NOT prospective generalization. No model fitting, training run, optimizer, runtime modification, checkpoint rewrite, GPU experiment, or PR.

## Native source learning-path trace

1. **Supervision:** `ButterflyV4Model`'s existing sequence backward in `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs` uses supervised *next-token IDs* and `loss_and_grad_64` on coarse/fine hierarchical lexical scores. It does not receive a labeled original source-address target. The copy-pointer votes mix into these lexical scores, so token errors can influence the source read, but only **indirectly**. Source-distinct supervision should not be conflated with copy-token agreement.
2. **Top-K and sparse support:** native `kv_forward` scores each visible original source key, takes `KV_TOP_K=8`, computes exact integer sparsemax, and stores the selected positions and positive-support count. The native `kv_backward_step` computes `dq` and selected-key `dc` through `cache.picked[..cache.support]`; it does not make a direct score/key-gradient contribution for a target address missing from this active slice. A zero-weight top-eight entry is likewise outside the active derivative loop. The copy-gradient branch depends on whether the causal advancing cursor is active; at the measured final prompt boundaries the cursor was inactive on all 64 sides.
3. **Important limit:** this is **step-local backward connectivity**, not proof that a labeled occurrence can never influence the model. Earlier training steps, other selected entries and shared parameters can provide indirect gradients. This experiment does not compute the actual numerical lexical loss gradient for each original training step and does not claim an actual end-to-end source-address optimizer was run.

## Frozen native experiment and explicit oracle comparison

Implementation: `crates/uor-r4-native-vector/examples/ncq001s_gradroute.rs`. The frozen native `ButterflyV4Prepared::step_greedy` replays each original paired conversation, clones its shared causal prefix and verifies exact parity of recomputed all-entry integer `kv_score`, native top-eight selection, score ordering and `kv_sparsemax` weights at the final question boundary. Gold original address is used **only after** replay. The diagnostic measures whether that correct address is in the native top eight and the **actual active sparse score-gradient slice**.

As a strictly offline **address-informed counterfactual**, identify the highest-scoring distractor `k_r`, and define a fixed integer source-contrast margin loss `L=max(0,1024+s_r-s_g)` from the frozen score logits. The analytic smooth dot-product direction with respect to the query is `k_g-k_r`, since the score is proportional to `q·k`. Apply a **single fixed** coordinate step `q' = q + trunc((k_g-k_r)/32)`, with reverse-direction control `q''=q-trunc((k_g-k_r)/32)`. Recompute *all original key scores and ranks* under both interventions using native `kv_score`; preserve the key set and target identity. The step direction is label-leaking oracle information and does NOT touch the checkpoint's learned query projection. The method is **not** the exact integer derivative of rounded/clipped score (its direction follows the underlying dot product), and it is NOT a trainable production mechanism. The 1/32 step is frozen before evaluating outcomes and is not tuned against historical test labels.

## Full observed results

| Diagnostic | Fit (32 sides) | Historically held (32 sides) | Total |
|---|---:|---:|---:|
| Native gold **outside top-eight** | 32 | 28 | **60/64** |
| Gold inside top-eight but sparse-inactive | 0 | 3 | **3/64** |
| Gold in native **active score-gradient slice** | 0 | 1 | **1/64** |
| Address contrast hinge violation at fixed +1024 | 32 | 31 | **63/64** |
| Nonzero offline source-query direction | 32 | 32 | **64/64** |
| Positive oracle direction improves margin against *frozen* strongest distractor | 32 | 32 | **64/64** |
| Reverse direction worsens that fixed-rival margin | 32 | 32 | **64/64** |
| Single offline direction step improves rank among *all* source keys | 32 | 30 | **62/64** |
| Gold in top-eight after **one oracle direction step** | 1 | 4 | **5/64** |

The native gold median rank was **57.5**; after the **single offline label-informed query step** it was **47.5**. The median gold-minus-strongest-distractor score margin rose from **−76,567** to **−64,601.5**, still deeply negative. Native sparse active support count median was 2 across the 64 final prompt boundaries. Strongest distractor was first-content key step 4 for **61/64**, step 5 for two, and step 19 for one. Original per-case results and three deterministic cohort summaries are stored in `gradroute.jsonl` and `gradroute-summary.jsonl`.

## Interpretation / falsification

**Supported finding:** At these measured final-prompt states, the existing token-head-to-sparse-reader backward mechanism has **no direct score-gradient route into the correct original source occurrence in 63/64 cases** (60 excluded before top-K, three zero-weight selected). In contrast, an explicitly source-indexed oracle defines a nonzero contrast direction in all 64, and moving the untrained diagnostic query in that direction improves ranking for 62/64. This is strong evidence of a **credit-assignment bottleneck**, consistent with the earlier source-key separability and paired-question discrimination findings.

**Not supported:** That the native trained model would improve by changing one gradient operation; that the entire training trajectory lacks all indirect learning signal; that the oracle query step is stable under actual recurrent feedback; that label-free question queries can infer source identity; or that improved source ranking implies better partner language, release or EOS. A single injected oracle step still retrieves gold in top eight for just **5/64**, far from any capability promotion.

**Next:** NCQ-001S.13 should investigate genuinely label-free *question-to-source direction learning* on prospectively source-value-disjoint TRAIN/DEV and separate never-touched TEST data. Compare lawful integer contrastive source objectives against native token-only loss with matched compute, multi-seed fit, train/serve causal parity, ablations and all retained original fact / partner / EOS gates. Before any training, identify whether the current native GPU/CPU backward supplies feasible new source supervision without matrix products, softmax or symbolic role cheats. No tuning on this historical SQuAD evaluation panel.

## Reproduce

```sh
cargo test -q -p uor-r4-native-vector --example ncq001s_gradroute
cargo run -q -p uor-r4-native-vector --example ncq001s_gradroute -- ~/uor-r4-ncq-inputs/001s ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 > /tmp/ncq001s-gradroute.jsonl
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/gradroute-summary.py /tmp/ncq001s-gradroute.jsonl
```
