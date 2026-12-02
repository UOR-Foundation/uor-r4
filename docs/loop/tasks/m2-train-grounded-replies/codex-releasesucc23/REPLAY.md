# Replaying the second-period release on Wick

The stock capture uses original ordinary-client transcripts. The release comparison uses a diagnostic writer and the same D11 integer artifact. Every candidate sees the captured prompt, genuine first reply, ordinary second reply and original declaration starts accepted by the predecessor. The capture also retains a separate source ledger and references for grading. No arm receives a release destination, expected reply or per-case pending bit.

The non-author FIT binds the prior binary, rebuilt candidate, D11, strict packet and dispatcher. The first two streams run the same unique-operand reader on different binaries and must match byte for byte. The other five streams change the lookup after the second authenticated period. The common retry policy records both attempts when it retries. The independent recount compares physically addressed value tokens through each source period and includes EOS. A missing token counts as the first error even if its reply is otherwise a complete prefix. All offsets are zero-based.

With the original sealed dependencies mounted on Wick, use a new sibling directory.

```sh
unit=docs/loop/tasks/m2-train-grounded-replies/codex-releasesucc23
root=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-releasesucc
out="$(dirname "$root")/release-lookup-replay-$(date -u +%Y%m%dT%H%M%SZ)"
bash "$unit/evidence/replay-fresh-wick.sh" "$root" "$out"
```

The [dispatch script](evidence/dispatch-wick.sh) fixes arm order. The [source recount](evidence/row.jq) reads tokens and addresses without using the candidate's success flags. The [prefix comparison](evidence/paths.jq) checks selector state and every raw step before release on each pair of corresponding attempts. Historical calibration recovered 180/576 initial and 234/576 returned exact, plus the known 162 boundary crossings. A one-address corruption kept the token and changed the prefix verdict.

The exact FIT caught a candidate reading the legacy parser's null result instead of the current reader's verified-false result on held wording. The candidate was corrected before dispatch. After dispatch the original aggregate failed on a jq predicate binding. The recovery retained every writer output and joined row, reproduced the failure and changed one aggregate counter definition. The wrapper replays that check before comparing the repaired summary. [Finite probes and exact inputs](grade/FIT.md) · [Aggregate recovery](grade/SUMMARY-RECOVERY.md)

The [pinned evidence archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/1f45d1a959d48f0024fb5e1ffb0229f1bc70ec8c/results/codex/releasesucc-20261123) contains 3,427 members and 99 source differences against the [pinned form-order base](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/56301f7a82c5ebf2f3a9b6fc78b81a8aca44052c/results/codex/form-order-20261122/writer-source.tar.zst). The 38,341,868-byte archive restored on Wick. Its downloaded Hub revision and local mirror matched SHA-256 `c2fb7eb152f7aff0b329444841048226bf1628d0d96c33ece0e0b9af0b9efdcb`. The auxiliary protection search is retained separately inside this archive, including its 48 one-turn cap failures. [Archive receipt](evidence/archive.check) · [Store readback](evidence/store-verify.check) · [Auxiliary search manifest](evidence/preservation-search.sha256)

All seven raw output streams, the joined physical grades and the aggregate reproduced byte for byte on a new sibling run using the complete wrapper. The independent token/address recount agreed with the physical grade on 5,286 case-arm attempts, including original and returned attempts. [Fresh replay](evidence/replay-final.check) · [Independent comparison](evidence/cross-check.json)
