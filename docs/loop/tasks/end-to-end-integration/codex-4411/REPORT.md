# [codex] Do trained recurrent reads and writes follow a changed fact?

Lab: codex. Order: [Signed experiment](ORDER.md). References #26 and #176.

## What did not work

[codex] All five ordinary checkpoints answered zero of the 24 changed-fact TRAIN pairs correctly on both versions. Each solved zero of the 24 articles across both questions and both versions. Joint training and training with exchanged answers recovered the same two unaffected replies. The registered two-additional-article requirement failed against both frozen and exchanged. The 50 transfer articles, the human-chat guard and the reasoning guard stayed closed.

[codex] The signed ORDER omitted the complete native state field list, source paths and backend definitions, field-level bit replay specification, and precise serialization boundary required before a model run. Also, roadmap item #176 explicitly excludes new GPU qualification runs. I ran the four native fits and the count GPU build and scoring under this item. Each had a FIT and GO. Both physical paths exceeded the item scope, and the prerequisite native ORDER contract was incomplete. All their physical observations are retained as nonqualifying inventory. They supply no qualification under #176, D85 or M2. The FIT and this retrospective record cannot change the pre-run contract. The original ORDER, FIT and receipts remain available byte for byte. No mechanism status, threshold, or released model changes. [Signed ORDER](ORDER.md) · [Item scope](../../../../roadmap/items/end-to-end-integration.md#out-of-scope) · [Native-space contract](../../../../../.agents/skills/native-space-cycle/SKILL.md)

## What changed

[codex] With the tokenizer, output weights, final product-key memory and five other recurrent layers fixed, four fits trained layer-four write K/V, read Q, both, or both with the answers exchanged. Frozen used the common 4408 parent. Each fit saw the same 24 TRAIN articles, 768 updates and 20,928 supervised original IDs. The exported UORBFY04 contains the served weights and geometry. The fitter checked optimizer moments in device memory and wrote the model bytes. The recorded artifact supports cold ordinary inference; the paper trail does not establish restart from the final Adam moments. [Fitter](fitter/src/device.rs) · [Native exposure](evidence/native-deployment-exposure.json)

## Measurements

[codex] Ordinary generation used only the conversation and a 32-token cap. The columns below use the same 96 replies. A complete article requires the edited answer to switch and the unrelated answer to remain correct.

| [codex] Trained arrays or control | Natural EOS | Exact including EOS | Complete articles |
|---|---:|---:|---:|
| Frozen parent | 37 | 0 | 0/24 |
| K/V | 82 | 2 | 0/24 |
| Q | 64 | 0 | 0/24 |
| K/V and Q | 95 | 2 | 0/24 |
| K/V and Q, answers exchanged | 92 | 2 | 0/24 |

[codex] Joint training emitted 1873 on 50 replies and 1875 on 40. The same unaffected 1873 was correct twice. Relative to exchanged, the aligned fit moved the first wrong token later on one reply; 93 kept the same first-error position and two were already exact in both. On the 1870/1871 edit it emitted 1875 twice. The fifth token was the first error in each case (zero-based offset 4, expected original ID 18 or 19, observed 23). Across all 48 fixed-passage question comparisons, the opening read changed on 48 and the opening token changed on zero. [Grade](evidence/native-train-grade.json) · [Emissions](evidence/joint-examples.json) · [Matched histories](evidence/joint-matched-history.json)

[codex] At 22,000,135 deployed bytes per endpoint, aligned exact-suffix counts answered all 48 unaffected replies correctly through EOS and zero of the 48 affected replies. That is 24/24 preserved unaffected pairs, 0/24 changed pairs and 0/24 whole articles. Frozen and exchanged counts each scored 0/96 exact. Natural EOS was 0/50/50 of 96 for frozen/aligned/exchanged. Aligned counts learned the ordinary answers for the question whose fact stayed fixed. On this TRAIN roster the native joint fit recovered only two such replies. There is no observed changed-pair win here to justify adding a native fallback to the count system. The 19 identical last-64 pairs are indistinguishable to deterministic suffix counts throughout self-feeding. On the other five, the edit was visible to the maximum suffix, but both versions selected the same shorter retained key. This occurred at the opening and at the deciding digit. The native state can change on the earlier edits; use of that information is still unproved. [Count ordinary grade](evidence/count-train-ordinary.json) · [Suffix bound](count-comparison/SUFFIX-CAPACITY.md)

