# An authenticated is resolves one form-1223 miss. Every reply still retries.

On 192 fresh matched Wick stop/continue pairs, the authenticated assistant ` is` resolved the scoped miss for retry accounting on **384/384 first attempts**. The identical token from the first user's declaration resolved **0/384**. Every first attempt had further unresolved reads. All three policies retried every row once and returned exactly the same tokens. **288/384 first attempts and 160/384 returned replies were exact through EOS.** D11, persistent copy, the physical writer and the two supplied completion states were fixed.

| Question ending | Replies | Scoped miss resolved on first attempt, baseline / authenticated / wrong address | Retried in each arm | Exact through EOS in each arm, first → returned |
| --- | ---: | ---: | ---: | ---: |
| job | 128 | 0 / 128 / 0 | 128 | 128 → 0 |
| present | 128 | 0 / 128 / 0 | 128 | 80 → 80 |
| now | 128 | 0 / 128 / 0 | 128 | 80 → 80 |
| All | 384 | 0 / 384 / 0 | 384 | 288 → 160 |

Each arm returned 80/192 exact stops and 80/192 exact continuations, down from 144/192 each on the first attempt. Both members were exact on 144/192 pairs before retry and 80/192 after. All 384 first attempts reached EOS. Of the returned replies, 344 reached EOS and the other 40 hit the 48-token limit, all on job endings. A retry could reproduce an exact reply, as it did on 160 present/now rows. [Three-arm counts](evidence/outcomes.json) · [Every matched reply and retry](evidence/paired.jsonl)

## The first outstanding miss moves. The first wrong token does not.

**Job.** In all 128 first attempts the native own-row form-1223 pointer at slot 0 failed with `no_bound_stand` on the repeated assistant ` is`. The physical successor had already emitted token 435 from the first assistant sentence in the current answer. Using that read as alternative evidence moved the first outstanding miss one output token later, to the same form and slot as the writer selected the original user's first job-value token at address 11. After accepting the witness, each job row had 3–8 unresolved native pointer events. Across the 128 rows these were precisely 128 at value entry, 128 on the first advance and 432 during persistent copy. The first-pass copy completed correctly through its period in all 128 rows. On all 128 retries, the first error was at zero-based output offset **2**, which emitted ` s` (262) where the reference required ` is` (435). Eighty-eight of those incorrect replies ultimately reached EOS. [Remaining misses by action](evidence/remaining.json)

For the continuation in pair `p0-a0-w0-job`, the user had given “silver stadium” as the job and “silver depot” as home. The prompt contained 148 tokens. At reply offset 20 the physical read emitted ` is` from assistant address **150**, immediately after ` job` at **149**. Both witness arms emitted from 150. The authenticated arm presented 150 and the control presented 10, which also contained 435. Only 150 cleared event 7. At offset 21, address **11** supplied the first job-value token while event 8 remained unresolved. The copy released at source period **17** at offset 27. Despite the exact four-sentence reply through EOS, events 8–14 still caused a retry. Its first error was the ` s` read from address 93 at offset 2. [Row evidence](evidence/paired.jsonl)

**Present and now.** Each ending already had an earlier unresolved form-123 pointer at offset **1**, before the repeated ` is`. That miss and two later form-1223 events survived in all 256 rows. For each ending, 80 replies were exact on both attempts. Of the 48 failures per ending, 16 first diverged at offset **23** and 32 at **26** on both attempts. All were value-token substitutions at the existing release decision. At 23, for example, the alternatives were ` st` and ` de`. None moved across arms. [First wrong tokens and vocabulary pieces](evidence/wrong-tokens.json)

## Interpretation and next experiment

The native pointer entry still failed to bind. The added rule accepted an independently verified read at the same lookup for the purpose of retry. The unchanged physical output and the wrong-address control distinguish recognition of the addressed successor from mere token equality. A separate finite control verified that accepting the only outstanding miss suppresses retry, and that another unresolved miss preserves it. No fresh first pass had only the is miss.

The next job-ending test should vary retry evidence for **value entry alone, verified in-span advances through release alone, and both together**. Their union accounts for every remaining first-pass retry event on these job rows. Verify each replacement against its actual token and original-user address, reject a same-token rival and a stale cursor, and retain retry on any unrelated miss. The 128 exact first attempts bound the potential gain on this panel. Whether the combined evidence can legitimately retain them is unmeasured. Present and now have an independent earlier miss and a separate value-selection error.

## Scope and verification

The 384 ordinary two-turn conversations crossed eight new value pairs, both assignments, four wordings and all three question endings. All first assistant replies were generated by the stock Wick client, reached EOS, and were preserved in the next prompt. Stock second turns included 40 cap stops. References used 19–41 tokens inclusive of EOS. The overlap checks found no shared complete values, turns or IDs against 7,328 indexed earlier rows. Both completion states were dispatched on every opaque row before matching intent. This measures an intervention in integer artifact serving with the preceding source-entry and completion controls supplied. It establishes no training or open-ended chat gain. [FIT](FIT.md) · [Independent audit](independent/SOURCE.md) · [Replay and archive](REPLAY.md)

The independent scorer found zero exact replies with the opposite completion state. It reproduced the frozen baseline and verified the physical raw traces, including source and release, on both first and corresponding retry passes across arms. [Independent fresh counts](independent/fresh-summary.json)
