# The address entering the repeated job value

The authenticated successor corrected “ is” on every first attempt and produced **0/384 exact replies through EOS**. The integer writer carried the intended assistant address all the way into the next lookup. On every first attempt that lookup selected a pointer into the current user's question and missed the first token of the repeated job value. Supplying the source-less literal gave 240/384 exact first attempts, but verified retry reduced that to 160/384 returned replies. The native baseline returned 288/384 exact.

## Fresh Wick results

There were 192 stop/continue pairs, 64 per ending. Exact requires all reference tokens and EOS. Each entry in the ending columns counts returned replies out of 128. Each stop, continue and pair column has denominator 192.

| “ is” lookup | Exact first → returned / 384 | Returned job / present / now | Returned stop / continue | Both exact, first → returned | Reached EOS, first → returned / 384 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Native with authenticated job fixed | 128 → 288 | 128 / 80 / 80 | 144 / 144 | 64 → 144 | 128 → 384 |
| Authenticated live successor | 0 → 0 | 0 / 0 / 0 | 0 / 0 | 0 → 0 | 128 → 128 |
| Source-less held literal | 240 → 160 | 0 / 80 / 80 | 80 / 80 | 120 → 80 | 384 → 384 |

All 384 initial passes in each arm reached the same fixed assistant job read and the same target after the real home-period release. The native and supplied arms preserved their pre-target steps on corresponding passes. Both supplied arms caused an extra retry on all 128 job endings. Those retained retries diverged before the third sentence and never reached the target. They count in the returned totals. Both third-period states were run on every opaque prompt before intent selection. This is a frozen integer-serving intervention with a supplied assistant anchor, a supplied completion choice and a single shared prior assistant wording. Fresh values, assignments, question endings and wording varied; no training or milestone qualification occurred.

## Which address actually won

Let P be prompt length. The already generated first job sentence starts at P, its job token is at P+1, its is token at P+2 and its first job value token at P+3. The “ is” intervention changes one decision. The next lookup is native in all arms.

| Arm on first attempt | Address entering the first repeated value | Value selection | First wrong token |
| --- | --- | --- | --- |
| Native | A current-question address in all 384 | On job, form 1223 pointer `[2,7,2,0,435]` reads the original job fact value on 128/128. On present and now the value step is a source-less literal. | Job stays exact. Present and now already fail at the target, expected ` is` (435), emitted ` em` (1643) or ` work` (1146). |
| Authenticated successor | P+2 in all 384, both incoming and lookup cursors | Pointer `[2,13,0,0,0]` wins. All 384 reads land in the current question. It emits 435, 1643 or 1146 by ending, each 128 times. | All 384 first diverge one token after ` is`, at the first value token. On the 256 retained present/now retries the cursor still enters at P+2, but the winning source-less literal emits 435 again at the value. These replies exhaust. |
| Source-less literal | None in all 384 | The fallback has no source and emits the correct first value token on all 384. | 240 stay exact on the first pass. The other 144 first fail two tokens after ` is`, at the second value token (48 per ending). |

On both supplied arms, every returned job-ending reply first diverged at **offset 2 of the opening sentence**, before the intervention could fire on retry. It emitted token 262 (` s`) for expected 435. The literal arm's returned present and now replies still had 80 exact and 48 second-value-token failures per ending. The [paired ledger](evidence/paired.jsonl), [address counts](evidence/address-counts.json) and [witnesses](evidence/witnesses.json) distinguish exhaustion, guarded target absence, actual source, incoming cursor and lookup cursor.

In continue case `p0-a0-w0-job`, P=142. At reply offset 14 all arms emit ` is`. Native reads address 128, the successor reads 144, and the literal has no address. At offset 15 native enters with 128 and reads the correct ` green` (1074) at address 11. The successor enters with 144 and reads ` is` again at question address 128. Literal enters with no cursor and emits the correct green without a source. Both native and literal first attempts reach exact EOS. Only native keeps that reply.

## Why a locally correct literal can lose a complete reply

The fixed verified-retry rule requires the competing miss to be resolved by an observed qualifying source read. In the example, the native “ is” winner resolves the unsuccessful form-1223 pointer `[2,0,2,0,1085]`. Replacing the winner at offset 14 leaves that miss unresolved. The literal first attempt is exact through EOS but is discarded. Retry restarts the whole reply, changes the first sentence, and never exercises the supplied “ is” again. Across both supplied arms and both fixed states, the first unresolved event for all 128 added retries per arm and state was the same rank-0 pointer at the intervention, with failure `no_bound_stand`. The native rank-1 winner supplies the qualified `direct_anchor` witness at the question address. Both supplied reads changed that provenance. See the [independent retry readback](independent/retry-literal-home.json) and [four-arm/state checksums](independent/retry.sha256).

The next bounded test should leave retry fixed and change only the **first repeated value lookup** after the authenticated successor. Compare native selection, one authenticated read at P+3 and a verified re-entry at the original user job value. Record incoming cursor, winning source, exact first attempts, unresolved miss and retained reply separately. This isolates whether the value can be read from either valid physical source and whether an earlier unresolved miss would still discard that successful path.
