# ORDER: Repository preparation admission correction

Lab: codex. Item: [infra-loop-harness](../../../../roadmap/items/infra-loop-harness.md). Base: `d9d21934ff2dc7cb18f81b7f71f1b091b1d380b7`.

## Goal

Complete the documentation-only repository preparation in [PR #4670](https://github.com/UOR-Foundation/uor-r4/pull/4670), using the existing loop maintenance umbrella for admission records. References [#2028](https://github.com/UOR-Foundation/uor-r4/issues/2028). The seven-file preparation is already in the PR; its policy check found these two admission records missing. This corrective order is written before the admission-record correction, not represented as an order preceding the earlier commits. The earlier history is preserved.

## Files in scope

Retain the seven previously qualified preparation blobs:
- `GOVERNANCE.md`
- `SECURITY.md`
- `docs/README.md`
- `.qortara/.gitignore`
- `.qortara/ledger.jsonl`
- `.qortara/shadow.jsonl`
- `docs/architecture/repository-boundaries.md`

Add only this ORDER and its REPORT. The existing umbrella item's maintenance scope does not explicitly enumerate the preparation paths; this is a bounded Foundation repository-preparation request, not a change to that item or a claim of its completion. Preserve the existing scope advisory and other gate outcomes.

## Cancel probe

Before changing the PR, read back its head `be8a075ece2d80bd8cb5511b1fc8e83f04436880`, main `d9d21934ff2dc7cb18f81b7f71f1b091b1d380b7`, and the previously qualified tree `757f9afba8f2a5b42cd1090329bcd103e701186b`. Stop if any drift, an owner-only path is in the diff, the preparation bytes differ, or an additional path beyond the admission pair is required.

## Done when

The revised PR contains the same seven preparation blobs and exactly these two admission files; the three preparation surfaces pass structural validation; the existing PR policy verdict is pass, the applicable PR checks pass, and the fresh-context exact-head review is recorded. Use the established merge queue only after those conditions. Verify actual merged main and keep general product/release qualification separate.

## Stop and ask if

Any product, model, training, workflow, release, scanner, credential, owner-only policy, new issue or roadmap change is needed, any check would require broader CI or deployment, or the exact candidate has drifted.
