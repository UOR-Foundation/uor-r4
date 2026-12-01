# Earlier dialogue selected the opening on two authentic TRAIN pairs

## What did not work, first

[codex] All four original conversations still missed at token offset zero. Exchanging passages at fixed history changed the scores on 4/4 comparisons and changed the elected group or first token on 0/4. Exchanging histories at fixed passage changed the winning group and first token on 4/4. A group outside both source answer groups won every cell. None of the four authentic openings could therefore produce an exact reference reply through EOS. The new run decoded one token. The [earlier full-reply run](../codex-4366/REPORT.md) measured natural EOS and exactness on the originals.

[codex] A separate calculation on the sealed original scores gives an upper bound for a simple repair. Even allowing an independently chosen integer bias for each of 64 groups, shared across prompts, at most 2/4 correct groups and 0/4 correct first tokens can win with the fine head fixed. This holds for the frozen, ordinary-trained and added-margin checkpoints, under strict or native tie order. The four active reference-token deficits against the best admissible token in their own groups are 2,564, 6,717, 3,224 and 8,009 Q15 units. The bound applies to additive offsets on the recorded rounded scores. Learning changes to the prompt state or fine scores is outside that bound. [Certificate and reproducible calculation](certificate/README.md) · [Results](certificate/result.json)

## What changed

[codex] We reused the original step-3334 added-margin checkpoint, with its original vocabulary, memory, integer transition, writer and tokenizer. Each pair has the same final question under all four inputs. We independently crossed the article package and the complete earlier dialogue before running the ordinary token-by-token state transition. AA and BB are the authentic records. AB and BA are interventions with no assigned reference answer. The protocol preserves the earlier assistant turns, their EOS tokens and the final assistant marker. [Frozen sheet](SHEET.md) · [Input identities](evidence/intake.json)

## Measurements

[codex] A and B denote the origins within a pair. G is the integer coarse score of A's source group minus that of B's. The two gaps compare the candidates with the strongest of the other 62 groups. Negative gaps mean that group beat the respective candidate.

| Pair | Passage | Earlier dialogue | G | A gap | B gap | Winning group | Ordinary first ID | Reference first ID |
|---|---|---|---:|---:|---:|---:|---:|---:|
| 33 | A | A | +22,975 | −1,761 | −24,736 | 0 | 223 | 379 |
| 33 | A | B | +23,023 | −1,813 | −24,836 | 3 | 287 | — |
| 33 | B | A | +22,660 | −1,993 | −24,653 | 0 | 223 | — |
| 33 | B | B | +23,100 | −1,715 | −24,815 | 3 | 287 | 3712 |
| 120 | A | A | −25,494 | −29,314 | −3,820 | 0 | 223 | 2999 |
| 120 | A | B | −26,027 | −29,838 | −3,811 | 3 | 287 | — |
| 120 | B | A | −25,228 | −29,195 | −3,967 | 0 | 223 | — |
| 120 | B | B | −25,967 | −29,856 | −3,889 | 3 | 287 | 3821 |

[codex] With the byte tokenizer, ID 223 emits one space and ID 287 emits a leading space followed by “The”. For pair 33 the preference stayed with A's group 2 over B's group 17. For pair 120 it stayed with B's group 6 over A's group 39. Passage A minus B at histories A and B changed G by +315 and −77 for pair 33 and −266 and −60 for pair 120. History A minus B at passages A and B changed G by −48 and −440 for pair 33 and +533 and +739 for pair 120. The interactions were +392 and −206. Each factor changed the source-group margin in every comparison, and none reversed its sign. The strongest third group determined the actual output. [Cell-level scores, ranks and interactions](evidence/contrast.json)

[codex] On pair 33 a strict two-way election using only group offsets would require the same difference to be at least −22,974 and at most −23,101. Pair 120 has 472 admissible strict differences between its two groups. Offsets of 29,385 for group 39 and 3,890 for group 6, with the rest zero, elect both correct groups on pair 120 against every other group. Even this label-informed solution misses both reference first tokens at the fine election.

