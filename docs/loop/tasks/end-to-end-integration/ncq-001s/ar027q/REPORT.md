# AR-027q: original native pre-center actor-value readout gradient direction

**Scientific disposition: actual frozen native experiment PASS and independent audit PASS, but pre-center actor-source selectivity is insufficient. NO model promotion.** Original UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e, original ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Original TRAIN article0/2/3 questions under both actor sides, both fact orders and value swaps, total 24 original inputs, with correct next-BPE target and wrong other-actor next-BPE target on the **same frozen model/input** (48 masked original BPTT calls per topology) in ring1 and ring7. No additional training, checkpoint write, source-address teacher, synthetic loss or altered native inference.

## What is actually measured

The native actor-value physical memory tensors are 1024 dimensions, whereas causal query and physical writer-key tensors are 64 dimensions. These MUST NOT be confused. The new research-only native original BPTT diagnostic captures the genuine original native readout derivative dr (1024D), BOTH immutable physical actor-source memory VALUES (1024D), the original native actual query Q64 and two original physical actor-source K64, native source selection and Q15 sparsemax support. It computes the full integer raw sum dot(dr,U_actor0) and dot(dr,U_actor1), and the exact signed round-to-Q15 read dp of each source, *even when an actor source was not positively selected*. These unselected source dp measurements are observational counterfactual probes and were NOT inserted into native backprop, selection, loss or parameter update. Known physical source writer steps are for after-the-fact grading only.

| Original TRAIN pre-center direction across 24 inputs / 12 actor query pairs | Ring1 | Ring7 |
| --- | ---: | ---: |
| Correct-target read dp favors queried actor source | **12/24** | **12/24** |
| Correct-target read dp favors other actor source | 12/24 | 12/24 |
| Wrong-target read dp favors queried actor source | 12/24 | 12/24 |
| Wrong-target target switch reverses actor relative read dp sign | **16/24** | **16/24** |
| Both actor questions obtain reciprocal pre-center actor source dp direction | **4/12** | **4/12** |
| Correct queried actor's source positively selected by original sparsemax | 2/24 | 0/24 |
| Fixed protocol-prefix source positively selected | **24/24** | **24/24** |
| Positive sparsemax support k=1 (no relative source score gradients) | 19/24 | 24/24 |

Original supervised next-BPE loss has target-sensitive 1024D readout-gradient signal (16/24 cases flip actor direction when changing to deliberately wrong target). But the **correct-target source preference is only 12/24**, meaning the original readout derivative does NOT consistently point toward the queried actor's actual physical memory VALUE. Only 4/12 paired actor questions show the desired reciprocal source direction even *before* score-centering. This is critical: the gradient-credit failure cannot be blamed solely on native sparsemax, because reliable actor-conditioned source-value contrast is not present upstream in the original masked BPE readout objective either. The ring1/ring7 readout-derived dp values and actor-direction counts are identical before selection (the original writer-key topology affects forward Q/K selection and positive sparsemax support). There are TWO distinct bottlenecks: (i) imperfect actor-conditioned pre-center value credit, and (ii) score selection/centering preventing that credit from reaching competing physical keys.

## Complete frozen controls and reproducibility

The original native prepared causal writer/value lag holds for both actor memories in every case; original full 1024D U and dr and actual 64D Q/K vectors were recorded. Independent saved-only Python audit recomputes each 1024D integer readout dot product and original 15-bit rounding, each 64D native physical Q/K score and original 18-bit rounding, source addresses and causal writer lag, all 24 paired correct/wrong target configurations per topology, target-invariant physical keys/values/query/sparsemax choices, and the exact actor-relative and reciprocal directions. All checks passed in both topologies and the audit was rerun byte-identically. Both optimized native Rust Wick runs exited 0 and emitted 51 JSONL records each. Full raw JSONL/stderr SHA256 validated; copies byte-compared to mirrored Plexpool. Native release binary/source, checkpoint and tokenizer digests preserved in evidence/native-source-inputs.sha256. Original model, loss, BPTT, inference and optimizer remain unchanged by research scope.

Implementation note: the opt-in research-only thread-local source-step field is cleared immediately after each original BPTT call, and is read only by the opt-in supervised backward trace to emit physical actor-value counterfactual diagnostic; not used by any production or non-research read, scorer or update. The native model uses the original integer dot products and causal geometric memory. There is no runtime softmax, transformer or forbidden dense matrix multiplication.

**Limitations:** This is original TRAIN split read-only loss-gradient evidence, NOT successful inference, generation, new geometric learning, or heldout generalization. A positive diagnostic sign alone does not prove correct semantic source retrieval; the independent ordinary BPE and strict reciprocal promotion gates have not been passed. No S21 TEST was accessed, no checkpoint promoted and no rented GPU.

## Next falsifier

Before another costly native training cycle, isolate whether actor-role-conditioned query representations can generate a robust *source-independent* positive contrast across two actual actor-values when receiving original next-BPE credit, without source-address labels. Compare passage order, actor-question side and wrong original BPE target effects on raw dr projection and actor-key Q64 margins. Evaluate separately whether any new integer-geometric source competition operator can transmit existing correct gradients while preserving strict next-BPE semantics and nondegradation. Do NOT promote larger sparsemax support or slight cosine gains alone.
