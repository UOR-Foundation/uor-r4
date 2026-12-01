# Role, fact and suffix information on the released TRAIN roster

The rule audit recomputes which focal fact is eligible from the detached occurrence labels. It requires a requested focal mention and exactly one direct matching assertion. An explicit corrected assertion does not supply a direct value. Two different direct focal values trigger abstention. The audit compares the complete independently selected source record, including its original value endpoints, against detached gold for every row. The single-factor rules independently apply only the requested-role gate or the unique-direct-fact gate.

The ceiling partitions the emitted TRAIN roster into equivalence classes. For each signature, every deterministic decision with that information alone must make the same prediction for all class members. Summing each class's largest outcome count gives the maximum number of correct rows on this roster. The role signature supplies the focal identity, relation and role label. The fact signature supplies the same identity and relation plus the unordered focal assertion types and value strings. The combined signature has both. For the suffix ceiling, the signature is the final ten original prefix IDs, including the original assistant framing. The target is either a binary answerability label or exact original value IDs with an empty outcome for abstention. The ceiling assumes nothing about a learned decision rule and does not measure transfer.

Verify the two fixture hashes on Wick and compare the aggregate bytes. The raw grade stays in Wick custody.

```bash
set -euo pipefail
f=/mnt/plexpool/uor-r4-corpus/runs/codex-4392-role-assertions.AwzItIB8/panel-dev.xIOGZJiC/fixture-v3
unit=/path/to/codex-4392
receipt=6dd163da0e6416a1fc82502eccc6e1c2137a860ece31a546371a65e6f84f388b
grade=4836856c2323ae5a699dad8cf559b1b7971391084af889a97d62d9a0629f15c8
(cd "$f"; printf '%s  %s\n' "$receipt" receipt.json "$grade" grade.json | sha256sum --strict -c -)
jq -eS --arg grade_sha256 "$grade" --arg receipt_sha256 "$receipt" \
  -f "$unit/ceilings.jq" "$f/grade.json" | cmp - "$unit/evidence/ceilings.json"
```
