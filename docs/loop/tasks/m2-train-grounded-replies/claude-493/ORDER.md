# claude-493 order — segment keys and a concentrated copy (M2, the A2-0 pivot) [claude]

M2, #2030. Headline targeted: R1 blind panel, today best **21/128** (claude-484), bar **52/128**. Nothing moves it before A3-1 and one blind read. Owner direction (Casey, 5 Dec 2026, via the coordinator): go with the pivot written in claude-492's REPORT; launch the GPU step on Wick when Stage 2 frees the card (about 19:00 UTC).

## Why this is not another variant of the same test (L-008)
claude-490 A1b and claude-492 A2-0 each failed for a cause named in their own report, and each cause is different from the last:
- A1b: a 12-frame query window reached back into the passage. (Fixed by the averaged query, which passed R3 on both trunks and a rephrased D-two 32/32.)
- A2-0 stage (a): the 6-frame averaged keys overlap their neighbours by 5 of 6 frames, so the winner is always a neighbouring entry (0/56 exchanged wins, 15/24 and 6/32 gold first).
- A2-0 stage (c): with gold in the sparsemax support 56/56, the support is 6 to 8 picks wide, the top weight at most about 39 %, the copy gate about 13 %; the coarse head's own prior wins and (c), (d) are 0/56.
This order changes exactly those two named causes and nothing else, and it adds the first training of the copy path, which no earlier unit of this line did. If (a) fails again there is no third key variant; the line stops and the finding goes to Stage 2.

## Mechanism (project geometry only; no softmax, no matmul/MMA, no dense MLP)
1. **Segment keys.** Entry i's key = Φ(integer mean of the frames since the previous writer step, w_{i-1}+1 .. w_i, capped at the last 8). Segments are disjoint by construction, are cut by the model's own writer events, and need no name position. Query unchanged from A2-0 (Φ of the 12-frame mean minus the running mean).
2. **Concentrated copy.** A single integer score scale s (right-shift/left-shift on the scores before integer sparsemax) so the support collapses toward the top pick, and the copy gate g trained on top of it. Both are a handful of integer parameters. Coarse-cell routing of the copy vote is read as the head already does it.

## Gates (pre-registered; panels as claude-492: strict heldout 24 elections, rephrased lexical 32, DEV only; S21 TEST and blind panels stay sealed)
- **A3-0 (CPU, no GPU, on the Stage 2 stage3 snapshot; fit s on the TRAIN articles only, then apply once).**
  - PASS: (a) gold first at least 20/24 strict and 22/32 rephrased, at least 10/12 strict pairs right in both orders, and (b) gold in support in at least 90 % of those.
  - KILL: (a) 16/24 or fewer strict, or 15/32 or fewer rephrased. Write the pivot, stop the line.
  - Reported either way, negatives first: the (a) to (b) to (c) to (d) cascade, support width and top weight under the TRAIN-fitted s.
- **A3-1 (GPU, only after A3-0 PASS and a free card; at most 1 GPU-hour; Stage 2 must have finished or released the card).** Base: Stage 2's final snapshot if its probe gate passed, otherwise stage3. Train s, g and the coarse copy routing only, each passage in both fact orders, integer hinge of gold against the best rival, no softmax. Score on an identity-disjoint panel not used in training.
  - PASS: complete correct second-fact greedy answers at least 3/12 on strict heldout (Codex's own bar), ordinary NTP heldout not worse, then one blind read of the integrated model.
  - KILL: 1/12 or fewer after the budget. Write the pivot; the next move is the head, not the read.
- **Headline step:** the blind read is the only thing that can change R1. Report it whatever it shows.

## Constraints
A3-0 on Wick CPU only: 4 pinned cores, nice 10, Stage 2 tok/s read before and after. A3-1 on Wick's GPU only after Stage 2 releases it; check nvidia-smi for other processes first (an unrelated `c7_gpu_e8_master` shared the card at 12:14 UTC). No rented pod. Each unit pushes its protocol before its scorer or trainer and runs once. Production files (`butterfly_rotor_v4.rs`) are touched only in A3-1, feature-gated, in a PR of its own. Codex branches untouched. No committed binaries.
