# Research architecture and evidence boundaries

Status: implemented

Source inventory observed at `d9d21934ff2dc7cb18f81b7f71f1b091b1d380b7`. This status describes existing source boundaries, not a new design approval, claim of correctness or qualification.

This tree contains historical research implementations and evidence. The linked active research line may be external; measured claims must be bound to the actual revision and experiment. The repository is not a shipped product.

| Boundary | Existing owning source |
| --- | --- |
| Research model and pipeline | [docs/model/architecture.md](../model/architecture.md), [docs/model/pipeline-map.md](../model/pipeline-map.md) |
| Discrete and integer implementation | [crates/uor-r4-discrete](../../crates/uor-r4-discrete), [crates/uor-r4-integer](../../crates/uor-r4-integer) |
| Historical and current research record | [docs/research/JOURNAL.md](../research/JOURNAL.md), [docs/r4-line/README.md](../r4-line/README.md) |
| Claim and rule-source control | [docs/harness/owner-paths.json](../harness/owner-paths.json), [docs/harness/rule-sources.json](../harness/rule-sources.json) |
| Research admission | [CHARTER.md](../../CHARTER.md), [VERIFICATION.md](../../VERIFICATION.md) |

Follow the existing [verification map](../../VERIFICATION.md) and [repository governance](../../GOVERNANCE.md). Record exact-revision tests separately; this page does not change product gates.
