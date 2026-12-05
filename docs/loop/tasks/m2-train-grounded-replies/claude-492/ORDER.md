# claude-492 order — serve the averaged-frame read, then train what is left (M2) [claude]

M2, #2030. Headline targeted: R1 blind panel, today best **21/128** (claude-484), bar **52/128**. Nothing here moves it until A2-1 and a blind read. Built on claude-490 (PR #4490, merged) and claude-491 (PR #4493).

## Basis (all measured, one template, 3 articles, 6 names)
- Identity is stored in the trunk frame at the name end on the old checkpoint and on every Stage 2 snapshot (R1 24/24 at stage2 and stage3).
- A parameter-free averaged read with no positions given elects the right fact 24/24, both orders 12/12, shuffled-name 10/24 on Stage 2 stage3 (old checkpoint 22/24, 10/12).
- The model's own native read scores 11 to 12/24 on the same elections. It does not use that signal.
- Codex's other blockers remain: sparsemax exact zeros starve credit outside the support (S35/S45/S46), and the 64-cell coarse head drops routed answers (S50–S54). Neither was tested with a correct source ranking, because no source ranking was correct on identity-disjoint actors until now.

## A2-0 (CPU, no training, on Stage 2 stage3 snapshot)
Add the averaged-frame score as a feature-gated alternative to `kv_score` in the in-context read: key_i = Φ(integer mean of the last 6 frames at the writer step), query = Φ(integer mean of the last 12 frames − running mean), bounded integer inner product, top-8, integer sparsemax, copy votes unchanged. No softmax, no matmul, no new parameter. Panels: strict heldout 12 pairs x both orders (24 elections), plus the rephrased lexical heldout panel (32 elections), opened once; TEST stays sealed.
Measure at the assistant end, per election: (a) gold source rank 1; (b) gold source in the sparsemax support with positive weight; (c) gold-target copy vote reaches the correct coarse cell; (d) correct greedy next BPE.
- PASS: (a) at least 20/24 on strict and at least 22/32 on rephrased, and both orders for at least 10/12 pairs.
- KILL: (a) 16/24 or fewer on strict, or 15/32 or fewer on rephrased. The read does not carry to other wording; write the pivot (L-008).
- Diagnostic that decides A2-1: the fraction of (a)-passes that fail at (b), (c) and (d). It names which Codex blocker binds first (support barrier, coarse head, fine head). No threshold; reported negatives first.
## A2-1 (GPU, only after A2-0 PASS, a free Wick card and Casey's agreement)
Freeze the averaged read. Train only the stage named by A2-0's diagnostic (copy gate, coarse head or value path), each passage in both fact orders, integer hinge on the gold target versus the best rival, never a softmax. Score on an identity-disjoint panel not used in training. Pre-registered at A2-0's close, before any GPU run: complete correct second-fact greedy answers at least 3/12 on strict heldout, no loss on ordinary NTP heldout. Then one blind read of the integrated model on the M2 panel. Stop if three merged PRs bring no headline change.
## Constraints
Wick CPU for A2-0 at 4 pinned cores, nice 10, with Stage 2's tok/s read before and after. No rented pod. Codex branches untouched. No committed binaries. Each unit pushes its protocol before the scorer and runs once.
