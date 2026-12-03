# NCQ-001S.53 | Native loss-derived learnable copy-gate versus coarse-readout credit

**Strict preregistration before implementation and original frozen checkpoint experiment.** S53 isolated worktree `ncq/001s53-learned-coarse-gate-20261203`, based on completed S52 research commit `c87ab6da5`, with S46–S52 protected GitHub PR chain pending. Original UORBFY04 checkpoint SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`, tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. S21 TEST sealed. No production native serving/optimizer changes, semantic actor rules, gold source-address gradients, target-time oracle or transformer/softmax runtime.

## Falsifiable mechanism

S52 showed 9/32 balanced-copy contexts where pure-copy correct target coarse cell ranks first but loses original gated raw/copy mixed selection, 6/32 where pure-copy itself favors another cell, 12/32 without positive correct source transport, 5/32 correct next token. Whole-source-copy score 2× (not a trained model) raised target coarse winners to 14/32 but did not validate ordinary language or greedy fine readout. **S53 studies whether the original next-token-loss backward actually gives effective native credit to learnable copy-gate parameters and/or the coarse readout, compared to the already studied WQ/WK source gradient, without inventing a new serving control.**

## Fixed source/ordinary training and matched six-arm native grid

From the **original frozen model**, compute the *original default* `ButterflyV4Model::accumulate_sequence_grad` gradient on the exact S49 counterbalanced S25 article0 eight ordinary next-token target BPE sequences. Compute the S36 `copy_only` research gradient on those same eight sequences, label-only and no source-address annotations. From default gradient **read** the genuinely native copy-gate `g_kv.copy_w,copy_b,copy_w_x,copy_b_x` and original native `g_coarse_centroids`, `g_head_proj_coarse`; from S36 research gradient read WQ/WK. Divide each eight-row source aggregate by 4, integer truncation toward zero. The exact original optimizer accepts these sparse, slot-isolated gradient objects unchanged.

Original training source eight article0 examples only. Four independent ordinary-language heldout sentences from S44, eight original article1 context heldouts, and fixed sixteen non-S21 S49 novel context examples are **evaluation only**. Four original ordinary calibration sentences from S51 may be scored as **reported secondary calibration only**, no gradients or adaptive selection.

**Six original native full AdamW arms**, each from identical frozen model bytes and fresh optimizer moments, fixed **128 steps** with `lr_q8=512,wd_shift20,eps16,seed53,sparse_skip=true,learn_pkm_keys=true`. All gradients computed once at the frozen model and never recalculated or tuned:
- `zero`: all original gradient slots zero.
- `source_wqwk`: original S36 frozen `copy_only` WQ/WK gradient only.
- `gate_only`: **original default next-token** native `copy_w/copy_b/all_extra_head_gates` gradient only, WQ/WK and all other slots zero.
- `gate_plus_wqwk`: independent sum of native default gate and S36 WQ/WK in disjoint slots.
- `coarse_only`: original default NTP `coarse_centroids` and `head_proj_coarse` gradient only, no WQ/WK or gate or other slots.
- `coarse_plus_wqwk`: disjoint-slot native default coarse-head and S36 source WQ/WK, no gate gradient.

Gradient sign and amplitude remain original native, no manual rule about which source to read and no hand-coded fixed amplification. **If actual original native gate gradient is identically zero, report it and treat gate arms as zero-only optimizer controls**, do not replace it with a manually derived or gold-index vector. Likewise record original native coarse gradient nonzero counts; never promote a zero-grad illusion.

## Fixed end-to-end native serving and credit evaluation

For **all six trained states**, score unchanged original **8 source TRAIN next-token NTP**, original article1 8 exposed heldout correct-token NTP, same S49 16 novel contexts and S44 4 unrelated ordinary-text heldout. For all original 16 exposed and novel 16 (6×32) **original native `step` vs prepared greedy**, full first-head source rank/top8/positive sparsemax, true target-slot vote, copy gate(s), original raw-vs-copy mixed coarse decision, 64 native coarse scores and original loss parity, using the strict S50/S52 native readout harness. For any gate-only state, compare actual original learned copy-gate values and actual original vote vs baseline; do **not** inject factor2 into serving. Report what happens to source copy vote, competing coarse cell, original coarse and fine NTP, and correct greedy next token. Score original ordinary heldout by the original unchanged BPE final next-token objective.

## Preregistered hard gates

1. **Original gradient integrity:** frozen checkpoints, sealed S21, original default next-token gradient computed natively (no source-address labels), original copy gate and coarse readout nonzero counts recorded, no unsupported bypass. Six arms×128 original native AdamW, 192 original native serving/score-parity records. Full 139 native library tests + harness tests, pinned prereg before code before one original checkpoint run.
2. **Learned gate causal reachability:** `gate_only` or `gate_plus_wqwk` changes ≥1 actual original native gate parameter **versus matched zero**, and improves original source-domain TRAIN original coarse NTP. If original default copy-gate gradient is zero, this gate FAILS regardless of WQ/WK learning.
3. **Coarse credit reachability:** `coarse_only` or `coarse_plus_wqwk` changes actual native coarse readout parameters versus zero and improves source-domain original coarse NTP. A lower total loss alone is insufficient if the coarse head is unchanged.
4. **Semantic selection gate:** one learnable gate/coarse arm improves **strict correct greedy original answers** and correct target coarse-cell selections versus `source_wqwk`, and has **≥2 full article1 reciprocal correct greedy episodes** and **≥4/16** correct greedy on novel contexts. No factor2 diagnostic counts as learned answers.
5. **Ordinary/domain nondegradation:** the qualifying arm's S44 ordinary heldout original NTP is **≤ matched zero**; article1 and novel original NTP are both **≤ source_wqwk**. Full semantic qualification requires ALL prior relevant criteria and source-domain TRAIN loss better than zero and reversal. Negative result means no serving/checkpoint/gate promotion.

If the original default coarse/gate gradients yield changes but none pass semantic and ordinary gates, report a genuine gradient routing limitation rather than introduce oracle labels. Independently audit original receipt and source hashes, protected dependent draft PR only if parent open.
