# AR-027d original next-BPE upstream geometric credit: frozen protocol

Research question: Does native original masked next-BPE supervision of geometric WQ/WK projectors improve reciprocal source binding after adding learned causal Q/K relation transport? This is **not** gold source-address learning.

Original checkpoint SHA256: 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e.
Original ByteBPE tokenizer SHA256: a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377.
24 TRAIN from articles 0/2/3; 24 gradient-HELDOUT strict from articles 1/4/5; no strict gradients. Both fact orders, value swaps, and actor questions retained from AR027b.
Two epochs; all original next-BPE objectives unchanged. Shared 32 angle sign-step 256 and 64 local weights sign-step 128. Upstream WQ/WK use existing selective native integer AdamW lr_q8=8192, wd_shift=20, eps=16 and epoch-index seed, per-arm independent moment state. WQ/WK updates use summed original true native loss gradients, not source-address pseudo-labels.
Compare frozen, identity, fixed angles, trained global, transport-only local, upstream local true, upstream local wrong-target. Correct-vs-wrong target uses opposite actor BPE; no physical source address enters the optimizer.
Baseline native kernel versus corrected analytic conditioner requires **separate identical-binary-protocol execution** with each source version pinned. No preliminary single-build result may be interpreted as a matched analytic-vs-original trial.
Keep original writer lag, reference/prepared parity, physical keys and all actual generated BPE outcomes. No transformer, runtime softmax, dense matmul, gold source index or future target in native inference.
Accept only with >=2/12 reciprocal physical pairs, >=1 correct second-presented generated BPE, >=1 fully generated reciprocal episode, and ordinary4 original masked BPE loss no worse than frozen. Otherwise negative/no promotion.
Immutable original AR027b receipts, sealed S21 TEST, and historical checkpoints must not be modified. Original model serialization stays sealed. Store run receipts and temporary builds on nvme2tb/r4-research, verified archival receipts on plexpool. This ORDER was recorded after development began but before any new AR027d training execution and must not be described as fully prospective preregistration.
