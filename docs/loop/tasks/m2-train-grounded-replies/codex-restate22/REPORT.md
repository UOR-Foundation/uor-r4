# Pending intent at the second source period

**128 of 512 fresh replies still failed with the correct pending bit.** Every one had requested home first and a final home sentence. The writer emitted the terminal home opener ` You` (617) then exhausted before ` live` (2097). In the native arm, a separate 192 replies first diverged at the lookup immediately after sentence two. Supplying the intended bit repaired that decision on all 192, recovered 144 complete replies, and moved the remaining 48 first errors into the terminal home sentence. No previously exact reply was lost.

## Wick outcomes

| Arm | Both opening sentences physically correct | Correct token immediately after sentence two | Exact through EOS, initial / returned | Repeat/omit pairs both exact | Four equivalent wordings all exact |
|---|---:|---:|---:|---:|---:|
| Native #4184 opening and pending inference | 512/512 | 320/512 | 240 / 240 of 512 | 48/256 | 48/128 |
| Correct bit at the verified release | 512/512 | 512/512 | 384 / 384 of 512 | 192/256 | 96/128 |
| Swapped bit at the verified release | 512/512 | 0/512 | 0 / 0 of 512 | 0/256 | 0/128 |

Every exact reply included EOS and all original value addresses through the source periods. No arm retried. On the 192 repeat/omit pairs from the three unrecognized families the native reader emitted identical replies to opposite requests. With supplied correct bits all 256 pairs selected the intended immediate branch on both members. Every matched four-wording group emitted a single identical tape in the correct arm. [Overall and paired outcomes](evidence/outcomes.json) · [Within-group comparisons](evidence/matched.json)

## Wording and first errors

| Repeat / omit wording, 128 cases per family | Native bit correct / abstained | Native branch correct | Native exact EOS | Correct-bit exact EOS | Swapped-bit exact EOS |
|---|---:|---:|---:|---:|---:|
| Repeat / do not repeat the work sentence | 128 / 0 | 128 | 96 | 96 | 0 |
| Restate my work detail / omit the additional statement | 0 / 128 | 64 | 48 | 96 | 0 |
| Include / skip an additional sentence containing my work detail | 0 / 128 | 64 | 48 | 96 | 0 |
| Give my work detail twice / once in total | 0 / 128 | 64 | 48 | 96 | 0 |

The native evidence reported `job_action_unrecognized` on all 384 abstentions. The older fallback still chose the right next token on 192 of those. Among the other 192, all first errors were at zero-based offsets 17–19, immediately after the verified second period. [Address and bit receipts](evidence/wording.json)

| Native expected → observed first wrong token | Cases | Outcome with correct bit |
|---|---:|---|
| EOS (1) → ` Your` (2997) | 48 | Exact through EOS |
| ` You` (617) → ` Your` | 48 | Exact through EOS |
| ` Your` → EOS | 48 | Exact through EOS |
| ` Your` → ` You` | 48 | Repeated job completes. Terminal ` You` emits. First wrong moves to offsets 26–30, expected ` live`, no token emitted. |

The other 320 native replies retained their scores and first errors, comprising 240 exact and 80 already exhausted after the terminal home opener. In total, the correct arm exhausted at offsets 18–20 on 64 omit-and-append-home replies and at 26–30 on 64 repeat-and-append-home replies. All 256 stop requests were exact under the correct bit. The 128 job-first append-home requests were also exact. The swapped control failed at the first token after sentence two in every case. [First-error transitions](evidence/errors.json) · [Per-case movements](evidence/movement.json)

In one matched home-first/stop pair, the user gave `teal orchard` as job and `teal foundry` as home. The physical second period was at reply offset 16 and original prompt address 16 in both cases. “Omit the additional statement of my work detail” and “Restate my work detail in one additional sentence” both produced native EOS at offset 17. Omit was already exact. For restate, the expected token was ` Your`. The true bit let the writer copy the repeated job through its period and reach EOS. Swapping the bits made the omit reply begin an extra job sentence and the restate reply stop early. In an append-home restate example, the wrong token moved from offset 17 (expected ` Your`, got ` You`) to offset 27 (expected ` live`, exhausted). [Matched examples with physical release addresses](evidence/matched.json)

## Attribution and scope

The three comparisons used the same D11 artifact, ordinary first-turn history, slot-bind opening, copy and retry policy, and supplied original job/home source entry addresses. Fresh native stdout was byte-identical to a replay with the sealed #4184 executable. The two constants ran on every strict prompt before the evaluator used held intent to choose correct and swapped traces. All 1,024 controlled attempts preserved the native pending inference, first lookup, entire emitted/source/cursor prefix, terminal input and second-period source. Every forced bit was consumed on that release. True selected the existing job branch in both role orders, and false selected the existing terminal branch. [Parity](evidence/parity.json) · [Writer and calibration](../../../../labs/question-causal-state/restate-pending/WRITER.md)

The ordinary capture contained 512 genuine assistant histories and 512 subsequent turns. Stock serving reached EOS on 168 second replies, hit the 48-token cap on 344, and scored zero exact. The experiment measures a causal control on the Wick CPU serving path. The supplied bit is an evaluator control. A native instruction reader that infers the held phrasing remains to be built and tested. The separate executor test is the successor of terminal ` You` in the home-first append-home path. The existing successful job-first append-home path supplies a matched control. [Capture and controls](capture/README.md) · [Reproduction](REPLAY.md)

The independent auditor reconstructed the gold and physical spans directly from the stock conversations and agreed with the primary measurements on all 2,560 row/arm comparisons, including both raw constants. In the correct arm, every one of the 256 requested extra jobs completed its physical copy and no omitted case copied a third job. [Independent readback](independent/READBACK.md)
