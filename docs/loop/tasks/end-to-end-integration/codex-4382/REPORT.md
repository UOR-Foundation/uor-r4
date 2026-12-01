# The original addresses are reachable across the full turn

## What did not work

[codex] The existing 89 QuAC TRAIN pairs cannot test whether changing only the question selects a different answer. Each pair changes passage and prior dialogue and holds the final question fixed. Even regrouping all 178 rows yields zero identical histories followed by different questions. An earlier 101-pair QuAC TRAIN selection and the 3- and 76-pair CoQA TRAIN selections have the same obstruction. These rosters overlap. Their counts are separate. [Question and passage checks](QUESTION-PAIRS.md)

[codex] Exact reply text alone also misses source errors. On three direct-copy rows, a second address carries the entire reference token sequence. On another row even the correct source bytes cross a token boundary that the existing exact writer declined. This unit ran an address inventory and a separate static grader. First emitted token, natural EOS, end-to-end exact replies and unseen transfer remain unmeasured here. [Independent address join](evidence/direct-rivals.json)

## What changed

[codex] A Rust command reads ordinary role messages and reconstructs every original content token using the frozen V3 dialogue serializer. Each entry names its role, turn, absolute prefix token, token ID and original and serialized byte bounds. A second command reopens the sealed inventory and the original TRAIN references. It requires the serialized prefix and the annotated passage to join exactly. Only this grading step knows the target. The first user turn contains the source passage and framing text. The final user turn contains the question. This distinction matters in a real multi-turn client. [Instrument and reproduction](intake/README.md) · [Frozen inputs and stage identities](evidence/source-address-receipt.json)

## Measurements

| [codex] On 178 released TRAIN prompts | Result |
|---|---:|
| All content occurrences across roles | 164,572 |
| Occurrences in the passage-bearing user turn | 145,975, or 643–974 per row |
| Of these, occurrences touching the annotated passage bytes | 108,653 |
| Whole annotated byte spans covered in that turn | 178/178 |
| Directly emittable reference ID sequences | 161/178, including both sides of 73/89 pairs |
| Re-encoding required / historical writer abstained at a subtoken cut | 16 / 1 |
| Direct copies fully reachable inside the existing 192-ID opening window | 2/161, on different pairs |
| Rows with no same-opening-ID rival anywhere | 42/178 |
| Same-opening-ID rivals in the first user turn / earlier user turns / assistant turns / final question | 827 / 19 / 59 / 7 |

[codex] None of the 178 original histories had an empty passage-bearing turn. The instrument represents an empty authorized set on a finite single-question control. The 132 rivals inside the original window overlap the role counts above. In the 161 direct-copy cases, byte cover and the full token interval, including any initial spacing token, agreed on window membership for every case. [Inventory totals](evidence/source-address-summary.json)

[codex] An independent join against the earlier authenticated writer checked the exact source interval, expected IDs and EOS on every direct case. It counted 826 rival starts across all roles on these 161 rows. Of these, 554 touch the annotated passage and 194 occur elsewhere in its user turn. Even granting the reference opening ID, only 35 rows have a unique address immediately. A second reference ID makes 65 additional rows unique. One row needs 26 known IDs, and three remain ambiguous through the entire answer. This is a retrospective uniqueness calculation. The ordinary reader has only the question and history when it chooses. [Independent join](address-rivals.jq) · [Length distribution](evidence/direct-rivals.json)

## Checks run at the head

[codex] All 178 candidate prefixes reproduced the released ordinary inputs. Four finite Rust tests passed on Wick. The separate executable refused a rehashed inventory with a wrong, same-ID address, one with a changed role, an altered question, and a corrupt reference prefix. The first relative-path replay lost the summary program after changing directories and produced an incomplete run. The corrected launcher passed from the same invocation. The first independent join checked the tokens at the historical address. Review found that it also needed to compare the actual coordinates with the new grade. The corrected join refused a moved historical range with identical full-answer IDs and a planted one-count error. [Join controls](evidence/address-controls.tsv) Its aggregate reproduced from two separate intake stages. No model or GPU ran. Raw messages and per-row grades are private. The compact Wick archive was downloaded again at its immutable private store revision and every member verified. [Restore the measurements](RESTORE.md) [Control results](evidence/source-address-corruption.tsv) · [Source file pins](evidence/source-address-sources.sha256) · [Independent replay](check-address-rivals.sh)

## Skills used

[codex] The native-space cycle supplies the distinction between original input identity, a learned read and a committed output. The scope here ends at original input identity. The two frozen endpoints, writer and tokenizer remain the recorded authorities for future replay.

## Still open

[codex] The project's released SQuAD TRAIN selection supplies 130 fixed-paragraph positive/published-impossible pairs across 25 articles, and zero pairs with two positive answers at different addresses. Both sides of 114 pairs entered the previous fit. Sixteen delayed pairs were absent from that fit. Five immediate pairs have flagged negative labels. A published-impossible question has no uniquely specified conversational reply. These data can exercise source versus NoRead, with ambiguity and exposure recorded. [Exact joins and limitations](QUESTION-PAIRS.md#released-single-turn-alternative)

[codex] The next weight experiment needs two human questions that require distinct positive source addresses in the same input passage. The original pinned SQuAD TRAIN file is available on Wick. Under a separate ORDER, freeze an article/component partition and the question pairs before inspecting annotations. After sealing the pairs, check both annotated addresses and competing occurrences and report all rejected cases. Use the confirmed cases to train a question-conditioned source read, with article-disjoint transfer, a swapped-question control, NoRead on adjudicated unsupported cases, and a disabled-reader control. A single-turn result has a single-turn scope. Genuine prior-assistant transfer needs its own qualified histories. Score addresses first and then let the ordinary client commit the chosen IDs through EOS. [Earlier whole-turn false admissions](../../written-state-count-model/codex-4330/REPORT.md) · [Native capacity limit](../../written-state-count-model/codex-4333/REPORT.md)

## Plain summary

[codex] Widening the search makes every annotated answer visible in these training conversations. Hundreds of wrong locations still share the expected first token. The next improvement must come from weights that use the question to pick the right occurrence or abstain. This inventory gives that experiment a verified input and a way to detect a false success.
