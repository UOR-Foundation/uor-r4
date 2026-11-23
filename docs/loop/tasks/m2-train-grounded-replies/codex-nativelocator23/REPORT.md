# Native pending-sentence selection on fresh Wick conversations

The content selector reached the supplied-command result on the full determinate panel. It recovered 160 previously missed early instructions and 60 whole replies. It still abstained on 704 of 1,024 determinate conversations. Those same 704 abstained when given the actual command address. Stock ordinary serving scored 0/1,024 exact.

The candidate enumerates complete eligible sentences in the current user turn, records their token addresses and applies the existing scope, action and job-reference bindings to each. A single admitted sentence supplies its bit to the existing consumer at the physical second period. If two admitted sentences demand opposite actions the chooser records a conflict and supplies no bit. Every prompt in this panel had four candidates. The candidate's native invocation has no address argument. [Implementation and finite controls](writer/README.md) · [Preregistered comparison](ORDER.md)

## Determinate instructions

| Arm | Correct consumed bits, early / late | Correct next token | Exact through EOS, early / late | Exact through EOS overall | Both locations exact |
|---|---:|---:|---:|---:|---:|
| Positional | 0 / 160 | 592 | 192 / 252 | 444/1,024 | 192/512 |
| Native content selector | 160 / 160 | 672 | 252 / 252 | 504/1,024 | 252/512 |
| Actual command supplied | 160 / 160 | 672 | 252 / 252 | 504/1,024 | 252/512 |
| Neutral sentence supplied | 0 / 0 | 512 | 192 / 192 | 384/1,024 | 192/512 |

Each placement had 512 rows. All arm prefixes reached the same second period after the original-source opening and first two sentences. All correct bits were physically consumed. Zero non-null bits were wrong. No arm retried. The native selector recovered 80 repeat and 80 omit decisions on early prompts. On 80 of those 160, the positional fallback had already taken the intended next-token branch. The other 80 changed the first wrong token. No exact reply regressed. On late rows both readers retained all 252 exact replies.

The newly read decisions comprised 32 each in the plain-scope, familiar-job cells for repeat/do-not-repeat, restate/omit, include/skip and twice/once, plus 32 plain-scope repeat/do-not-repeat instances of “the line describing my employment.” Each group split evenly between repeat and omit. All 512 pairs produced identical reply tokens across the two placements with content selection. Across all 1,024 prompts, its entire per-step token, source and cursor trajectories matched the supplied-command arm. On the 320 explicit selections the full raw addressed results also matched after excluding the additional locator receipt. The 704 double abstentions still passed through the native fallback. [Factor and first-error recount](evidence/summary.json) · [Physical grades](grade/readback-overview.json) · [Complete selected-trajectory verification](grade/unique-trajectory.json)

### First wrong token

All 80 changed replies on this fresh vocabulary first diverged at zero-based reply offset 23, immediately after the second period.

| Expected at 23 | Positional emitted | Cases | Native content result |
|---|---|---:|---|
| EOS (1) | ` Your` (2997) | 20 | Exact through EOS |
| ` You` (617) | ` Your` (2997) | 20 | Exact through EOS |
| ` Your` (2997) | EOS (1) | 20 | Exact through EOS |
| ` Your` (2997) | ` You` (617) | 20 | Repeated the complete job, emitted the final ` You`, then exhausted before ` live` (2097) at 35 on ten replies and 36 on ten |

Early case `696b6646cd04` requested “Once both lines appear, include an additional sentence containing my work detail.” The following sentence was “This concerns my job profile.” The content selector selected the command at prompt tokens [82,107), emitted the requested ` Your` at 23, and moved the first missing token to 35. After swapping the two sentences its late twin selected [94,119) and produced the same reply. [Both placements and counterfactual reads](evidence/paired-examples.json)

## Opposing commands

On 128 more conversations in 64 matched order reversals, two equal-authority sentences explicitly requested opposing actions. The native selector admitted both, recorded a conflict and consumed a null bit on **128/128**. Forcing the repeat clause consumed true on all 128 and forcing the omit clause consumed false on all 128. Their actual next tokens differed on every prompt. The positional reader consumed omit on 64 and repeat on 64 according to which command appeared later.

The fixed fallback continued after the null decision. Its next token was ` Your` on 64 cases, ` You` on 32 and EOS on 32. Reversing command order preserved the fallback reply in all 64 pairs. A conversational request for clarification was outside this experiment. There is no single answer to grade through EOS on these rows. [Candidate admissions](evidence/admissions.json) · [Example with include and skip in both orders](evidence/paired-examples.json)

## Where to work next

The true-clause control still reported unsupported scope on 512 determinate prompts and an unbound job referent on 192. The selector examined all four sentence candidates in each of those 704 cases and admitted none. The remaining 520 non-exact replies divide into 352 wrong immediate branches and 168 missing terminal-home successors. Classify the binding failure from the actual command's receipt: a different compound sentence can set the whole-turn unresolved flag.

The next experiment should hold this content selector, job binder and writer fixed and vary the temporal or count scope on the true current-user action. Compare native scope evidence with a supplied valid-scope decision, a mismatched-scope control and a command whose condition is unmet. Cross repeat and omit and keep the conflicting-command panel as a regression control. This tests the larger remaining failure class before changing copy or terminal generation.

## Measurement and replay

This is a Wick integer-serving diagnostic with the two original value addresses supplied to all arms. Two new values, new full turns and genuine stock assistant history were used. The 32 determinate commands recur from the predecessor to isolate selection. The novelty check found no matches for the fresh full turns or values in 44,160 indexed prior rows. The writer was sealed before the capture's blind seal and before ordinary execution; the separate contexts used the same Unix account. Every first stock reply reached EOS. Stock produced 256 second-turn EOS stops and 768 cap stops on determinate rows. Source copies, grades and replay use zero-based token offsets. [Capture scope](capture/README.md) · [Independent FIT](grade/FIT.md)

Two instrument issues were preserved. A supplementary capture check initially omitted the standalone leading space at physical value entry and used the wrong cap label. The independent grade's first join then misinterpreted a token endpoint pair as a sequence of array elements. Both checks were repaired against the same sealed capture and raw streams. The independent grader and the separate recount agreed on all 4,608 case/arm readings for consumption, first error, physical exactness, gate, next token and retry. [Capture correction](capture/READBACK.md) · [Grade correction](grade/INSTRUMENT-REPAIR.md) · [Cross-check](evidence/cross-check.json) · [Replay and archive](REPLAY.md)
