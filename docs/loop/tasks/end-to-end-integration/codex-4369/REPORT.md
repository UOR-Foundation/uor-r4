# Paired native weight update moves both score gaps on a finite fixture

## What did not work, first

[codex] Both synthetic openings remained wrong at offset zero after the update. The zero-gain and active trained checkpoints each emitted IDs 16 and 308 for reference IDs 1410 and 712. Neither reference group won. The test scores only the opening. The first-token misses preclude exact reference replies on these inputs, but we did not decode full responses or measure their EOS behavior. These prompts were deliberately constructed as a gradient test. They provide no estimate of chat quality or transfer to new wording.

## What changed

[codex] The existing coarse and conditional fine strongest-rival terms stayed active in both arms. A new integer training term rewards the correct assignment of opposing reference groups to the two native prompt states. It reads the existing deployed group scores and changes only the backward pass. The old scoring path supplies an independent prepass at the same checkpoint. Both training blocks verify their own live score words before the wrapper accepts the staged gradients. A rejected half-pair cannot commit to AdamW. The extra prepass consumes compute and working memory. Speed and largest supported batch remain unmeasured. [Source and controls](SHEET.md) · [Kernel](kernel/README.md) · [Runner](wrapper/README.md)

## Measurements

[codex] On a single sm_89 RTX 4090 the frozen parent had reciprocal gap −25,803. One baseline update took it to −22,698. With the additional paired term it reached −20,919, a gain of 1,779 over baseline after checkpoint serialization and reload. The prefixes, six supervised labels, original optimizer settings and dose were matched. The parent and both reloads retained the original integer writer. [Physical receipt](evidence/finite.json) · [Independent recalculation](evidence/comparison.json)

| Fixture target ID | Parent own-minus-partner gap | Baseline after reload | Paired after reload | Gain over baseline | Baseline / paired first ID |
|---|---:|---:|---:|---:|---|
| 1410 | −6,297 | −5,063 | −4,595 | +468 | 16 / 16 |
| 712 | −19,506 | −17,635 | −16,324 | +1,311 | 308 / 308 |

[codex] The active term changed 453,125 gradient words versus the strongest-rival-only baseline, and produced a different checkpoint hash. Neither active opening clipped. The separate saturation control clipped both affected gradient words in both rows. With pair gain zero, all 15,130,880 gradient words, weights and entries of each of the two optimizer moment buffers matched the old path, along with the serialized checkpoint. Matched forward workspace contained 116,736 words. Six planted invalid witnesses refused before AdamW, including a one-word score perturbation and a shifted opening. The inactive hinge preserved the complete gradient. These measurements cover two short finite sequences at dimension 512 and six layers.

## Checks run at the head

[codex] The kernel was built ahead of time on Wick without using its occupied GPU. Its integer-only disassembly scan passed. The original writer and AdamW disassembly sections matched the historical binary byte for byte. UBSan host arithmetic tests and the native-space contract passed. The signed-off device input manifest and independent pre-run decision precede physical execution. The device job exited zero. The rental was deleted after 64 ledger seconds at $0.869/hour, approximately $0.0154. The 26,568,167-byte archive passed a forced private restore of all 36 members and a separate verified Wick ZFS backup. [FIT](FIT.md) · [Release](GO.md) · [Compute](evidence/compute.json) · [Restore receipt](evidence/restore.json)

[codex] To reproduce the static check, run `jq -e -f verify-finite.jq evidence/finite.json`. Restore the private archive at the revision in the receipt, check its outer SHA-256, extract it in a fresh directory, and run `sha256sum --strict -c PACKET.sha256` from its root. The archive holds the exact ELF, AOT binary, parent checkpoint, launcher and unabridged physical logs. The runner reconstructs fixture targets deterministically at the registered parent. Per-step product-key memory slot IDs inside training are outside the observed ABI. Exact checkpoint hashes are retained for the synthetic updates; the archive includes the parent and replay tools rather than two additional output checkpoints.

## Skills used

[codex] The native-space cycle bound the signed gradient to the native coarse state, integer optimizer, lossless checkpoint format and ordinary integer token selection.

## Still open

[codex] The paired loss needs a separately registered human-source training comparison. At margin 256 it would fire on only one of the two older genuine pairs at the original checkpoint. The other pair already has D = +480 even though both reference groups and first tokens lose globally. Both sides must beat the strongest eligible group and win within their own group after reload. Record the change in each margin and each emitted ID. Do not select a dose by inspecting held answers. The researcher-authored biography labels are excluded from training and grading under the charter's no-neural-teacher and no-neural-grader rule. [Recalculated historical gaps](evidence/historical-gaps.json) · [M2](https://github.com/UOR-Foundation/uor-r4/issues/2030)

## Plain summary

[codex] The new signal reaches the native weights. It moved both planted examples toward their intended answers on a short controlled update. It still missed both first tokens. Long-context training, independent real replies through EOS and ordinary-client quality remain open.