[codex] On the 48 affected replies, counts first erred at zero-based offset 4 on 44 and at offset 5 on four. The native joint first error arrived earlier on 46 and at the same offset with a different wrong ID on two. On the unaffected replies, counts alone were exact on 46 and both systems were exact on two. No row was exact only for the native joint checkpoint. [Paired ordinary outcomes](evidence/native-count-train.json) · [Effective suffix depth](evidence/count-retained-depth.json)

[codex] Rows 1 and 3 share the final 91 input IDs. Both references start with IDs 223, 19, 27, 27; the next required ID changes from 25 to 26. At that offset the count table backed off to four IDs, elected 27 both times and ran to the cap. The native model emitted 26 at offset 2 where both references required 27. Its election at offset 4 did change, from 23 to 21, and both replies ended naturally. This is a case where earlier information influenced generation without selecting either supported answer. The row IDs refer to the authenticated TRAIN grade in the comparison.

[codex] Both fitted families saw the matched 20,928 additional original-ID events (including 3,072 EOS). The earlier native stage-3 objective weighted EOS fourfold while counts cast one vote per event. The comparison matches original-ID event exposure and deployed bytes. Loss-weighted exposure, work performed and training scratch differ. Count runtime from dispatch STARTED to ENDED was 41m24s including validation and portable restoration, before full raw-run hashing. The three count merges took 148.29, 148.05 and 152.45 seconds. The native run covered 3h12m53s for four fits and the associated measurements. Both used the owned Wick 4090 at zero rental cost. CUDA and ordinary exact-suffix traces agreed on all 288 captures. [Replay receipt](evidence/count-train-parity.json) · [Exposure controls](count/SHEET.md)

## Checks run at the head

[codex] A fresh ZFS extraction checked 1,118 private archive members, rebuilt the authenticated TRAIN packet and reproduced the ordinary grade from the five saved artifacts. A client built from the merged carry-band loader produced the archived joint traces on two examples. The browser evidence covers local replay on specific inputs. Studio deployment, general browser chat quality and resumable optimizer state have no result in this unit. [Recovery](RESTORE.md) · [Restore receipt](evidence/native-train-restore.json) · [Merged-main client](evidence/merged-main-loader.json)

## Skills used

[codex] The native-space-cycle audit exposed the missing pre-run contract described above. The next training ORDER needs the complete state, operator, replay, update and serialization specification before execution.

## Still open

[codex] M2 grounded answer transfer, learned role and assertion binding, durable recall and useful conversation remain open. The earlier [role census](../../written-state-count-model/codex-4393/REPORT.md) found identical query windows in all 768 direct-versus-unsupported comparisons. Source selection on affirmative articles does not test copy permission after denial or quotation. The two-article follow-up described in the source-credit packet would discriminate whether removing credit from the requested versus rival source changes a complete ordinary answer. It has no physical result or training release. The ready [M2 grounded-reply training item](../../../../roadmap/items/m2-train-grounded-replies.md) (#73) provides a GPU training scope for a separately registered follow-up. The prospective native contract is on Wick at `/mnt/plexpool/uor-r4-corpus/runs/private-kv-next-order.Vn61iC75/ORDER.md`, SHA-256 `a8ef1691610707dee7dc844449c89d03d37e17e79bb44be01f277085528abf51`. It is unsigned. A predictor that ignores the edit can score 8/12 there while solving zero articles. [Feasibility and custody](reading/source-credit-feasibility/finite/README.md)

## Plain summary

[codex] At equal deployed bytes, a suffix table can reproduce every unaffected answer on this training set. Both approaches miss every changed-fact pair. Training made the native checkpoint much better at stopping after a short response. It still answered the same way when the final digit had to change. Changing the passage or question reached the internal read, but the saved model failed to select the supported answer.
