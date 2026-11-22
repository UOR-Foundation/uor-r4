# Which source finishes the repeated job value?

Reading the first value token from the earlier assistant sentence moved the first error one token later on every fresh first attempt. It produced zero exact replies. Reading the identical token from the original user fact produced **256/384 exact replies**, both before and after retry. All 128 remaining failures were on questions ending in “job”. On the first attempt their next lookup read the original user value address a second time. On retry their opening sentence failed before the value decision.

## Exact replies through EOS on Wick

The panel had 384 fresh two-turn conversations, 192 matched stop/continue pairs and 128 replies per ending. The preceding assistant job and authenticated is reads, form carry, D11, downstream writer and verified-retry policy were held fixed. “Native” means the ordinary first-value lookup after the authenticated is. The supplied arms name two physical reads at that one lookup. Neither changes later cursor handling. Every arm retried all 384 intent-matched prompts. Both members of a pair must match the independent gold through EOS to count as an exact pair.

| Value source policy | Exact first → returned / 384 | Stops exact first → returned / 192 | Continue exact first → returned / 192 | Both exact first → returned / 192 | Reached EOS first → returned / 384 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Native lookup | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 128 → 128 |
| Supplied assistant successor | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 128 → 128 |
| Supplied original user job-value address | 256 → 256 | 128 → 128 | 128 → 128 | 128 → 128 | 384 → 384 |

The user arm was exact on 128/128 “present” and 128/128 “now” replies and 0/128 “job” replies on each pass. Each of the two fixed third-period states ran on all prompts before intent was joined in scoring. Each fixed state alone yielded 128/384 exact user-arm replies and zero native or assistant exact replies. Across both states, applying the opposite state to each intent yielded zero exact in all arms. [Counts](evidence/summary.json) · [Paired traces](evidence/paired.jsonl)

## Source and first divergence

Let P be the prompt length. On all 384 first passes the verified is at P+2 entered the value decision. The original user fact's first value token was at absolute address 11, before the historical assistant turn. P+3 is the same token in the first sentence of the current generated reply. On all 640 comparable intent-matched armed passes (384 first and 256 retry), the two supplied arms had identical raw prefixes and native proposals. Their emitted raw words at the value differed only at the source address. The next lookup had the same active forms and a different history key in all 640 comparisons. [Stop traces](evidence/source-swap-nothing.json) · [Continue traces](evidence/source-swap-home.json)

| Arm | Selected first value source and token on first pass | First wrong token on first pass | First wrong token on returned reply |
| --- | --- | --- | --- |
| Native | Form 1223's own-row pointer `[2,13,0,0,0]` reads the question. It emits ` is` (435), ` em` (1643) or ` work` (1146), according to ending. | First value token, 384/384. | First value token on all 256 present/now rows, where a source-less literal emits 435. Opening offset 2 on all job rows. |
| Assistant successor | Reads P+3 and gets the correct first value token, 384/384. | Second value token, 384/384. The own-row pointer sends the next read back to the question. | Second value token on 256 present/now rows, where the next lookup emits literal 435. Opening offset 2 on all job rows. |
| Original user | Reads 11 and gets the correct first value token, 384/384. | Present and now finish exactly. On job the shared-row pointer `[2,7,2,0,435]` reads 11 again. It repeats the first value token in place of the second. | Present and now finish exactly. Opening offset 2 on all job rows. |

On each passing user-arm reply, the next ordinary form-1223 shared-row `Copy` entry `[4,0,0,0,0]` reads P+4. The writer gets the rest of the value and its period at consecutive addresses in that earlier assistant sentence. Entry through the user fact enables this actual return to assistant memory. Giving the assistant address at entry instead selects the form's own row at the next step. [Following choices](evidence/comparison.json)

The zero-based first-pass native errors were at offsets 16 (48 replies), 18 (96), 19 (48), 20 (96) or 22 (96), depending on value length. Every assistant first error moved forward exactly one. In the user arm's 128 remaining first-pass failures the offsets were 17 (16), 19 (32), 20 (16), 21 (32) or 23 (32).

## Two physical traces

- On continue/now `p5-a0-w0-now`, P=143. At reply offset 16 all arms enter from is address 145. Native emits ` work` (1146) from question address 129 instead of ` brown` (1730). Assistant emits brown from 146, then reads work from 129 at offset 17. User emits brown from 11, then the native Copy reads ` quar` (3152, the start of “quarry”) from 147. The user arm reaches exact EOS on both passes.
- On continue/job `p4-a0-w0-job`, P=146. At offset 19 native emits ` is` from question address 132. Assistant emits ` white` (1605) from 149, then is from 132. User emits white from 11, then white from 11 again, where ` vine` (3105) was expected. On retry all arms emit ` s` (262) for ` is` (435) at opening offset 2 and never reach the repeated value.

The unresolved read that caused retry preceded this intervention in every arm. All 128 job endings lost a form-1223 pointer witness at the preceding authenticated is. The other 256 rows retried after a form-123 miss at offset 1 and reached the value intervention again. The source substitution changed no retry decisions. [Retry observations](evidence/retries.json) · [Independent raw readback](independent/independent.sha256)

## Interpretation and next test

The direct comparison identifies the source address as a causal input to selecting the following history row on this panel. The positive arm supplies a verified first-user fact address and checks that the writer previously copied that fact through its period. The prompts share the first-turn fact format and a prior assistant wording. Both completion choices are still supplied and matched after dispatch. This measures frozen serving behavior, with no training or M2 qualification.

Keep the original-user entry as the baseline. On job-ending first attempts, compare the observed reread of 11 with one authenticated advance to 12, leaving present/now as unchanged controls. Separately measure the pre-value form-1223 miss at is. Even a corrected first attempt can still be discarded at that earlier decision. [Capture](capture/README.md) · [Predispatch FIT](FIT.md) · [Replay and archive](REPLAY.md)
