# [codex] Question-conditioned weights on Wick

[codex] All four fits changed the signed 65,640-byte attachment. On seven articles reserved within the already opened training corpus, neither aligned seed recovered a complete two-answer or mixed pair. Neither aligned seed chose the correct occurrence on any of the four historical same-token controls. The registered criterion for a fresh readout failed. Both targets of every natural two-source pair remained in the candidate field before the source decision.

| [codex] Arm | Fit both sources / 70 | Fit source + NoSource / 48 | Internal individual sources / 46 | Internal strict NoSource / 12 | Internal both sources / 17 | Internal source + NoSource / 12 |
|---|---:|---:|---:|---:|---:|---:|
| Zero | 0 | 0 | 0 | 0 | 0 | 0 |
| Aligned 441600 | 28 | 16 | 4 | 0 | 0 | 0 |
| Exchanged 441600 | 0 | 0 | 1 | 0 | 0 | 0 |
| Aligned 441601 | 30 | 13 | 2 | 0 | 0 | 0 |
| Exchanged 441601 | 0 | 0 | 0 | 2 | 0 | 0 |

[codex] On the internal unsupported rows the aligned seeds elected a user source 9/12 and 8/12 times. On the remaining unsupported rows they deferred due to an inconclusive election. Neither seed produced a strict positive NoSource win. Source selection alone cannot establish that the visible reply asserted a false claim. On all four duplicate controls both aligned heads chose a third site whose token was different from the two genuine candidates' shared token. Labeling the failure as a swap between the two genuine occurrences would misidentify it.

[codex] In a comparison restricted after capture to the two correct passage actions, both intended actions outscored their partner on 6/17 and 3/17 two-source pairs and on 1/12 mixed pairs for each aligned seed. With every rival included those totals fell to zero. Some failures therefore occur even in the two-action comparison; other originally correct orderings are lost among third sites or to the decision threshold. A forced two-choice read would conceal both effects. [Full physical grading](cold/grade.json)

[codex] The finite 4090 test took 108 ms and compared all raw scores in the fixture, the original addresses, the signed training words and a byte-identical 65,640-byte attachment. Four physical training arms each charged 1,888 positions, comprising 1,504 source and 384 NoSource targets. Every epoch retained the full field for a total of 245,704 candidate scores per arm. Training took 23.72 s and separate physical cold capture 23.64 s elapsed, including authenticating and loading the common P4 model. The reader used the two original matched schedules. The full language writer stayed frozen. No rental or fresh material was used. [Finite result](finite/result.json) · [Fit](train/result.json) · [Blind physical capture](cold/result.json)

[codex] The custody archive codex-4416-source-custody.chuetFhW on Wick ZFS contains the exact source and the five-file ordinary-client patch. All 993 original and restored files matched byte for byte. A clean patch replay reproduced all 439 ordinary client source files and the matched oracle tree. [Archive receipt](source-custody.json)

[codex] An independent Rust reducer reproduced all 1,490 cold case-and-arm records. On the 34 individual internal rows belonging to two-source pairs, a third source scored strictly above the intended site on 31 rows at seed 441600 and 33 at 441601. On the 24 individual mixed-pair rows the corresponding counts were 23 and 23. Among the duplicate controls, one aligned head selected positions 27, 9, 9 and 27, and the other 40, 8, 8 and 40. None selected either eligible occurrence at 19 or 36. [Rival and threshold recount](cold/independent-recount.json)
