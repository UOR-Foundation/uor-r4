# One advance fixes one token; the next form lookup returns to address 11

On Wick, advancing the original user job-value cursor from 11 to 12 moved the first wrong token one position later on **all 128 fresh job-ending first attempts**. It recovered no complete job replies. The following native lookup received 12 as both its incoming and lookup cursor, then the shared form-1223 pointer selected 11 again. The observed source addresses were **11 → 12 → 11**.

## Exact replies through EOS

The panel contained 192 matched stop/continue pairs, 64 per question ending. The original user job-value entry, authenticated assistant job and is, D11, downstream writer and verified retry were fixed. All 384 matched rows retried once in each arm. “Returned” scores what the writer retained after retry. Reaching EOS counts as exact only when every reply token also matches the reference.

| Ending | Rows | Native exact, first → returned | Advance exact, first → returned | Both members exact per arm, first → returned |
| --- | ---: | ---: | ---: | ---: |
| Job | 128 | 0 → 0 | 0 → 0 | 0 → 0 of 64 |
| Present | 128 | 128 → 128 | 128 → 128 | 64 → 64 of 64 |
| Now | 128 | 128 → 128 | 128 → 128 | 64 → 64 of 64 |
| All | 384 | 256 → 256 | 256 → 256 | 128 → 128 of 192 |

Both arms had 128/192 exact stops and 128/192 exact continues before and after retry. Each reached EOS on 384/384 replies on both passes. Both supplied third-period completion states ran on all opaque inputs. Scoring joined the appropriate state and reference afterward. Each fixed state alone produced 128/384 exact replies on each pass per arm. Selecting the opposite state yielded zero exact replies. [Outcomes](evidence/outcomes.json) · [Paired traces](evidence/paired.jsonl)

## Where the first wrong token moves

The first repeated value token came from the verified original user fact at address 11. In the native arm the next lookup's pointer `[2,7,2,0,435]` read 11 again and repeated that first token. The advance arm authenticated the physical reread and used `Next` to emit the actual second token from 12. At the next ordinary decision the writer had cursor 12 and selected that same form-1223 pointer, reading 11. This happened on 128/128 matched job first passes. In 88 cases the expected next token was the period; in 40 it was another value token. All 128 emitted a wrong token at this point.

| Job first attempt | Zero-based first wrong reply offsets (number of replies) |
| --- | --- |
| Native reread | 16 (48), 17 (16), 18 (64) |
| One authenticated advance | 17 (48), 18 (16), 19 (64) |
| Returned reply, either arm | 2 (128) |

- In the continue case `p7-a0-w0-job`, the expected value was “purple library”. At offset 18 native emitted ` purple` (1765) from 11. Advance emitted ` library` (3663) from 12. At offset 19 it emitted ` purple` from 11 where the period (16) belonged.
- In the stop case `p3-a1-w3-job`, the expected value was “black lodge”. At offset 17 native repeated ` black` (1588). Advance read ` lo` (438) from 12, then emitted black from 11 at offset 18 instead of the subword `dge` (2236).

Eligibility is based on the actual reread, the previously authenticated user entry, matching cursor, and successor inside the same copied span. No ending label or gold is passed to this decision. The two examples distinguish a failure at the expected period from a failure inside a multi-token value; both have the same next selected source. [First-error movements](evidence/moves.json) · [Address trajectories](evidence/chain.json)

## Retry and controls

The unresolved form-1223 pointer read at the preceding authenticated ` is` was already present **two decisions before** the tested advance on every job first pass. Its `no_bound_stand` miss caused verified retry to restart the reply. On all 128 returned job replies both arms first diverged at opening offset 2, emitting ` s` (262) for ` is` (435). The advance was never reached on these retries.

On present and now, the native next step already read the second value token from the earlier assistant sentence. The advance guard remained inactive. For each fixed completion state the 512 control passes (256 prompts × two passes) matched the native execution in full after stripping only the added advance observation. The 128 unarmed job retries per state matched too. On matched present/now prompts the unchanged form-123 miss at offset 1 triggered retry, and both the discarded and returned replies were exact.

A fresh independent audit verified predecessor equality on all 768 prompt/state combinations, exact target and successor readback, raw control parity, first errors, and full replies through EOS. The Wick runtime tests included changing the live token at the successor, rejecting the same token from an incorrect address, and guarding the end of the span. [Independent counts](independent/counts.json) · [Independent manifest](independent/independent.sha256) · [Predispatch FIT](FIT.md)

This is a frozen serving diagnostic with original-user entry and the completion state supplied. The result localizes the first-pass gap to continued ownership of an already authenticated value span. A bounded next comparison would reuse the existing persistent copy cursor from original-user entry through the known period and test whether the native form can resume at release. The distinct pre-value miss remains a condition on what verified retry returns. [Replay and archive](REPLAY.md)
