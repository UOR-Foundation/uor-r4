# AR-027d: Actual native original next-BPE upstream geometric training

**Scientific disposition: NEGATIVE, do not promote.** Two separate native optimized-release experiments executed on Wick using the exact original checkpoint and exact original ByteBPE tokenizer, the same seven arms, matched 24 TRAIN next-BPE examples, two epochs, and 24 strict gradient-heldout cases. The corrected analytic adjoint changes upstream WQ/WK loss slightly but does **not** produce reciprocal physical source selection or correct greedy tokens. Original ordinary next-BPE loss worsens. Both runs exited 0 and generated 496 native records each. The paired saved-receipt-only independent audit passed, including all physical Q64/K64 score recomputations.

## Pinned protocol and provenance

- Original UORBFY04 SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; original ByteBPE SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Rehashed before each run. Immutable copies confirmed on fast NVMe and mirrored Plexpool.
- Native AR027d harness commit `f3f6ff86a3b3da1abf10884332bf6ad581b8a503`, base `4bc8011f3`. The 32-base/64-local-angle original geometric transport and actual causal original native read/write are retained in both runs. Only transport backward kernel differs, with both WQ/WK updates from original masked next-BPE gradients.
- Historical transport source SHA256 `e83b6b4e994c5664372bd565cf3478c9c831e5012168fb067d6e065444904834`; release binary SHA256 `f9ed48f736c67219fbc8e1d273fb7b201c76a245bc3e5aa63978cbcb37b5c08e`.
- Corrected analytic transport source SHA256 `b81949ec403b1501d213179c5d0de59c897897de2ff8bad96d19e666fb9190e4`; release binary SHA256 `d834d8ed2fd4e7c8bf54df9cb59b2600c5e6a50e4e9dd0c71b196126f20a5cbe`. Corrected source was retrieved from `ncq/ar027c2-analytic-20261205` (PR #4555), then substituted in a separate NVMe sparse worktree. Analytic experiment was **not** made by hot-swapping source in the running historical experiment.
- Both saved native receipts: baseline SHA256 `f5786e5eb4545682319f3423378b6a8dde133b18cd90c7484016273dbd5d9a87`; analytic SHA256 `28a2c1eac5171ba2c993715a11c64aae7a0b373280aa8b6db87b050deb31344e`. Immutable run logs and .sha256 receipts archived under `/mnt/plexpool/uor-r4-corpus/ncq-ar-scratch/ar027d-*-upstream-20261205.*`. Original logs retained on `/mnt/nvme2tb/r4-research/run-logs/`.
- Exact 496-record stage census per run: 192 true native BPE gradient rows, 8 transport steps, 4 upstream gradient-support records, 168 actual original native readouts, 84 fixed-physical-source reciprocal pairs, 28 ordinary next-BPE probes, 7 arm summaries, 1 final summary and immutable seals.
- The SOURCE-only selective integer AdamW WQ/WK updater was reused with gradients from actual NTP only, no source-address teacher. Its function name and historical comment are source-supervision-oriented, but the actual inputs here are next-BPE losses. Gradient support is measured; this saved-only audit **does not independently verify every optimizer parameter delta**.

## Actual heldout outcomes

| Native model arm | Historical adjoint strict24 loss | Corrected analytic strict24 loss | Historical correct BPE | Analytic correct BPE | Historical reciprocal | Analytic reciprocal |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Frozen | 50,590,742 | 50,590,742 | 0/24 | 0/24 | 0/12 | 0/12 |
| Identity | 50,590,742 | 50,590,742 | 0/24 | 0/24 | 0/12 | 0/12 |
| Fixed global rotation | 50,547,313 | 50,547,313 | 0/24 | 0/24 | 0/12 | 0/12 |
| Trained global rotation | 50,250,814 | 50,250,814 | 0/24 | 0/24 | 0/12 | 0/12 |
| Local conditioner (no upstream) | 50,147,865 | 50,147,865 | 0/24 | 0/24 | 0/12 | 0/12 |
| Upstream Q/WK trained, true targets | 37,366,915 | 37,366,020 | 0/24 | 0/24 | 0/12 | 0/12 |
| Upstream Q/WK trained, wrong targets | 39,434,571 | 39,394,040 | 0/24 | 0/24 | 0/12 | 0/12 |

The local-conditioner-only strict24 loss is `50,147,865`; with corrected analytic upstream WQ/WK learning it becomes `37,366,020`, a reduction of `12,781,845` (25.488%). The historical upstream arm reaches `37,366,915`; the analytic difference is only **895 units** (~0.0024% of historical upstream loss), with **no change in semantic outcome**. The wrong-target analytic upstream arm also improves strict heldout loss to `39,394,040`, which prevents attributing the overall loss reduction exclusively to correct relationship learning.

Original unrelated ordinary4 true BPE loss is `5,223,954`. The correct-target upstream arm is `5,224,754` for both variants (**800 units worse**). The wrong-target analytic arm is `5,224,586`. **0/24 actual strict greedy BPEs, 0/12 fixed physical reciprocal source pairs, 0 true reciprocal generated episodes, and 0 correct second-presented BPEs** in every tested arm.

## Gradient availability

Original next-BPE-derived WQ/WK group-support counts are roughly `10,174–10,176` nonzero coordinates per upstream projector per epoch across correct- and wrong-target arms. Angular gradients and 64 local parameters also updated during training. This proves upstream parameter-gradient availability and successful invocation of selective updates; it does **not** prove that credit identifies the causal actor–predicate–object binding. More trainable degrees of freedom substantially reduce original BPE loss without correct source selection.

## Independent verification and scope

`audit.py` independently reads the saved native JSONL; enforces complete 496-row stage census, frozen input SHA256, train/heldout partition, original no-promotion seal, actual original BPE truth, coarse/fine NTP sum, ordinary loss sums, Q64 dot-product source scores `(sum(q_i*k_i)+2^17)>>18`, unchanged physical K64 and writer positions across actor questions, each of 84 source reciprocal decisions, and all arm summary totals. It compares frozen identity/fixed outputs between both source variants. Paired audit JSON is in `evidence/paired-audit.json`. It does NOT reimplement native BPTT, optimizer moment mathematics, or whole model reference/prepared inference. Native receipts assert their internal parity; no independent whole-model rebuild claim.

## Decision and next falsifier

**FAIL the original unchanged semantic promotion gate.** This is evidence against incomplete conditioner-to-WQ/WK input-gradient propagation being the sole bottleneck in this architecture, not against geometry broadly. Do not increase learning rates to obscure source-binding failure. A next experiment should measure actor-specific upstream gradient directions and true parameter deltas and then evaluate intrinsically bounded sparse cross-plane/cross-token causal relation transport. Require correct reciprocal *physical* source election, actual generated next-BPE, full reciprocal episode, and ordinary language nondegradation before promotion.

The dataset is gradient-heldout only, not novel-population-blind; a single deterministic training schedule and corpus do not establish external generalization. No new model checkpoint was promoted or saved, no S21 TEST was opened, and no rented GPU was used. Research-only training and evidence were performed using fast NVMe scratch with a verified mirrored archive, not the crowded OS `/tmp` tmpfs.
