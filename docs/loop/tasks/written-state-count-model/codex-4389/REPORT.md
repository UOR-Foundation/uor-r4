# A count control for learning to answer from earlier evidence

## What did not work

[codex] No pair shared all 64 original IDs available to the longest count key. A prior census found shared tails of 16–46 IDs, and one pair contains an earlier assistant utterance equal to a side's current reference. Neither a common final question nor an identical first count lookup would by itself guarantee identical later decisions. [Previous census](../codex-4388/evidence/train-pair-suffixes.json)

## What changed

[codex] The auditor re-encodes the ordinary assistant prefixes and original answers separately from authenticated TRAIN files. It checks the prefix and role digests, original A/B assignments, distinct answer openings and distinct earlier dialogues. It then inspects the retained keys of the exact 20,395,534-byte count table from 4388. It checks every possible length at which a key could still use the part of either original history preceding their shared tail. [Method and proof](README.md) · [Input verifier](audit/src/input.rs) · [Key checker](audit/src/keys.rs)

## Measurements

| [codex] Released QuAC TRAIN pairs | Result |
|---|---:|
| Same final question and distinct correct opening IDs | 89/89 |
| Same longest matching count key at entry | 89/89 |
| Same count decision certified after every common continuation | 89/89 |
| Certified pairs after excluding the pair with an exact prior assistant answer repeat | 88/88 |
| Entry decisions using four / eight original IDs | 172 / 6 of 178 sides |

[codex] The count endpoint must choose the same trajectory on each side, so it can answer both distinct openings correctly on **zero pairs** with equal decoding settings. This is a bound derived from the shipped table. There was no free-running model evaluation in this audit. The 0/222 exact historical CoQA replies reported in 4388 and the new 89 QuAC TRAIN certificates concern different populations. [Measured table support](evidence/summary.json) · [Historical comparison](../codex-4388/REPORT.md)

## Checks run at the head

[codex] Four finite key tests passed on Wick. These include an immediate extension that separates two initially identical lookups, an exhaustive small-table comparison with explicit continuations, overlong histories, and malformed serialized rows. The auditor reproduced the same 89 private rows after adding the independent ordinary-message digest check.

[codex] An independent Wick scan inverted the query suffixes and read every one of the 601,563 table records in sequence. It sealed its verdict before looking at the primary output. The two row ledgers matched on both original prefix hashes, the entry depths, shared suffix length and both certificate bits for 89/89 pairs. The private archive passed a forced revision-pinned restore. [Reconciliation](evidence/independent-reconciliation.txt) · [Restore instructions](RESTORE.md)

## Skills used

[codex] The native-space-cycle skill defines the representation and replay boundary. The certificate uses the shipping integer table parser and original serialized IDs. The next native weight experiment must preserve that ID boundary through vocabulary permutation, gradient updates and ordinary artifact reload. [Native requirements](../../../../../.agents/skills/native-space-cycle/SKILL.md)

## Still open

[codex] The next weight test is the blinded true-versus-exchanged fit described in the [method](README.md). First check the signed gradient on both coarse and fine heads through the actual GPU backward path, including a strongest third rival. Then fit both arms from the identical V4 checkpoint, keep the frozen checkpoint as a control, and grade both sides through natural EOS. A positive TRAIN result could authorize a separate disjoint transfer gate. The input changes both the passage and the assistant history. Requested versus excluded roles, denied or question-only assertions, and false claims on genuinely missing facts require independent controls.

## Plain summary

[codex] These conversations give us a fair test of whether weights can use earlier facts. Each pair ends in the same question but needs two different answers. We checked every stored pattern that could have used the earlier difference. The fitted count model has none. If the geometric model gives both answers correctly, it will have used information this count model cannot recover on that pair. We have established the test and have yet to see the geometric model pass it.
