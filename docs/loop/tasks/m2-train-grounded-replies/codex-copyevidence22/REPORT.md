# Both value-entry and cursor evidence retain the exact job replies

On 192 fresh Wick stop/continue pairs, entry evidence alone and advance-through-period evidence alone each recovered **zero** returned replies. Together they recovered **128**, all on job endings. All six arms generated the same first attempts. The combined arm changed which attempt the existing retry policy returned. It retained 64/64 exact job stops and 64/64 exact job continuations. Both address corruption controls restored the baseline failure.

| Evidence supplied to retry | Replies retried / 384 | First exact / 384 | Returned exact / 384 | Returned EOS / 384 | Both members returned exact / 192 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Authenticated is baseline | 384 | 288 | 160 | 336 | 80 |
| Value entry alone | 384 | 288 | 160 | 336 | 80 |
| Advances through period alone | 384 | 288 | 160 | 336 | 80 |
| Both valid | 256 | 288 | 288 | 384 | 144 |
| Wrong entry address, valid advances | 384 | 288 | 160 | 336 | 80 |
| Valid entry, stale advance cursors | 384 | 288 | 160 | 336 | 80 |

Every first attempt reached EOS. On returned replies, the combined arm scored 144/192 exact stops and 144/192 exact continuations. Each of the other five arms scored 80/192 in each intent. In each of those arms, 48 returned job-ending replies hit the 48-token cap. All rows, including capped stock replies, entered every arm. Under the deliberately crossed completion states, zero replies were exact in every arm. [Full counts](evidence/outcomes.json) · [Matched row receipts](evidence/rows.jsonl)

Within each of the four wording frames, for each intent, the combined arm returned **36/48** exact replies (16/16 job, 10/16 present, 10/16 now). All five other arms returned **20/48** exact (0/16 job, 10/16 present, 10/16 now). The first attempt was exact on 36/48 in every arm in each of those eight groups. [Wording × intent × ending readback](evidence/wording.json)

## Where the job error goes

The 128 job first attempts were already exact. Under the baseline, single-component arms and corrupted controls, every job reply retried and the returned answer first emitted ` s` (262) for ` is` (435) at zero-based offset **2**. With both witnesses valid, no job row retried and no token diverged through EOS. The first pass used the same physical addresses, emitted values and period release in all six arms. The native unsuccessful pointers remain visible in the trace. The new evidence discharges their retry obligations.

On the job rows there were **128** qualifying value-entry reads and **376** subsequent reads through the period. These included 128 initial advances and 248 persistent copy reads. Entry alone left the first advance unresolved. Advances alone left value entry unresolved. The wrong-address control rejected all 128 same-token entry witnesses and accepted all 376 advances. The stale-cursor control accepted all 128 entries and rejected all 376 advances, including the 128 period reads. Together their valid counterparts accounted for every remaining job first-pass miss. [Control readback](evidence/controls.json)

For the continuation in `p0-a0-w0-job`, job was “silver museum” and home was “silver garage”. The authenticated ` is` came from address 146. At output offset 17 the writer entered the original user's job at address **11**, emitting token 3585. The same token from assistant address **147** failed the entry check. Physical sources then advanced **12 → 13 → 14**, releasing on period token 16 at output offset 20. Valid incoming cursors were **11, 12, 13**; the stale control presented **10, 11, 12** for the same emitted tokens and source addresses. The combined arm retained the four-sentence continuation through EOS. Either corruption retried and returned the offset-2 error. [Examples with both controls](evidence/examples.json)

## Remaining first errors on present and now

In every arm, all 128 present rows and all 128 now rows still retried. Each ending returned **80/128 exact**. Each had 16 first errors at offset **19**, 16 at **22**, and 16 at **25**, with identical discrepancies before and after retry. The combined arm authenticated entry at 11 on every row, but these endings did not exercise the persistent advance sequence. A separate form-123 pointer miss at offset 1 already required retry.

Across the 96 remaining wrong replies, both preceding sentences were exact and the first wrong step had action `released`. In 32 cases it read from the generated second (home) sentence. In the other 64 it had no physical source. In `p0-a0-w0-present`, offset 19 required ` museum` (3904) but the writer read ` garage` (3174) from address 139 in the preceding home sentence. [Error-source audit](evidence/error-origin.json)

The next diagnostic should compare the existing continuation against handing off directly from verified user value entry to the addressed copy cursor on present and now. Include equal-token sources from the generated home sentence, retain the independent early retry, and score the 160 existing correct present/now replies for regressions. Fixing the early retry alone would retain the same 96 first-pass substitutions on this panel.

## Scope

This is controlled integer serving on Wick with the #4165 persistent writer, authenticated is, original-user value position and completion state supplied. No training or D11 change was made. Freshness refers to new values, complete turns and IDs within the established four wording frames. The ordinary client captured genuine first assistant replies through EOS in 384/384 conversations. Stock second replies included 336 EOS and 48 cap stops. Reference lengths ranged from 19 to 39 including EOS. Preflight rejected a candidate that reused an older value, before any serving. The accepted panel had zero complete overlaps with 7,712 indexed prior rows. A historical calibration invocation initially stopped when its verifier file had not arrived. That attempt is preserved, and the full calibration passed before fresh dispatch. [Capture](capture/README.md) · [Independent FIT](FIT.md) · [Replay and archived evidence](REPLAY.md)
