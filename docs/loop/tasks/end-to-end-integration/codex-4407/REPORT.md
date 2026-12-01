# [codex] Three training phrasings recover one unfamiliar question and zero held fact reversals

## What did not work

[codex] No checkpoint followed both values through natural EOS on any of the eight held fixed-question fact pairs. All three also scored 0/8 for getting both answers right even through the first distinguishing token. The diverse arm completed one new question on the original facts. It correctly gave the founding year as 1891. With the same question and the two dates exchanged it generated 18914 and stopped. The expected year was 1873. Its first error was the third digit, original-ID offset 3 counting the leading space, where ID 27 won over the required ID 25. The same digit was supported by the original passage and wrong after the edit. [Per-pair original-ID outcomes](evidence/ordinary.json)

## What changed

[codex] Started three ordinary clients from the same 21,734,468-byte native architecture. The frozen client used the original checkpoint. The two trained clients differed only in the saved output weights and dependent checksum. Both arms saw 18 answer positions, counting EOS, three times per sweep for 256 sweeps. The repeated arm saw the same question at each repetition. The diverse arm saw three versions of that question over the same original passage facts. It had the same ordered target stream and 13,824 supervised token presentations. The question wording was the experimental variable. [Pre-registration](SHEET.md) · [Pre-run review](FIT.md)

[codex] Four questions refer to two facts in each of two previously opened source passages. An independent editor wrote two additional held phrasings per question. For each question the factual twin keeps that wording and exchanges only the two values in its passage. Both year values use the same first three original IDs. The first distinguishing year token therefore occurs at zero-based offset 3. The national-rank values first differ at offset 0. The date passage uses neutral chronology on both sides. The 8 primary paired observations come from 2 passages. [Panel construction](panel/README.md) · [Held editing](held/README.md)

[codex] Before the scientific fit, a new integer-only fitter reproduced the earlier 14 planted and authentic products on physical Wick. All 1,600 instruction slots in its loaded cubin passed the instruction scan. The prior cubin triggered the detection control. The new full checkpoints use the same client, writer, token admission, carry and memory as the frozen parent. The repeat validates this fitter on the recorded cases. [Differential and custody](V4-DIFFERENTIAL-EVIDENCE.md)

## Measurements

| [codex] Native checkpoint | Canonical questions, original facts /4 | Training editor’s alternate wordings, original facts /8 | Independent held wordings, original facts /8 | Edited facts, all wordings /12 | Both complete on a held fact pair /8 |
|---|---:|---:|---:|---:|---:|
| Frozen | 0 | 0 | 0 | 0 | 0 |
| Repeated canonical wording | 4 | 0 | 0 | 0 | 0 |
| Three training wordings | 3 | 6 | 1 | 0 | 0 |

[codex] Only the diverse arm saw the training editor’s alternate wordings during fitting. All eight new wordings were withheld from both fitted arms. On the original facts the diverse arm moved one first error to a completely correct reply relative to frozen and moved two earlier. Of its seven remaining errors, six were at the first ID and one at the second. Across the 12 edited-fact replies, its first error was at offset 0 in nine, offset 1 in one and offset 3 in two. No fitted arm earned the primary grounded-transfer result. [Grader](panel/src/grade.rs) · [Complete results](evidence/ordinary.json)

[codex] With the true previous answer IDs supplied, the supported ID won 6/36 held original-fact positions for the parent, 10/36 for repeated and 22/36 for diverse. The 12 edited-fact replies yielded 7/54, 17/54 and 25/54 conditional wins respectively. On free generation the diverse arm lost five of its seven held original first errors at the coarse election and two at the fine election. On all 12 edited replies the first failures split seven coarse and five fine. At every first error the observed conditional winner and state matched ordinary generation on the actual preceding IDs. [Election diagnostics](evidence/elections.json)

[codex] A supplementary analysis compared the original and edited fact states at each question’s first distinguishing ID, after the same preceding answer IDs. Both heads changed 1,023–1,024 of their 1,024 words on every one of 12 comparisons. Both recurrent-state fingerprints changed on every pair. For a given prompt and target prefix, the feature words and state fingerprints matched across all three checkpoints at all 144 boundaries. The repeated arm changed its conditional winner on five pairs and elected the correct target on both sides of one canonical pair. The diverse arm changed its conditional winner on three pairs and elected both targets on zero. These changes establish that the passage edit reaches the readout on this panel. They do not establish that the representation reliably encodes the requested binding. [State comparison](state/README.md) · [Checked readback](evidence/state.json)

[codex] Both fits changed all 32 unrelated ordinary guard replies relative to the parent. Natural EOS was 6/32 frozen, 20/32 repeated and 16/32 diverse. These open-ended replies were not human-rated; the experiment supports no prose-quality conclusion. Each fitted checkpoint used 54 positions for 256 sweeps. All 54 repeated positions had a unique winning target at both elections after the final sweep. The diverse arm ended with 51/54 and reached a maximum of 52/54. The wider wording distribution was harder to fit at the matched budget. [Fit measurements](evidence/fit.json) · [Guard counts](evidence/ordinary.json)

## Checks run at the head

[codex] Wick’s project-owned RTX 4090 completed the capture from 11:13:36 to 11:19:35 UTC. The two fits took about four seconds together at the recorded one-second resolution. The balance includes source-feature capture, ordinary-client generation, independent stock CUDA replay, audits and grading. Three checkpoints generated 192 ordinary replies, with 4,453 state boundaries verified. Rental cost was zero. The sealed raw archive contains 6,344 checksum-verified files and was extracted again on ZFS. Only compact public evidence was copied to the laptop and summary store. [Parity](evidence/parity.json) · [Restore](evidence/restore.json)

## Skills used

[codex] Applied native-space-cycle to the saved integer state, identical ordinary/physical transitions, integer-only fitter and field-by-field checkpoint audit. Full cross-device qualification of a useful model remains open.

## Still open

[codex] Change the training evidence next. Wording diversity alone did not make the correct output follow the edited facts. Both fits only ever saw one assignment of values to slots. At equal target-token exposure, compare diverse wording over one assignment with diverse wording over both assignments, with both candidate values equally likely under each question in the crossed training arm. Require complete replies and a correct flip under independently authored held wording, and reserve additional passage material or value combinations to expose memorization of the small set. Preserve the present fitter, writer, natural EOS and free-client checks. Include learnability on crossed TRAIN pairs. If the output weights cannot fit both factual directions even there, test a learned question-conditioned read from the native fact state with the trunk/readout controls. The evidence supplies no reason to add a wording-specific writer or extend GPU training indiscriminately. M2 remains open.

## Plain summary

[codex] Training several wordings helped the model answer one new version of a question. When the fact in the passage changed, even that success disappeared. Train the contrast between the two facts directly and test it on unused wording and passage material.
