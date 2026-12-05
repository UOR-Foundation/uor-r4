# UOR-R4: mechanisms, gaps and a unified plan

Analysis only. No code changed. Written 5 Dec 2026 (about 19:00Z) from the repo at main `df29f176` plus PRs up to #4522. Every claim carries a file or PR; **INFERENCE** marks my reading. Numbers come from the REPORT or doc cited, which wins over this page. Sections 4 and 5 are a **proposal**, not a decision.

## 0. Short answers to your questions

**Are we attacking the bets right now? Partly.**
- Running: bet 4 (slot addressing: Step 0 passed on panel B, Step 1a ORDER is draft #4520), workstream E (serve speed: #4516 merged, 652 to 1,044 tok/s; #4521 open, 935 to 1,498 tok/s), and Stage 2 training on the one Wick GPU (gate read due about 19:00Z).
- Not running: bet 1 (output head ORDER not written), bet 3 (pre-registration not written), and the fresh strict-heldout and fresh blind panels that bet 2 needs (docs/program/panels.md:8-9 says "to be created and sealed"). None of these needs the GPU. The waiting on bets 1 and 3 is sequencing the program wrote for itself (docs/program/STATUS.md:5, PORTFOLIO.md bet 1 and 3).

**Why Friday 18 Dec?** It is the program manager's own cadence, not your deadline. The chain is in docs/program/ROADMAP-2WEEK.md:3 and :16 (Mon 7 gate, Mon 14 gate, GPU slot 15 to 17, blind read Fri 18). Your recorded words ("don't pause for monday", DECISION-LOG.md:11) do not contain those dates. Open PR #4522 ("18 Dec is a deadline, not a start date") fixes the wording and is not merged. main still says the pause is "in force" (ROADMAP-2WEEK.md:20) and STATUS.md is stale. **Real** waits: the single Wick GPU until Stage 2 finishes, the s300 checkpoint, red-team pre-registration before a run (CHARTER 4.5), bet 3 depends on bet 2's result, and closing a mechanism is owner-only (4.1). Everything else is convention.

**M1 decode versus the integer serving in the Studio with Qwen.** They are different jobs, so the speeds do not compare (section 2). Short form: M1 is a 19-table integer lookup language base that scores first-guess accuracy against reference replies. It never had to hold and bind a fact you told it. Qwen3 in the Studio is a pretrained transformer, quantized to integer, under a temporary charter exemption (D90/D91). It chats because of pretraining, not because of the project's geometry. M1 does use the project's geometry. It did not collapse. It is not an undertrained chat model, because it was never trying to be one.

**Closest honest statement of where we are.** The mechanisms are close and several are good (integer reversible butterflies, sparse routed memory, bit-exact replay, fast CPU serve). The capability is not close: the best blind M2 read is 21/128 against a bar of 52, told-fact recall on Butterfly V4 is 0/256, the largest trained geometric model is a 44M-parameter backend core that is "not usable" (JOURNAL.md row 18), and the one matched transformer comparison put the geometric stack 0.292 bits behind (JOURNAL.md:44). Nothing in the repo yet shows a geometric model of any size that matches a transformer on language modelling. That, not another probe of the read, is the largest unmeasured risk to the engineering goal.

## 1. Component by component

Format: **Now** (what ships), **Alternatives** in the repo, **Transformer**, **Tried and failed**, **Link to the stall**. "V4" means Butterfly V4 / UORBFY04 in `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs` (not uor-r4-discrete).

### 1.1 Tokenizer and codebook
- **Now:** byte-level BPE, 4,096 pieces (ids 0-2 specials, 3-258 bytes, 3,837 merges, digits individual). `crates/uor-r4-tokenizer`, docs/mechanisms/tokenizer.md. The V4 head caps vocab at `HIER_VOCAB` = 4,096 = 64 x 64.
- **Alternatives:** a 16,384 trainer and a number-aware pretokenizer exist as tooling only; no model was trained on them (tokenizer.md). Prime-zeta codebook as initial table (docs/mechanisms/prime-zeta-codebook.md).
- **Transformer:** 32k to 200k BPE, learned embedding.
- **Failed:** prime-zeta P8 lost to quota-matched nulls Q0 and Q1 and tied Q2 (docs/loop/tasks/r-prime-zeta-vs-nulls, claude-112 REPORT.md). The advantage is unproven.
- **Stall link:** small. It caps scale (4,096 x 64 x 64 head) and lengthens sequences, which matters for the goal, not for M2.

### 1.2 Embedding
- **Now:** V4 uses separate Q15 i16 `embeddings` and `readout_emb` (untied), V4:469-471. M1 uses one shared input/carry/output vector table (docs/model/architecture.md).
- **Transformer:** learned dense embedding, usually tied to the unembedding.
- **Failed:** nothing specific recorded. **Stall link:** none found.

### 1.3 Positional and sequence mixing
- **Now (V4):** per layer an 8-tap depthwise shift-mix (`shift_mix_q15`) plus a selective S3 quaternion rotor with gate g(z) = z^2/(1+z^2) and `quat_mul` on 4-dim blocks (V4:102, V4:1591+). M1: discrete quaternion recurrence plus `PositionHolonomyV1` plus a 4-block orbit-root causal pointer (crates/uor-r4-discrete trunk.rs, position_mechanism.rs).
- **Alternatives:** Walsh/dyadic FWHT mixing (2,048-step screens: -0.878 and -0.585 bits against control at 1.7x and 1.14x step cost, BLOCKERS-2026-11-27.md; at the endpoint the mixer effect is only about -0.17 bits and the butterfly's edge is convergence speed, JOURNAL.md row 9; `harmonic_mix.rs`); Cayley-Dickson (octonion) transport mixer (8.8487 against control 9.0512 bits, 3.3x cost, weakest of three, closed; docs/labs/one-model-end-to-end/BLOCKERS-2026-11-27.md:217-236); SpiralCore transport spin.
- **Transformer:** self-attention with RoPE.
- **Stall link (INFERENCE):** fixed-tap and rotor mixers cannot look up a named fact by content. That job belongs to the read in 1.4. This is why Path A exists (docs/cards/path-a-attention.md).

### 1.4 Attention and in-context read (KV)
- **Now:** V4 has opt-in header blocks: KV read (claude-457), lookback (454), copy gate (459), advance (463), 4-head read (474), and in-layer attention (claude-485, PR #4477). The in-layer path at layers 2/4/6/8: Wq/Wk/Wv are `ButterflyLinear` (no dense matmul), integer QK-norm, `kv_score` (integer dot), `kv_top_k` (k=8), exact integer `kv_sparsemax`, `kv_combine`, Wo, gated residual that starts at 0 (V4 about line 1836; butterfly_kvread.rs).
- **Alternatives:** the earlier KV read and lookback blocks; Hamming copy heads (FBS lut-stack/6); product-key memory (1.8).
- **Transformer:** softmax(QK^T/sqrt d)V over a dense KV cache. Never zero weight, no top-K.
- **Failed:**
  - Gate 0 (claude-457) and 0b (claude-458) failed (docs/BRIEF.md).
  - Native `kv_score` read: 11/24 on strict heldout, chance (claude-490/491, POSTMORTEM-M2.md section 4).
  - Real WQ/WK gradients: zero on all 22,528 coordinates; integer AdamW moved weights in 48/72 trials and changed the loss in 0/72 (NCQ S35/S38/S45/S46, #4444, Codex review section 4). Measured on the older checkpoint. Whether it holds on the Stage 2 trunk is unconfirmed.
  - Stage 1: top-8 picks no more local than random init (904-914 permille are 8+ back); half of Wq/Wk/Wv output width gets zero gradient (claude-485).
  - Hand-built reads R1 and R3 pass 24/24, but R3 also passes 22/24 on the old checkpoint, so Stage 2 added nothing to it (claude-491, #4493).
- **Stall link:** this is the core. Information is in the frames (R1) and a hand reader finds it, but the model's own read cannot be trained to (credit assignment, POSTMORTEM-M2.md section 4). Stage 2 (10.3M-param trunk, D=512 x 10 layers, 300M tokens, probe479 gate 800 permille; 606 at s150, docs/loop/tasks/end-to-end-integration/claude-488/SHEET.md) is the live test.

### 1.5 FFN and channel mixing
- **Now (V4):** bilinear ReGLU on butterflies: shared `ffn_b_in`, then pairs of `ffn_up`/`ffn_gate`, then `ffn_out`; `reglu_forward_q15` = round_shift(relu(u) * g) (V4:126, V4:446-453). All maps are lifting-Givens butterflies, O(D log D).
- **Alternatives:** Hamilton gate and icosian spin weights (docs/mechanisms/hamilton-gate.md, spin-weights.md: QM2 1.5148 against D152 within noise, 0.107 behind same-width dense; it "saves weights, not arithmetic"); the backend line's **dense ternary MLP** (44.2M params, 5.4984 bits, "CURRENT; not usable", JOURNAL.md rows 18-19), which conflicts with the no-dense-MLP lock unless D94 covers it (INFERENCE; docs/mechanisms/hamilton-gate.md:5-9).
- **Transformer:** dense 4d MLP with GELU or SwiGLU.
- **Stall link:** not the M2 blocker. It is a capacity-per-byte question at scale (unmeasured).

### 1.6 Normalization
- **Now:** integer RMSNorm with integer isqrt (`rmsnorm_forward_fast_q15`, Q12 gains: `norm1_q12`, `norm2_q12`, `final_norm_q12`); integer QK-norm in the attention path. M1: `OrbitRootSnapNormV1`.
- **Transformer:** float LayerNorm or RMSNorm. **Failed:** nothing recorded. **Stall link:** none found.

### 1.7 Output head and vocab
- **Now:** dual coarse/fine head, 64 x 64 = 4,096; residual `head_proj_coarse`/`head_proj_fine`; score = `head_dot_q15` (i64 integer dot against a `readout_emb` row); decode = integer argmax in two stages (best admissible coarse cell, then best fine row), token from `vocab_inv[c*64+f]` (V4:1571-1585, V4:1925-1957). M1: `OuterL1V1` nearest-token readout. Backend line: int8 dot readout.
- **Transformer:** dense unembedding over the full vocab, softmax.
- **Failed:** claude-494 H0 (#4503): right coarse cell 20/21 but right token 0/21, because the copy is gated twice by g of about 13%; it also fired on 24/24 no-source controls. NCQ AR-013 reached the same place ("hierarchical coarse selection blocks most answers").
- **Stall link:** possibly co-primary with 1.4. A correct read still loses to the coarse head's prior (INFERENCE: this is a second, separate blocker; the two are confounded in the evidence). No calibrated likelihood exists, so there is no perplexity to compare with a transformer.

### 1.8 Memory and binding of told facts
- **Now:** V4 multi-head product-key memory, top-4 per head (V4 header). Address cells (zero-training lift of reachable targets 127 to 1,351 of 3,847, docs/mechanisms/address-cells.md). Route, flock and relation reads are ACTIVE, but no run isolated their contribution (docs/mechanisms/*).
- **Alternatives:** exact-memory (closed-set form ships), pointer-key (23/40 against bar 25), E8 orbit memory (learned book beat fixed E8 by 0.023), read-binding (8/120 rows) are PARKED. Bet 4 slot addressing: write the fact to an address cell with a typed slot key, read by nearest address. Step 0 passed both seeds 400/400 real and 100/100 no-source (#4511), but the report itself says it is solvable by construction (about 64 mask entries, 40 cue embeddings, one threshold learned; the state is a clause sum so word order is invisible); Step 1a ORDER is draft #4520.
- **Transformer:** the KV cache holds every token; binding is learned through attention.
- **Failed:** the whole M2 chain: dev 105/128 fell to 51 blind (468/469), 60 to 15, 75 to 22, 72 to 7 (477/478), about 255/512 to 21 (483/484). Each data or recipe fix moved the shortcut cue (the "job" slot flips between "current", "now", "noted") instead of removing it. claude-479: the trunk at "Assistant:" does not separate job from home (55.9%).
- **Stall link:** M2, M3 and any chat quality depend on this.

### 1.9 Training signal and optimizer
- **Now, three lines that never joined:** (a) M1: discrete exact-move search, 16 legal moves per coordinate scored by an integer rank-margin hinge, committed only if strictly better than identity (docs/mechanisms/discrete-learning.md); no gradients. (b) V4 and Stage 2: pure-integer lazy-sparse AdamW (beta1 7/8, beta2 63/64) on Q15 parameters with a rank-margin objective over rivals (no softmax). (c) The float matched stack and backend line with gradient AdamW (offline float is legal, D37).
- **Transformer:** cross-entropy over softmax, float AdamW, backprop through dense matmul.
- **Failed:** ordinary next-token gradients to WQ/WK starved (1.4); integer AdamW moves weights, not the loss (0/72); coarse-centroid credit AR-014 moved 11,473 coordinates, language unchanged; full-source credit AR-017 collapsed language; carrier credit PARKED (437/512 fell to 0/512 fresh; sampled-choice credit used softmax, banned by D23); discrete pilot raised loss while rank hits improved. The matched stack ended 0.292 bits behind a transformer at 12,288 steps and bits rose after about 4,096 steps while top-1 improved (JOURNAL.md rows 15-16, :102-109). The registered quality gate, the D87 count-model comparison (pass at 1.1345 bits/byte overall against the order-10 reference 1.418), **has never been run on any geometric model** (JOURNAL.md:141-143).
- **Stall link:** no lane has a working credit route from "the answer is in context" to the read weights.

### 1.10 Serving runtime
See section 2. Integer only, bit-exact replay (D85), frozen runtime, WASM Studio worker `web/studio/assets/js/butterfly_v4_worker.js`.

## 2. The four serving lanes in plain terms

| Lane | What it is | Quality | Speed | Why it is not the goal model |
|---|---|---|---|---|
| **M1 discrete trunk** (`trunk-joint-pointer-v1-d11`, UORLUT01, uor-chat CLI) | 19 integer tables: flock, Hamilton gate, quaternion recurrence, orbit-root causal pointer, nearest-token readout. 4,096 BPE, context at most 243. Learned by discrete exact moves. | DEV top-1 7,002/14,287 (T2 6,300); 62.5% of heldout reference replies are verbatim TRAIN. The docs say outright it is not a chat assistant. | 10,876 / 10,566 tok/s, Apple M1, native (docs/model/serving-and-export.md:22-34). The client path is about 1,420-1,570 tok/s (notebook claude-473..484). Not measured in a browser. | No attention, no told-fact binding. Its bars measure token accuracy against reference replies, not memory of what you said. |
| **Butterfly V4** (UORBFY04, claude-454) | D=1024, 6 layers, lifting-Givens butterflies, bilinear ReGLU, selective S3 rotor, product-key memory, 64x64 head. Trained with integer AdamW on about 200M tokens (the 200M-token figure is unverified: I could not find it in the repo). | Runs in the Studio with parity 128/128 against uor-chat (claude-472, #4399); short stock replies; 0/256 told-fact recall; loops. | Studio 613.9 steps/s (claude-472); CPU serve on Wick 652 to 1,044 (#4516) to 1,498 tok/s (#4521, open), one core, ctx 512. Butterflies are about 74% of serve time and KV read about 4.6% (claude-496/ORDER.md:9). | Fast and geometric, but it cannot bind a told fact. |
| **Stage 2 trunk** (claude-485/488) | V4 plus integer sparsemax attention at layers 2/4/6/8, D=512 x 10 layers, 10.3M params, 300M of 737.5M D87 tokens. | Not evaluated for recall yet. Probe 606 permille at s150 against 800 (PORTFOLIO.md:20). | Attention roughly halves decode (903 against 1,878 tok/s at ctx 512 in one measure; 1,111 on M1, claude-485). Training about 5,000 tok/s on the 4090 (SHEET.md). | It is the test of whether attention fixes binding, and the answer is due about 19:00Z. |
| **Qwen3 UORR4V13** (Studio only, D90/D91) | External pretrained Qwen3-0.6B (default) and 1.7B, quantized to integer, no float, no counted dense matmul. Still a transformer (INFERENCE: I did not read the runtime source). | Chats, because it was pretrained on a large corpus. I found no measured number in the repo. | Not found in the repo. Roofline estimate (INFERENCE): roughly 70-130 tok/s at 0.6B, 25-50 at 1.7B on a 40 GB/s laptop. verdantUI's own estimate is 15-25 tok/s for a 2.5 GB model (verdantui-review/VERDANTUI-STUDY.md). | Exempt from the charter (3.2, 3.3, 3.4, 3.7, 3.10 lifted for the Studio only). Not geometry, to be replaced by native M4+. |

**Why M1's speed does not carry over.**
- M1 is small, shallow, table-lookup with a short causal pointer. Its speed is what you get when the model has nothing to remember.
- Each thing chat needs costs speed: attention halved V4's decode; a big memory costs bandwidth; a bigger trunk costs more.
- (INFERENCE: no one measured M1 for binding or collapse; "never tried" is my reading of its bars.) The failure evidence on V4 and later variants is binding, not collapse: V4's told-fact recall is 0/256; later variants pass spent dev panels (56-106 of 128) and fail fresh blind panels (7-22 of 128), with the job question reading the home fact (role_swapped 62-98).
- I found no evidence of training collapse. Training is a secondary factor: Stage 2 tests exactly that with 300M tokens and real attention.
- The geometry is not what is missing; M1 uses it. What is missing is a trained mechanism that makes the geometry carry a fact from the prompt to the answer.

## 3. Gap map: what exists against what the goal needs

The goal is a frontier-like quality model, served quickly in a browser on a laptop, built in the project's geometry. Ranked by how much each gap blocks frontier-like quality. The skeptic argued G2 should rank above G1, since fixing the read is moot if geometry cannot match a transformer on language modelling; I agree it is the larger **unmeasured** risk and rank by what is known: G1 is the measured blocker today, G2 is the biggest unknown. G7 is a multiplier, not a separate gap. G3, G4 and G5 overlap (scale, pods, serving). **Missing from the table:** data (the D87 donor is one source of reasoning text, so told-fact binding may partly be a data problem) and the dense ternary backend core ("not usable", conflicts with the no-dense-MLP lock).

| # | Gap | Have | Need | Evidence | Blocks |
|---|---|---|---|---|---|
| G1 | **Credit to the read and a head that honours it** | Hand-built reads find the fact; native read at chance; sparsemax support barrier; coarse head prior beats a correct read | A trained read plus a head, on unseen identities, no supplied positions | 1.4, 1.7, 1.9 | M2, M3, any chat |
| G2 | **Language-modelling quality at scale, never measured** | Largest trained: 44M backend core ("not usable"), 10.3M Stage 2 trunk; matched stack 0.292 bits behind a transformer; the count-model gate never run | A scaling curve showing bits/byte falls with parameters or table size, and a pass on the D87 count-model gate | JOURNAL.md:44, :141-143; SHEET.md | Frontier-like quality itself |
| G3 | **One model that is trained and served by the same operators** | Three disjoint lines (discrete M1, V4 integer, float/backend ternary); D85 native state has only a 64-step contract test | One operator family, trained in integer, served bit-exact | 1.9; reader C | Credible end-to-end claim |
| G4 | **Compute and data for 1B-equivalent** | Wick 4090 at about 5k tok/s on the attention trunk (49-124k on the float 29M); donor corpus 1.01B tokens, single-source reasoning text; ladder runbook stops at about 96M | Billions of tokens, a pod plan, a data mix beyond one donor | docs/compute/*, SHEET.md, D87 | Scale; D95 pods are proposed only (#4510) |
| G5 | **Serving a large model fast in a browser** | Fast integer butterflies (1,498 tok/s CPU for a small trunk), WASM Studio worker, OPFS paging ideas from verdantUI | Measured browser tok/s for an attention-bearing model, and a bytes-per-token budget | #4516, #4521, VERDANTUI-STUDY.md | The "in a browser" half of the goal |
| G6 | **Vocabulary and head cap** | 4,096 BPE, 64x64 head | Larger vocab, head that scales | 1.1, 1.7 | Scale, multilingual and code |
| G7 | **Measurement** | Blind panel ledger exists; M2 headline fixed | Fresh sealed panels (24 strict, 128 blind) created; intervals reported; one-panel reads are noisy (95% interval about +/-11 pairs at 128) | panels.md:8-9; POSTMORTEM-M2.md section 2 | Knowing, not quality: it is a multiplier on every other gap |

## 4. Proposal: one framework (PROPOSAL, with risks and falsifiers)

### 4.1 Idea
Treat the project's existing pieces as one tower over fixed-point integers, instead of three disjoint lines. All of this is **INFERENCE** from the inventory in reader E (scratchpad notes); nothing here has been measured as a combination.

- **Operator algebra (channel mixing and projections).** Every linear map becomes a structured block-orthogonal operator, the product of unit-norm Cayley-Dickson left-multiplications inside a butterfly:
  - Level C (exists): the lifting-Givens butterfly. Each 2x2 rotation is three integer shears a1 = a + r(alpha*b), b1 = b + r(beta*a1), a2 = a1 + r(alpha*b1), alpha = tan(theta/2), beta = -2t/(1+t^2) (butterfly_rotor.rs about :203-300). Bit-reversible, norm-preserving. It is complex multiplication.
  - Level H (new): 4-blocks as unit-quaternion left-multiplication (16 mult-adds, associative, so composition is safe). The S3 rotor already uses `quat_mul_q15`.
  - Level O (new, riskiest): 8-blocks as unit-octonion left-multiplication. Non-associative: composition must be explicit. Sedenions are excluded on purpose (zero divisors, octonion.rs header).
  - FWHT/Walsh between stages mixes blocks (validated, but modestly: about -0.17 bits at the endpoint, faster convergence, JOURNAL.md row 9).
- **Sequence mixing.** Causal Walsh/dyadic mixer plus the selective S3 rotor, as in V4 (positive evidence) rather than the CD transport mixer (closed negative).
- **Memory.** Capacity lives in large routed tables; compute lives in a small trunk. Reads are a two-stage address: an 8-bit sign code (256 cells, the octonion code8 or E8 cell) filters by XOR/popcount, then a Q15 integer dot product plus top-K plus integer sparsemax ranks the survivors (D94 allows these). Writes carry a typed slot key (bet 4).
- **Why this fits the browser.** Bytes touched per token = trunk bytes + K table rows, not the whole model. That is the only route to a large-capacity model under a roughly 40-100 GB/s laptop bandwidth limit. A dense 1B-parameter model at 8 bits would cap near 40-100 tok/s (INFERENCE, simple bandwidth arithmetic).
- **Where Z/256Z and popcount fit.** In this repo "Z/256Z" appears only as the 8-lane sign code giving 256 cells (octonion.rs:259, native_vector_writer.rs:13); weights and activations are Q15/Q12/i32. XOR is Hamming distance only, not the ternary dot product (docs/mechanisms/ternary-xor.md). The E1 popcount idea was killed for the **current** serve path because KV read is about 4.6% of time and butterflies about 74% (claude-496/ORDER.md:9; Amdahl at most 1.03x per the workstream E profile, no repo doc). **INFERENCE (unmeasured):** the same popcount prefilter becomes worth building once the table is large, because retrieval cost grows with table size.

### 4.2 How to train it (PROPOSAL)
1. **Separate credit from next-token gradient.** Train reads with a local objective instead of back-propagating through sparsemax: supervise the key match at write time (the slot key is known when the fact is written), score with the existing integer rank-margin hinge over key rivals, update with integer AdamW or the discrete exact-move search that already built M1. I conjecture this bypasses the support barrier (the barrier was measured on the older checkpoint, so this is untested). It extends bet 4 Step 1a (#4520).
2. **Head confidence from the margin.** One copy gate, confidence taken from the read's score margin, applied once (bet 1 revised card). Gate on a no-source control margin.
3. **Trunk by integer AdamW with the rank-margin objective** over rivals, as now. Run the D87 count-model gate (1.1345 overall, 1.3950 novel) at each rung, since a transformer baseline is barred by D28 (a matched comparison was nonetheless run, JOURNAL.md row 15; policy tension, not mine to resolve).
4. **Scale ladder:** 20M, 96M (the runbook's existing rungs, docs/compute/ladder-runbook.md:122-178), then about 300M. Per rung report bits/byte against table size at fixed trunk, and against trunk size at fixed table. Wick for rungs through about 96M. Pods (Vast/RunPod) only after the curve shows a slope. The D94 pod freeze is still the written rule (DECISION-LOG.md:11: "D94 pod freeze unchanged"; its release condition, Gate 0, failed in claude-457/458). Your 5 Dec 15:27Z direction to allow pods for exploration with notice before spending hundreds is recorded only as proposed D95 in open PR #4510, so a pod plan needs that merged first.
5. **Rough 1B budget (INFERENCE, not a repo number):** at 15 tokens/param that is 15B tokens. At 10-20k tok/s on one 4090 that is 9-17 days. Four pods at the cap of $8/h total would need roughly 35-70 h at 60-120k tok/s combined if the integer kernels reach float speeds, which they do not today (5k tok/s on the attention trunk). Fixing the integer kernel speed is the efficiency workstream's job, so workstream E has to reach training, not only serving.

### 4.3 How to serve it fast (PROPOSAL)
- Keep what already works: runtime SIMD dispatch (#4516), prepared attention projections (#4521), digest-identical.
- Add: prepared betas for all butterflies (est. 1.3-1.5x, workstream E3); then H-block projections if F1 passes.
- Browser: WASM SIMD threads with shared memory, an OPFS content-addressed pager and tiered KV from verdantUI (adoptable under D94, verdantui-review/VERDANTUI-STUDY.md), and routed-table paging so only touched rows load.
- Report a roofline efficiency (achieved over bandwidth-bound tok/s) for every lane.

### 4.4 Falsifiers (each ends the claim it names if it fails)
- **F1 (CD blocks as projections).** An integer H-block projection in V4 (or first the float matched stack, cheaper) must match the C butterfly within the seed noise (about +/-0.02 to 0.05 bits in BLOCKERS) at equal parameters, over at least 3 seeds, and measured serve cost must fall. A 4-block quaternion product is 16 mult-adds, which is not obviously cheaper than a rotation, so the mechanism for any speed-up is unestablished (INFERENCE). Fails if it is slower or worse. Prior evidence is mixed: octonion transport lost to Walsh and cost 3.3x; spin weights saved weights, not arithmetic; the octonion/Walsh butterfly reached an equivalent endpoint faster (BLOCKERS:247). Octonion O-blocks stay behind H-blocks until an integer-reversible factorization is found; none exists in the repo.
- **F2 (local credit).** A read trained with the local rank-margin loss reaches 20/24 or better on native `kv_score` on a fresh sealed strict-heldout panel with nonzero WQ/WK gradient count, plus a no-source control and a template not used in training (panels are about 12 wordings, so cue shortcuts are cheap). If it stays at chance, the support barrier was not the cause.
- **F3 (head).** Single-gate head gets 15/21 or better with the no-source control margin-separated (the bet 1 red-team requirement). If not, the coarse head must be replaced.
- **F4 (scale).** Bits/byte falls with table size at fixed trunk across at least three sizes by more than seed noise (3 seeds, threshold set before the run), and a 96M rung clears the count-model gate. If the table-size curve is flat, "capacity in routed memory" fails and the project needs a different capacity story.
- **F5 (browser).** A measured Studio decode of an attention-bearing V4 at ctx 512 on an M1-class laptop (report the number first; no target is set in the repo).

### 4.5 Risks
- The central risk is G2: no evidence yet that geometry scales to frontier-like language quality. F4 is the test.
- H/O integer factorization is unsolved; octonion non-associativity; the efficiency gain of CD blocks is unmeasured.
- Local credit may overfit templated data (about 12 wordings per panel; cue shortcuts are cheap). Panel B was built by one author.
- Three lines (M1, V4, backend) would have to merge or one must be dropped. The dense ternary backend core conflicts with the no-dense-MLP lock.

### 4.6 Direction-lock check (from the skeptic)
- No softmax: integer sparsemax, entmax15 and top-K are allowed by the charter; the rank-margin hinge uses no softmax.
- Matmul and dense MLP: small structured H/O blocks are not GEMM, but CHARTER 3.3 as amended by D94 whitelists bounded integer dots only in routing, in-context KV reads and hierarchical heads, so per-block quaternion products need an explicit owner ruling before use. The Q15 dot over popcount survivors must stay confined to routing or KV read. The dense ternary backend core is a conflict with the lock. A transformer comparator is barred by D28 (the matched one in JOURNAL.md row 15 already exists; policy tension, not mine to resolve).

## 5. Recommended path (nothing here waits for a date)

Start now, in parallel (all CPU or the Wick CPU unless noted):
1. Read bet 2 on the s300 checkpoint immediately after the 19:00Z gate, on a fresh sealed panel. Create and seal both fresh panels now with a fresh-context subagent (precedent: panels.md:20).
2. Write the bet 1 ORDER with the red team's required changes (margin separation, 15/21 bar, fresh template) and pre-register bet 3 A2-0. Merge #4522 and fix STATUS and ROADMAP drift.
3. Red-team and merge #4520, run bet 4 Step 1a, and design it as the local-credit experiment F2.
4. New: run the **count-model gate and a scaling probe** (table size at fixed trunk) on the current V4 line. It is the one measurement that tests G2 and has never been run.
5. New: a cheap F1 test of H-block projections on the float matched stack before touching integer serve code.
6. Workstream E: merge #4521, then extend to training-step speed (attention trunk 5k tok/s is the bottleneck for scale).
7. Ratify D95 (#4510); the D94 pod freeze stays in force until then, so pods can be used for the scale ladder when the curve earns it.

## 6. Sources and limits
Sources: docs/BRIEF.md, docs/program/*, docs/cards/*, CHARTER.md section 3, docs/research/JOURNAL.md, docs/model/*, docs/mechanisms/*, docs/compute/*, docs/labs/one-model-end-to-end/BLOCKERS-2026-11-27.md, claude-488 SHEET.md, claude-496 ORDER/REPORT, PRs #4444-#4522 (read-only), /mnt/project-files/codex-review/CODEX-LAB-REVIEW.md, /mnt/project-files/verdantui-review/VERDANTUI-STUDY.md. Six readers each ran out of context before finishing; their notes are partial. An independent skeptic spot-checked 16 claims; corrections are applied above (Walsh figures, DECISION-LOG line, pod-freeze wording, labels). BLOCKERS-2026-11-27.md still lists the matched transformer comparator as "not run" while JOURNAL.md row 15 reports it, so the repo contradicts itself on that. Things I did not verify: the Stage 2 gate result (due about 19:00Z), the V4 c0 checkpoint's dimensions and parameter count, Qwen Studio tok/s, the 200M-token figure for claude-454, the outcome of codex-30's k-term gather test, and the 74% butterfly profile (cited from claude-496/ORDER.md, original e-profile notes not in the repo).
