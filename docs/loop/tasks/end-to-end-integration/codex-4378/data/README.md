# Fixed-source scope contrasts for two capture points

The 48 pairs cross 12 original QuAC public TRAIN passages, two command families per split, and both affirmative/rejection clause orders. Each pair swaps the scope words `one` and `both` in exactly two prompt token positions. Both sides share the original article, genuine completed history, first copied sentence, source authority and authenticated successor. Both prompts have the same token count and multiset.

| Split | #4376 continuation case IDs | Verb families | Pairs |
|---|---|---|---:|
| Fit | 2, 4, 6, 10, 12, 14, 16, 18 | Use / Ignore, Select / Reject | 32 |
| Reserve | 52, 54, 56, 60 | Choose / Skip, Accept / Discard | 16 |

Selection was frozen before any model inspection. The selection input was an ID-ordered projection of only the upstream continuation rows' case ID, split, article, first span and original answer. The fit panel used the first eight eligible rows in the upstream fit partition. Case 8 contained a decimal point and fell out of the simple two-period sentence screen. The reserve used the first four eligible rows in the upstream reserve partition after excluding all four sources used in #4377. The anchors were chosen as unique opening phrases within the corresponding original sections. No weights, model scores or traces were used to select the cases, assign their split, or choose the clause families.

All 12 passages and histories previously appeared in #4376. The fit verbs also appeared in #4377. The reserve separates articles, dialogue and history components, and command verbs from the scope-head fit. The official QuAC held evaluation remains unopened. The panels share task structure, scope words and prompt scaffolding, and they provide no model-fresh source claim.

## Inputs and verification on Wick

The sealed directory is `/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4378-data.R6KB3xHG/sealed`. Its outer `members.sha256` digest is `b72dc9adb51edcd8d854dea44e616d367c2f62c9f4a4d1ade27d862444988bf5`. Two fresh materializations match byte for byte, and both nested manifests verify. The independent verifier checks the original article, every completed turn, the original annotated answer, the two consecutive sentences and authority pins against the official TRAIN bytes. It reconstructs both full output ID sequences from the enrolled tokenizer and source coordinates. The independent receipt records 96/96 correct reference actions, 0/96 exchanged actions, 96/96 checks of both tape rows and 48/48 equal full-prompt token bags. Preparation executed no model.

- `cases/cases.jsonl` contains the full expected reply IDs and binds the per-case message and authenticated source fixtures.
- `cases/early-pairs.jsonl` contains the encoded dialogue through the ordinary assistant marker.
- `cases/pairs.jsonl` appends exactly the copied first sentence to each early prefix. Both tapes carry the same supervised release action and tail, starting with EOS for `a` or the authorized source successor for `b`.
- Both tapes carry the same `pair_id`, `split`, `control_family` and `affirmative_clause_first`. Pair IDs 1–32 fit and 33–48 reserve. Case IDs are 1–96 with the two pair sides consecutive.

Execute the checked-in recipe from a Wick checkout with the enrolled tokenizer build and public TRAIN inputs at their pinned locations. Provide a new output directory under the run base before verifying equality to the sealed directory.

```bash
base=/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4378-data.R6KB3xHG
unit=docs/loop/tasks/end-to-end-integration/codex-4378/data
"$unit/run-wick.sh" "$base/replay-new"
diff -qr "$base/sealed" "$base/replay-new"
(cd "$base/replay-new" && sha256sum --strict -c members.sha256)
(cd "$base/replay-new/cases" && sha256sum --strict -c members.sha256)
```
