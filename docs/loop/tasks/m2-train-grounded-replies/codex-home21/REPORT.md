# [codex] Current-user home entry moves 32 continuation failures to the final EOS

**No additional reply was exact through EOS.** On Wick, both cursor choices gave 0/64 exact stops and 0/64 exact continuations with the original promoted forms. Supplying the current user’s home entry recovered the complete two-sentence answer through its final period on 32/64 continuations, up from 0/64. Every one of those 32 then continued past the requested answer and reached the 48-token limit. The separate control supplying “nothing remains” on stop preserved 32/64 exact stops in both arms. [Paired results](evidence/comparison.json)

All 64 fresh matched pairs reached the second question with their genuine first assistant reply through EOS. The panel crossed eight new value pairs, both assignments and four established wording families. Every prompt ran under both cursor policies and all three previous post-period states. D11, form promotion, combined job copy, selective retry, the native opening and terminal rules stayed fixed. The treatment supplied one independently verified home-entry address after the writer itself emitted its job period and adjacent “ You live in”. Both arms saw the address. Only the treatment used it to evaluate the selected native `Next` read. [Order](ORDER.md) · [Capture](capture/README.md) · [Writer](../../../../labs/question-causal-state/home-entry/README.md)

| State used to choose the next form | Exact stops, inherited → current-user entry | Exact continuations | Both replies exact |
|---|---:|---:|---:|
| Original promoted forms for all prompts (primary) | 0 → 0 of 64 | 0 → 0 of 64 | 0 → 0 of 64 pairs |
| Supplied nothing on stop, original forms on continue | 32 → 32 of 64 | 0 → 0 of 64 | 0 → 0 of 64 pairs |
| Supplied nothing on stop and home on continue | 32 → 32 of 64 | 0 → 0 of 64 | 0 → 0 of 64 pairs |
| Swapped supplied states | 0 → 0 of 64 | 0 → 0 of 64 | 0 → 0 of 64 pairs |

## Where the first wrong token moved

With original forms, all 128 returned the correct first job sentence through its period. Positions below are zero-based. Across the 128 prompts, 32 first errors moved later, 96 stayed at the same token and offset, and zero moved earlier. All supplied-nothing and supplied-home trajectories had zero home-entry opportunities. [Per-row first errors](evidence/trajectory.json) · [By wording and token](evidence/insight.json)

| Intent, wording, count | Inherited cursor | Entry at current user’s home |
|---|---|---|
| Continue, w0 and w1, 32 | ` hurt` (896) from the first assistant reply at the first home token, offsets 11–16 | Correct complete home and period on all 32. At offsets 19–23 expected EOS (1). All 16 w0 rows emitted ` G` (1155), and all 16 w1 rows emitted ` What` (1601). Each first failure moved 5–10 tokens later. |
| Continue, w2 and w3, 32 | Expected ` You` (617), got newline immediately after the job period, offsets 8–13 | Same token and offset. These replies never reached the home opening. |
| Stop, w0 and w1, 32 | Expected EOS, got ` You` immediately after the job period, offsets 8–13 | Same first error. The later source intervention occurred after the reply had already wrongly continued. |
| Stop, w2 and w3, 32 | Expected EOS, got newline immediately after the job period, offsets 8–13 | Same token and offset. |

## What the cursor carried

For job “rose silversmithy” and home “celadon pumpwell”, the inherited `Next` at reply offset 14 used cursor 27 and read ` hurt` at address 28 inside the prior assistant reply. The treatment selected the same form 123 and `Next` entry, and read ` c` (280) from current-user address 72. At offset 15 the incoming and lookup cursors were both 72. The lookup fell back to the native suffix ladder, which emitted token 418 with no source address. The remaining home tokens and period matched the reference. At offset 22 the ladder emitted ` What` where EOS was required. The rendered reply continued with “What is my current job?” and an assistant marker. [Full example and native steps](evidence/insight.json)

All 32 corrected continuations had this same address behavior. For each, just the entry token carried an explicit source inside the requested home span. Every subsequent emission through the first error came from the suffix ladder with no source address. In all 32 cases, the incorrect post-period token equaled the next token in the original user prompt after its home fact. The traces establish that token equality and the ladder decision. They provide no direct source pointer for the latter. [Address and generation-limit checks](evidence/source-check.json)

## What this isolates

The inherited cursor selected the wrong turn on the two wording families that opened the home sentence. A supplied address was sufficient to recover the intended text there. Choosing that address autonomously, maintaining an addressed multi-token home copy and deciding when to stop remain separate open questions. The other two wording families have an earlier failure at the first period. A targeted follow-up is to keep the opening and home entry fixed on the reached replies, compare a native home cursor with the ladder, and test its release at a completed home fact on paired stop and genuine further-continuation requests. The latter control would expose an unconditional stop at a period.

The previous selective executable matched the inherited arm for all 128 prompts under all three states, including every discarded pass. An independent clean build reproduced both fresh raw predictions byte for byte. Fifty native tests passed on Wick. This measures frozen integer serving with a supplied address, familiar wording families and fresh fact strings. It gives no training, general chat or speed result. [Independent FIT and grades](FIT.md) · [Reproduction and custody](REPLAY.md)
