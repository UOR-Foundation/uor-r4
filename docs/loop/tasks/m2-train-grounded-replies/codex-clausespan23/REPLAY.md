# Replaying the pending-clause intervention

Start with the combined reader from [the scope and reference experiment](../codex-scopejob23/REPORT.md). The integer writer uses the original declaration addresses in every arm. The neutral sentence and the command exchange positions between matched current-user turns. The supplied address is a half-open interval of absolute prompt tokens, excluding the period. Both forced arms receive exactly the same kind of input. The binary sees an ID and two integer endpoints for each prompt. Expected intent and token tapes stay with the grader.

The [dispatcher](evidence/dispatch-wick.sh) checks the independent FIT and the ordered hashes of the predecessor binary, instrumented binary, D11 artifact, strict ordinary packet, two address streams, and runner. It calls the same mode in the three experimental arms and checks the unchanged native arm against the predecessor. Each arm starts with the same ordinary capture. To run from a staged Wick root with sealed inputs and a fresh output directory:

```sh
bash "$root/analysis/dispatch-wick.sh" "$root" "$root/grade/FIT.sha256"
bash "$root/grade/grade-wick.sh" "$root"
bash "$root/analysis/recount-wick.sh" "$root"
bash "$root/analysis/check-identities-wick.sh" "$root"
```

The independent evaluator checks original source addresses and EOS. The [second reading of raw outputs](evidence/recount-row.jq) takes consumed bits from the actual opportunity and recalculates the first mismatch from the emitted and expected token streams, including length mismatches. The [address check](evidence/locator-identity.jq) compares the observed token positions with the annotated command and neutral intervals, and compares the equivalent arms within each placement. The recount was calibrated on the previous combined raw stream. A deliberately shortened span receipt failed the address check.

The [FIT](grade/FIT.md), [physical scorer](grade/score.jq) and [per-arm reduction](grade/summary.jq) are sealed on Wick. The preflight uses the predecessor's [packet assertion](../codex-scopejob23/independent/packet.jq), copied into the restored grade directory. The 16,541,402-byte evidence archive verified byte for byte on Wick ZFS, from the pinned Hub revision and in the local mirror. It contains 3,401 files and 96 source-delta entries against the [pinned base source](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/56301f7a82c5ebf2f3a9b6fc78b81a8aca44052c/results/codex/form-order-20261122/writer-source.tar.zst). The predecessor binary, ordinary client, tokenizer, D11 and token pieces are identified by the FIT. The [final cross-check](evidence/cross-check.jq) reads the restored recount and independent grade. [Archive SHA-256](evidence/archive.sha256) · [Pinned download](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/cde09b1426e7f545b3264399cf6050663f1fc750/results/codex/clause-span-20261123)
