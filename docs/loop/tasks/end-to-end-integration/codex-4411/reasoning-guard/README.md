# Post-transfer reasoning guard

The historical M6 panel uses a public canonical seed and has existing count-control measurements. The retained Wick reasoning-first captures were also part of earlier observations. Neither supplies a reasoning guard with a traceably unopened prompt draw for this experiment. [M6 registry](../../../../../harness/panels/m6-reasoning.json), [earlier observations](../../../written-state-count-model/codex-4313/REPORT.md)

This unit uses a new deterministic Rust draw from a private operating-system seed. It has 48 prompts in 24 counterfactual pairs. Multi-step inventory quantities and three-step directional rule composition contribute 24 prompts each, with three wording variants per family. A single premise changes within each pair, and the computed answer must change. The generator checks quantity arithmetic against explicit item removal and verifies the rule endpoint by separately enumerating all permitted three-edge paths. It rejects duplicate original-ID prompts, confirms zero exact overlap with the 96 released 4411 TRAIN prefixes, and round-trips every original-ID target with the pinned ordinary literal-roles v2 tokenizer. The guard is independent of the SQuAD grounding fit. The source procedure and task families are visible, while their instantiated prompts, order, labels and seed remain in private Wick custody. Exact checks do not establish absence of similar tasks in historical pretraining.

The private packet is under `codex-4411-recurrent.zh5StPOb/reasoning-private-v1/packet` in Wick's run store. Its members manifest SHA-256 is `4c62a42a0010a4b09329e4c6f75b979b5cc9cf465e99dd42246b24988c1340ed`. The unscored ordinary projection is `1b8ad4d02449b0cad0e41943bad2167cb4e9a060cd1055ab23b74221e8004d05`. A second private build reproduced all five packet files byte for byte. The aggregate receipt SHA-256 is `65fde0fc68541352ade9fbdd7972f66a4f74a860a2dcce46f545cd545a024c7d`. The synthetic control receipt SHA-256 is `f5e2a328ff16726fce5a47a9f489e3f17055fc83f3b75e6beb5b7133822ed41a`.

Synthetic perfect responses solved 48/48 rows and 24/24 pairs exactly through natural EOS. Fixed-original, exchanged and capped responses solved 0/24 complete pairs. The verifier rejected forged response bytes and an unqualified grade. Grading reports original-ID exactness through natural EOS, decoded content, natural stops and both-correct counterfactual pair counts by family. This bounded diagnostic remains **NOT_RUN** and supplies no general reasoning, coding, or M6 qualification.

Release is strictly after both registered 4411 paired transfer contrasts pass. The `open` and `score` commands authenticate the sealed native transfer grade and recompute those contrasts before reading the private guard. Scoring additionally pins the qualified aligned-joint artifact's exact identity. Use the ordinary wrapper and pinned stock CUDA parity with the projection at cap 32 after independent release review. Keep the oracle separate from inference and publish aggregate counts only.

```sh
v4-recurrent-reasoning-guard controls TOKENIZER NEW_RECEIPT
v4-recurrent-reasoning-guard open QUALIFIED_TRANSFER_GRADE GRADE_SHA PRIVATE_PACKET MEMBERS_SHA NEW_PROJECTION
v4-recurrent-reasoning-guard score TOKENIZER QUALIFIED_TRANSFER_GRADE GRADE_SHA PRIVATE_PACKET MEMBERS_SHA ORDINARY_CAPTURE CAPTURE_MANIFEST_SHA CAPTURE_SHA NEW_AGGREGATE
```
