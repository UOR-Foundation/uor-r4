# Blocking the user-question pointer after the third-sentence “ Your”

Blocking the pointer fixed the target token on all 256 fresh replies ending in “present” or “now”, but cost 48 of the 128 previously exact “job” replies. Supplying the assistant address preserved those 48. The target token alone cannot explain the difference. All three arms emit the same token on “job”, and they enter the next lookup with different source addresses.

## Exact replies through EOS on Wick

The table grades the reply returned by the fixed verified-retry policy. Each ending has 64 stop and 64 continue conversations. An exact pair requires both intents to match every token including EOS.

| Entry policy at the target | Job | Present | Now | Exact stop | Exact continue | Exact replies | Exact pairs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Native | 128/128 | 0/128 | 0/128 | 64/192 | 64/192 | 128/384 | 64/192 |
| Block user-question pointer | 80/128 | 80/128 | 80/128 | 120/192 | 120/192 | 240/384 | 120/192 |
| Supply assistant pointer | 128/128 | 80/128 | 80/128 | 144/192 | 144/192 | 288/384 | 144/192 |

Before retry the three arms were exact on 128, 240 and 128 replies respectively. The native arm exhausted on every present and now ending. Block and assistant ended in EOS on all 384 retained replies. Both retries and initial attempts are preserved in the [paired cases](evidence/paired.jsonl).

## Winning entry and first wrong token

Offsets count from zero at the start of the generated reply. The target is the token immediately following third-sentence “ Your”. Handoff, release at the actual current-user home period, and job carry were fixed. All three arms had identical raw steps before the target.

- **Native.** Form 1223 slot 0, pointer `[2,7,0,0,0]`, won 384/384 and read the final word of the current user's question. The token matched expected ` job` (1541) on the 128 job endings. On the other endings the first wrong token was already at the target, ` present` (2911) or ` now` (960). For each failing ending the zero-based offsets were 13 on 80 replies, 14 on 16, and 15 on 32.
- **Block.** The question pointer was ineligible. Slot 1, literal `[1,0,0,0,1541]`, won 384/384 and emitted ` job` without a source address. The next lookup entered without a cursor, and its fallback emitted correct ` is` (435). Eighty replies per ending then stayed exact through EOS. The other 48 per ending first failed **three tokens beyond the target**, at offset 16 on 32 replies or 18 on 16. All were source-less fallback emissions in the repeated job value. Across each ending, the six expected/emitted token-ID pairs were 317/16, 1581/1667, 1608/2415, 3561/1667, 3599/16 and 3904/2415, eight replies each.
- **Assistant control.** Slot 0 kept the same rank and evidence and won 384/384, this time reading ` job` from the already generated first job sentence at absolute address `prompt_length + 1`. On present and now, the first attempt moved the first error **one token later**. The next native slot-1 pointer `[2,13,0,0,0]` beat literal ` is` and read the question again, producing ` em` (1643) or ` work` (1146). On the retained retry this lookup instead selected a source-less literal ` is`. All 256 returned present/now token streams were identical to block. On job, all 128 returned streams were identical to native.

In stop case `p3-a0-w0-job`, the target was offset 13. All three arms emitted 1541. Native read user address 112, the block had no address, and the assistant control read generated address 121. At offset 14 native and assistant both read user address 106, obtaining correct 435. Block also emitted 435 but from the fallback. At offset 16 it emitted ` leaf` (1667) for ` tunnel` (3561). Native and assistant completed the exact reply. The [independent audit](independent/AUDIT.md) follows the same case through both other endings and a recovered pair.

## Scope and next discriminating experiment

These are frozen integer-serving counterfactuals. The stock client generated genuine prior assistant history for every conversation. The panel varies eight job/home value pairs, two assignments, four frames, three endings and two intents. The supplied third-period state is chosen for scoring only after both states run on every row. The assistant anchor is supplied even though all fresh back distances (11–13) fit the runtime's numeric range. The frozen native pointer anchors before reply start. The panel shares a prior assistant wording and the three endings change the whole terminal question clause. The counts establish behavior on this capture. No training or M2 qualification occurred. See the [capture and overlap checks](capture/README.md), [predispatch FIT](FIT.md), [source audit](independent/SOURCE.md) and [replay](REPLAY.md).

The next bounded comparison should hold the successful assistant job read fixed. At the following ` is` lookup, compare native, one authenticated successor read from the first assistant sentence, and a same-token literal with no cursor. Record whether the ensuing value step keeps an address and whether the six value substitutions disappear. That separates a one-token lexical correction from preserving the source needed to finish the repeated job sentence.
