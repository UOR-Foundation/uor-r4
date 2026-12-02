# [codex] S23 · Where the requested fact controls the read and the reply

## Frozen checkpoints

The Wick 468 checkpoint reproduced 233/256 complete answers and 105/128 complete question pairs on its original exposed panel. The Mac ordinary client reproduced every archived reply and stop. On S23, both checkpoints ran on the same synthetic passages with explicitly supplied facts and ordinary per-turn user messages. The runner received token IDs only. Offline evaluation tracked the original source occurrence at every emitted step. The independent ordinary-client executable reproduced all 384 fresh active reply traces and stop reasons, including capped replies.

Each task has 96 questions per checkpoint. A context contains two questions on identical facts; a reciprocal read means both questions prefer their requested value over the competing value at the ordinary answer boundary. A complete pair requires two accepted byte-exact generated answers and natural EOS. A fully crossed article/form/load cell adds both factual assignments and both source orders, eight successful questions. Each task has 48 contexts and 12 fully crossed cells, covering three underlying articles.

| Checkpoint and task | Reciprocal reads /48 | Complete answers /96 | Complete pairs /48 | Fully crossed reads /12 | Fully crossed answer cells /12 |
|---|---:|---:|---:|---:|---:|
| NCQ, two people carrying different objects | 1 | 10 | 0 | 0 | 0 |
| NCQ, one person's job and home | 0 | 0 | 0 | 0 | 0 |
| Wick 468, two people carrying different objects | 4 | 15 | 0 | 0 | 0 |
| Wick 468, one person's job and home | 34 | 36 | 7 | 3 | 0 |

All source-removed replies scored zero exact in each checkpoint's 192-row comparison. There were 16 distinct question-only inputs shared across the matched permutations. The two tasks share the value vocabulary. Some arbitrary values are unusual jobs or homes by construction. The checkpoint contrast includes architecture flags, training exposure and weights. It establishes behavioral differences on matched prompts; these two checkpoints alone cannot identify which training difference caused them. [NCQ audit](evidence/baseline/ncq-audit.json) · [Wick audit](evidence/baseline/wick-audit.json) · [Ordinary CLI parity](evidence/ordinary-client/wick-receipt.json)

A second comparison held the question and fact order fixed and exchanged the two target values. Each score below requires success on both assignments. This tests whether the answer follows a change in the facts. The earlier reciprocal comparison tests whether switching the question changes the selected value in the same passage.

| Checkpoint and task | Preferred the requested value in both assignments /48 | Completed both changed answers /48 |
|---|---:|---:|
| NCQ, two people | 23 | 3 |
| NCQ, job/home | 24 | 0 |
| Wick, two people | 26 | 5 |
| Wick, job/home | 39 | 11 |

[Matched fact exchanges and donor-transfer counts](evidence/probe/donor.json)

## Memory load and literal cues

| Wick condition | Two facts: pair read /12 | Four facts: pair read /12 | Two facts: complete pairs /12 | Four facts: complete pairs /12 |
|---|---:|---:|---:|---:|
| Actor, literal name query | 2 | 2 | 0 | 0 |
| Actor, paraphrase | 0 | 0 | 0 | 0 |
| Slot, literal role query | 11 | 10 | 0 | 0 |
| Slot, paraphrase | 7 | 6 | 7 | 0 |

Literal questions repeat the source key followed by punctuation. This exposes whether competition and read selection work when the query names the key explicitly; it supplies no address to the reader. The slot paraphrases change the lexical cue. Actor paraphrases necessarily retain the individual's name. The four-fact condition inserts both distractors between the two target facts and reverses the whole sequence for the opposite order. Increasing load also increases sequence length and the distance between facts. With a matched Wick paraphrased home question, the ordinary two-fact reply was “ glove.” with EOS, while adding two distractors changed the reply to “ waffle.” with EOS. Seven of twelve complete paired contexts at load two fell to zero at load four, while six read pairs still passed at load four. [Raw records](evidence/baseline/wick.jsonl)

## Native causal intervention

On Wick job/home, we kept the recipient's stored facts fixed, transplanted the other question's recurrent state after its suffix, then replayed all six remaining recipient tokens through the answer boundary. Among 68 rows where the unmodified questions preferred different members of the two target value addresses, the transplanted state reproduced the opposite question's preference on 68/68. The two suffixes were matched by their role in the question. In 26 of these 68 comparisons their absolute positions differed by four tokens. Where the unmodified questions had different opening tokens, the first emitted ID followed the opposite question on 89/90. At the earlier cue, using the opposite question's state reproduced its preference in 55/68 and its opening token in 65/90. Using an unrelated article's state at the same cue position reproduced that same opposite-question preference in 3/68 and its opening token in 1/90. The unrelated control was performed at the cue. Native no-op interventions matched the baseline sparse choices, votes, cursor and first token. Swapping the two physical value keys reversed their relative margins as required. Across both tasks on NCQ this never changed the opener, even as every targeted relative margin reversed.

The two-person task shows a different limitation. Holding the full final candidate memory fixed for a diagnostic read, taking the query just after the requested name and addressing the two value positions with keys captured at their source names recovered 28/48 reciprocal contexts on Wick and 29/48 on NCQ. At their ordinary read boundaries they scored 4/48 and 1/48. The diagnostic survived assignment and order swaps in 4/12 and 6/12 fully crossed actor cells respectively. At the question punctuation with the ordinary keys, both checkpoints scored 0/48. The analysis supplied name and value locations and could exploit the repeated name. Those placements cannot be used by a deployed reader without showing how it locates and maintains them from tokens. On Wick slots the same early diagnostic reached 8/48 compared with 34/48 under the ordinary read, so moving the read earlier globally would lose established behavior. [Raw NCQ interventions](evidence/probe/ncq.jsonl) · [Raw Wick interventions](evidence/probe/wick.jsonl) · [Independent reconstruction](evidence/probe/summary.json)

## Reading through token generation

The requested value ranked first among all visible entries on 47/96 Wick slot rows. Only 35 of those 47 yielded a complete answer. In one literal job question the swapped-in value “glove” ranked first and received a native source vote of 29,820/32,768 with a copy gate of 24,240/32,768. The client emitted “ Got it.” and EOS. The opposite case matters too. On NCQ, all ten exact actor replies began with zero requested-source mass. The correct source contributed a positive copy vote later, when its value was emitted. This occurred for ten of the fifteen exact Wick actor answers as well. The temporal observations establish when a source vote was available. Only a vote removal and unchanged competing state at the same step could prove its necessity for a particular emitted word.
