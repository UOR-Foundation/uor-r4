# Fitted original-address words recover TRAIN answers and lose unseen questions

## What did not work

[codex] Both fitted readers scored 0/23 fresh supported replies through natural EOS and 0/10 strict matched source pairs. Geometry selected and copied one correct interval, count selected zero. Geometry committed an original source on six of seven unsupported prompts, count on five. Neither reader found any of the ten human answer spans. All 23 supported originals were present in the candidate lists. [Device and cold readback](fit/DEVICE-REPLAY.json)

[codex] The balanced ordinary writer on those same prompts made no complete source copy and no exact reply. Its first wrong token was at offset zero for 21 supported replies and offset one for two. It committed no original source on the seven unsupported prompts. The geometric fit improved one original address and incurred six unsupported source commits. [Fresh balanced reference](evidence/fresh-balanced.json)

## What changed

[codex] The ordinary integer client can now select an original interval from its current user turn or explicitly suppress occurrence copying. Only an artifact with the interval envelope activates the learned path. Each checkpoint wraps the same balanced writer with 4,096 signed words. The token and geometric variants share the candidate spans, the first eight structural and lexical feature banks, the update rule and tie policy. Eight other banks index ordered token context or D11 Clifford transports. A selected interval hands its original endpoints to the exact cursor. When the source ID requires a standalone leading space, the client proceeds only if the frozen writer actually emits ID 223. The current implementation supports single-user extractive inputs and spans up to eight IDs. [Product operator](../../../../../crates/uor-r4-integer/src/discrete_d11/native_interval.rs) · [Fit registration](SHEET.md)

## Measurements

[codex] The reduced finite gate found a shared integer witness for all 2,173 target-versus-rival comparisons per arm. The larger fit used 345 of 346 TRAIN rows. One target contains an internal period at an address the frozen cursor cannot traverse. The CUDA fit gave both arms 32 passes and 11,040 update opportunities. Each fit selected all 345 eligible targets, all 124 TRAIN pairs and all four protected addresses. Permuting the labels recovered zero protected addresses. The actual geometric and count fits made 771 and 700 margin updates. The cold verifier matched 203,802 scores and 2,280 selections across six complete artifacts of 1,202,185,782 bytes each. The GPU scored native keys extracted in Rust. The client replayed the same original sites, keys and signed scores from each reloaded artifact. This experiment did not measure GPU prefix extraction or GPU autoregressive decoding. [Finite gate](fit/FINITE-GATE.json) · [CUDA and cold measurements](fit/DEVICE-REPLAY.json)

[codex] On held positive replies, geometry first diverged at offset zero in 20, at one in one, and at four in two. Count diverged at zero in all 23. Only one geometric reply copied the whole right span. It copied “nineteen” from original addresses 43–46, then emitted 73 (`g`) at offset four instead of EOS (1). The other offset-four case copied the IDs for “FireWire,” then continued to another source token (1205). The selected interval began at the correct address 11 and ended at 19 instead of 15. The delayed “10th” case emitted the correct leading space and wrong first content ID 27 instead of 19. [Ordinary comparisons](evidence/ordinary.json)

[codex] Another original interval was the strongest rival on 17 of 22 geometric positive losses and 21 of 23 count positive losses. The eight geometric route banks favored the winning rival on all 22 positive losses. The shared eight structural and lexical banks also favored that rival on 16 of them. One human case had the right start and wrong end, eight had a disjoint wrong interval and one selected NoRead. This localizes the transfer failure to source ranking as well as release. [Bank-by-bank rival replay](evidence/transfer-errors.json)

[codex] An independent model reviewer graded 25 distinct prompt/reply pairs blind to the arm, then joined those grades to 42 unsupported outputs. The fitted geometric reader produced two false factual claims, five undecipherable replies and zero visible abstentions. The fitted count reader produced three false claims, three undecipherable replies, one empty reply and zero visible abstentions. Each zero-weight reader selected NoRead on all seven cases yet still produced one false factual claim. The generated answer and the copy decision therefore have different measured failure rates. [Blinded visible-claim review](evidence/visible.json)

## Checks run at the head

[codex] On the same fresh text, supplying the true original interval yielded 21/23 complete source copies. Native release completed 0/23 replies. Adding the independent stop at a verified end yielded 21/23 exact replies, including 8/10 human and 13/13 authored positives. Two human openings required standalone space ID 223 but the frozen writer emitted 30 or 4. Both abandoned the supplied cursor at offset zero. Supplying only stop to the learned geometry and count readers yielded 1/23 and 0/23, respectively. On the matched authored pairs, giving each original prompt its partner's learned source decision yielded 0/10 paired wins and 0/13 supported exact native replies with either reader. The geometric partner reads copied on five of seven unsupported prompts, the count partner reads on all seven. [Same-prompt causal controls](evidence/ordinary.json)

[codex] The protected four preserve duplicate original source addresses. Both actual arms issued the correct full copies on 4/4 and completed 0/4 native replies. Each reference also required a period after the value. Supplying EOS immediately after that value failed 4/4 at the required period. A correct protected address is an address regression check only. [Protected comparisons](evidence/ordinary.json)

[codex] FIT independently verified the TRAIN roster, four protected cases, integer witnesses, swapped-label equivalence and blinded score tapes. The AOT build on the rented 4090 first stopped on an overly strict single-cubin assumption. No fit ran on that attempt. CUDA 12.8 produced a metadata image and a kernel image. The corrected scanner checked both, found exactly the `fit` and `replay` device entries, and passed its opcode and dependency checks. All four updates from zero repeated with identical words and stats. The lease lasted 177 seconds from creation to deletion at $0.869/hour, about $0.043 at the listed rate. Wick verified the returned package before release. [Non-author FIT](FIT.md) · [Pre-run decision](PRE-RUN.md) · [Device receipts](fit/DEVICE-REPLAY.json)

[codex] The ordinary grader rejected a forged previous token, false EOS status, an address beyond the original prompt and an invalid reciprocal pair. A source-copy score requires the committed token at the actual original address on the self-fed history. [Corruption controls](client/check-grade.sh) · [Rejection receipts](evidence/grade-rejections.sha256)

## Skills used

[codex] Native space cycle for original prompt addresses, signed-word updates, artifact identity and cold train/serve parity.

## Still open

[codex] The fresh natural positives come from withheld articles in the official TRAIN source. Their broader checkpoint exposure is unverified. Separate sources and authored positives supplied the scored TRAIN examples. Remaining milestones require useful full replies, longer-context equal-byte controls, ordinary conversations with assistant history, independent recall, reasoning and prose, and measured target-device execution. The present held result supports keeping the balanced checkpoint as the general-language reference. [Subsequent experiment and prerequisites](PICKUP.md)

## Plain summary

[codex] The same native weights that fit virtually the entire TRAIN panel also passed cold client score replay. Changing the question often changed the selected interval, yet both sides of an unseen pair were never correct together. The next study has 638 mechanically verified pairs of real questions that ask for different facts in the same passage. It can test whether learning from those reciprocal questions improves transfer before increasing model size or GPU time. [Prospective supply census](evidence/next-supply.json)

[codex] We froze a 24/7/7 article split and began semantic review on TRAIN. Three of the first eight real pairs had two answers licensed by their passage. Only one of the 149 eligible TRAIN paragraphs carried official impossible questions. Reviewing all four yielded one supported/unsupported polarity contrast, two answerable questions and one ambiguous question. This limits the next fit until additional clean negative supervision is assembled. [Supply pilot](supply/PILOT.md)