## Checks run at the head

[codex] All eight GPU openings matched the independent native integer transition and a repeated blind launch. The separate elected-fine diagnostic preserved the emitted token and transition. The sealed historical physical calibration matched byte for byte. On all four originals we matched all 64 coarse scores, all 64 elected fine scores, the elected slots and first ID from the previous independent 4090. The static grader independently recovered group and token identities from the checkpoint permutation. The fixtures exercised stable ties and refused a corrupt original score, a changed marker or prefix, a wrong source ID, an incorrect fine tie winner, hybrid answer labels and shifted source boundaries. [Physical check](evidence/physical.json) · [Original comparisons](evidence/originals.json) · [Grader](grade/README.md)

[codex] Eight fresh ordinary CLI processes on Wick reproduced all eight complete tokenized prefixes, first emitted IDs, exact stdout bytes and cap stops. The frozen writer and model bytes are the same in both paths. The archived dispatch requested a 0.5-hour lease, which would cost an estimated $0.4345 at the recorded offer of $0.869 per hour. The provider ledger records 121 seconds, an estimated $0.0292. The sealed packet and cold receipt agree on the cold verifier ELF digest. The pre-run release pins the verifier source and launcher, and pre-run binding of the built ELF digest remains unverified. The local provider adapter briefly became unavailable during result retrieval. Rebuilding it recovered the original completed job, and all retrieved hashes verified before deletion. [Cold check](evidence/cold.json) · [Rental record](evidence/compute.json) · [Independent release](FIT.md)

[codex] The 632,033-byte private archive was force-downloaded at its immutable revision and all 90 members verified. A separate extraction from Wick ZFS also passed the byte checks. It includes the raw physical rows, ordinary client traces and the exact reader and cold verifier. [Restore receipt](evidence/restore.json) · [Replay instructions](RESTORE.md)

## Skills used

[codex] The native-space cycle identified the same serialized integer model, causal transition and winner selection at training-artifact readback and ordinary serving. This unit replayed an existing artifact. Its native parity evidence covers the measured serving prefixes.

## Still open

[codex] These are two previously studied TRAIN pairs. The article includes the title and section, and changing either input can also change sequence length, positions and wording. The experiment identifies which input exchange changed the choice. It cannot identify a semantic feature, a specific memory slot, or a general history preference. The hybrids have no agreed answer. No model parameters changed, and no fresh dialogue or browser quality milestone was scored.

[codex] The next weight-learning comparison should train on authentic pairs where the passage determines different correct openings under a shared question and matched earlier dialogue. Keep both references valid, match or counterbalance prefix length and turn position, and select the pairs before consulting the model. At the same dose, give both arms the existing full-answer/EOS updates and per-example coarse and fine rival terms. Add an integer paired margin to just one arm to reward the right assignment across the two prompt states. Keep the ordinary writer fixed. Require the correct first ID for both members after checkpoint reload, then measure self-fed first mismatch and exact replies through EOS on untouched source families. One-sided improvements in rank do not pass this gate. This addresses whether training the native weights can turn the observed passage signal into a useful decision.

[codex] The separate equal-byte comparison still needs a compact count reader, matched exposure and a fresh source-disjoint near/far panel. The compact V3 reference has 30,535,717 bytes of deployed assets including the tokenizer and historical bundle manifest. The older D11 count trunk by itself is 86,536,132 bytes. Using it unchanged would confound the byte comparison. This unit supplies no count-versus-state quality estimate. [Compact checkpoint study](../codex-4361/REPORT.md) · [Milestone](https://github.com/UOR-Foundation/uor-r4/issues/2030)

## Plain summary

[codex] The model can register a change in the passage. On these conversations its earlier dialogue determined which of two generic openings it emitted. Correcting that requires training a context-sensitive decision and winning both parts of the ordinary writer. The present experiment measures a failure at the first emitted token.
