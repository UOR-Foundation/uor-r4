# Held ordinary conversations for governing source pairs

The held panel contains 256 protocol-2, pooled fold-8 conversations across four independently written wording families and two crossed job/home fact pairs. Each family/fact block crosses admission, whether the neutral sentence precedes or follows the instruction, whether the fixed referent comes first or second in the governing clauses, requested fact order, and a three- or four-sentence ending. Two families mention the requested first role before the other role, while the other two mention it after. The two facts in each prompt share their initial value token and diverge at the next token.

An admission pair holds both governing noun slots and the quoted instruction's referent fixed. The two governing clauses exchange which noun applies and which noun is inert. The quoted request, neutral sentence and current-user declarations stay byte-identical. The fixture independently checks 128 such pairs and 64 cells matched across all four wording families. It checks the original copy start and period, the literal tokens and EOS against the 48-token cap, and that the shipping Rust proposer structurally enumerates the exact original and swapped tuples once each. Both action descriptions are also present in the same native action enumeration. This fixture uses constant legal roots to exercise enumeration without an artifact or a learned selection.

The first turn begins with the stock question. After the pre-run release, the stock reader generates its assistant reply. Binding checks the actual second prompt as the first prompt followed by that reply through EOS and the exact second-user suffix. The second stock reply supplies the same-prompt fallback comparator, including any cap in the enrolled denominator. Both supplied controls use the unmodified original fold-8 D11. The scope-swap control exchanges the affirmative and excluded byte spans on the same prompt and keeps role, ending and prompt digest fixed. The learned arms supply only role and pending on the wire. The 16 historical regressions run with no sidecar in either learned arm.

## Frozen source

Wick root is `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-governing-source-pairs/held`.

| Receipt under the Wick root | SHA-256 |
| --- | --- |
| `primary/panel-design-v1/SHA256SUMS` | `d064aa206ac7c8d171fb9cb0cb04d7625fc8db11f5e1d4eea012b0261192bf04` |
| `primary/panel-design-v1/fresh/reference.json` | `f96029e315babc6a65823eafc6dfd13034b0705b04147b183a955d625cb50bfd` |

Before the freeze, the finite mailroom fixture rejected a reference heading with three lexical words following its referent. The proposer permits at most two. The repaired heading passed on all enrolled rows before any model ran. The held author did not inspect the new TRAIN wording or implementation. The primary panel and its finite fixtures were sealed. Reserve families were not generated in this unit.

## Wick replay

Use the approved design and the bound panel digests returned by the corresponding phases. Keep sealed outputs and send any independent capture to an unused positive version. The learned arms re-use the original grader, compare and per-case capture layout so the physical rank link and writer checks can read their traces.

```sh
held=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-governing-source-pairs/held
run="$held/source-v1/docs/loop/tasks/m2-train-grounded-replies/codex-4283/held/run-wick.sh"
design=d064aa206ac7c8d171fb9cb0cb04d7625fc8db11f5e1d4eea012b0261192bf04
bash "$run" stock 1 "$design"
bash "$run" bind 1 "$design" "$held/primary/capture-stock-v1"
panel=$(sha256sum "$held/primary/panel-v1/SHA256SUMS" | cut -d' ' -f1)
bash "$run" controls 1 "$panel"
bash "$run" baseline 1 "$panel"
bash "$run" candidate 1 "$panel" "$fitted_models" "$approved_models_manifest_sha256"
bash "$run" compare 1 "$panel" "$held/primary/grade-baseline-v1" "$held/primary/grade-candidate-v1"
```

The candidate directory is supplied externally and verified against its approved `models.sha256` digest and actual enrolled artifact bytes. Source binding and ranking consume `primary/panel-v1/fresh/reference.json`. The comparison reports strict scope, authenticated original copy, complete returned output through EOS, first divergence, and matched pairs by wording family.
