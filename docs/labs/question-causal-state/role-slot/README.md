# Bind job and home to their requested sentence

The [order](../../../loop/tasks/m2-train-grounded-replies/codex-roleslot22/ORDER.md) tests which of the two existing D11 opening rows should be eligible at reply index zero. The writer reads the actual current-user turn from the strict prompt tape. It uses the inherited ASCII word and token-piece readers to locate role and ordinal spans. An explicit assignment must link a role and an ordinal in one local clause. Relative clauses joined by `before`, `after`, and `then` supply both ordinals through the connector. The candidate requires distinct roles and complementary ordinals. Missing or conflicting assignments retain the legacy opening policy and record the reason.

| Mode | Opening policy |
|---|---|
| `pending-inferred` | The sealed predecessor's opening policy and response schema. |
| `slot-bind` | Use the first role from the two addressed bindings. |
| `slot-job` | Job in sentence one and home in sentence two. |
| `slot-home` | Home in sentence one and job in sentence two. |

The `slot-*` modes use the inherited stored-row selector, including its form, history, tail, and retry lane. Each pass records `first_role.slot_binding` with `status`, `bindings`, `evidence`, `fallback`, `legacy_first`, `legacy_form`, and `effective_first`. Each binding names the role and ordinal. Evidence binds the role span, cue span, and whole clause to their half-open token ranges, token IDs, and byte offsets in the edge tokens. Legacy recognition and signals stay in `first_role`. The native winning row is `first_role.lookup.state_lookup.winner`. The actual token and physical source are `first_role.lookup.emitted_token` and `emitted_source`. The inherited `role_handoff.pending_action` continues to own the repeat bit and its reasoning spans.

## Wick calibration

Apply [writer.patch](writer.patch) to an owned copy of the sealed [pending-action writer](../pending-action/README.md). Install [instruction_role_slot.rs](instruction_role_slot.rs) as `crates/uor-r4-discrete/src/instruction_role_slot.rs`. Build the inherited direct-retry writer in release mode with `--offline --locked` and an owned target. The writer takes the same strict packet fields in each arm.

```bash
"$WRITER/target/release/direct-retry-writer" "$D11" slot-bind both "$INPUT"
./calibrate-wick.sh "$WRITER" "$PENDING_ACTION_WRITER"
./seal-wick.sh "$WRITER" "$PENDING_ACTION_WRITER"
```

[Historical calibration](calibrate-wick.sh) verified the #4182 raw and capture seals, replayed the predecessor, and reproduced archived and fresh `pending-inferred` bytes. The [calibration checker](verify-calibration.jq) verifies actual native opening winners, integer evidence slices, and pending and terminal input parity. It also verifies full pass equality when the opening role and retry lane match. All four arms produced 512 initial attempts. They shared the same 128 true, 128 false, and 256 null pending bits.

| Historical arm | Requested opener selected |
|---|---:|
| `pending-inferred` | 384 / 512 |
| `slot-bind` | 512 / 512 |
| `slot-job` | 256 / 512 |
| `slot-home` | 256 / 512 |

The Wick reader-runtime suite passed 114 tests. The two added tests exercise both mention orders, both ordinal placements, leading and medial relative clauses, missing bindings, same-slot and same-role collisions, contradictory relative order, and both fixed maps. These counts describe historical opener selection and finite reader checks.

Wick sealed the candidate on 23 November 2026 at 01:07:33 UTC under `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-role-slot/writer`.

| File | SHA-256 |
|---|---|
| `CANDIDATE.sha256` | `d6cdf1abef4445e6a9776fb18b90684343866b2865d08cb41cd3069645f2afbb` |
| `source-tree.sha256` | `13a0d90bde4e4907337ab51f9637126f3fadea212afb407394c88f2b513d8bea` |
| `calibration/calibration.sha256` | `c7bd306cadc6c360cc71be90b44a5b06f53121e3d1a1dc11eabb432acc696ca2` |
| `target/release/direct-retry-writer` | `7fd31bb028a51a4f22054e5888255d0a34cbd011fcb571b48071c3a13ef3d57a` |
