# ORDER — claude-488: Path A Stage 2 pretrain of the attention trunk, probe479 gate

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-485](../claude-485/REPORT.md). Pre-registration: [SHEET.md](SHEET.md) (FIT, round 3).

## Owner approval

- Directive (Casey, project thread, 2026-12-04T21:04:05Z): train claude-485 Arm A on D87 English on Wick, about 200M–350M+ tokens, snapshots every 50M–100M; probe479 gate on the untouched checkpoint (h_last at "Assistant:" from 55.9% to ≥80–85%); stop and report after Stage 2.
- Approval of this SHEET (Casey, project chat, 2026-12-05T01:14:26Z), verbatim: "approved, launch Stage 2 training on Wick".
- [claude]'s reading: the approval covers the arm A 300M-token run in SHEET.md and its gate. Arm C at 300M runs only if A passes, after a new note to Casey.

## Milestone headline

M2 (milestones.json reply count). This stage does not move the count by itself: it decides whether the pretrained attention trunk separates the fact slots (probe479 ≥800‰), which is the precondition the owner set for the M2 fine-tune.

## Work

1. Rule 1(g): `probe/stage2.sh 8388608 2 run-tiny`: both stage checkpoints written, lr does not restart at the stage boundary; its throughput and memory are the profile.
2. Launch `probe/stage2.sh 300000000 6 run-A300` on Wick with a completion watcher.
3. Per snapshot: attn-stats and probe479; stop rules 4 and 4b.
4. On s300: the gate (rule 3), O4 replay GPU ↔ Wick CPU ↔ M1 (rule 6), M1 speed (rule 7), REPORT.

## Contract (D85)

One persistent integer state (UORBFY04); training and serving share the typed operators of the pinned 9cc91e069 tree; replay digest is the bit-identity oracle (A s1000 = 5eaf85d7… on GPU, CPU and the probe binary). O6: 0 float, 0 divide, 0 MMA in PTX/SASS.

## Scope and cost

Wick's 4090 only, $0. No rented pod, no M2 fine-tune, no blind panel. Corpus D87 read-only, pin `ca3d57b6c5b8cc6292acef0fcc3348f28ebbd0b888229a6e7328926839aa9670`.
