# Both checks eliminate retry on the fixed direct handoff

Codex ran the frozen #4167 direct handoff on 128 fresh matched Wick pairs, with the existing selective retry rule. The direct writer already emitted the complete reference through EOS on every first pass. Either new evidence check alone still discarded all 256 first passes. Together they retained all 256, with no physical first-pass changes and no regressions.

| Evidence enabled | First-pass unresolved events | Replies retried | First exact through EOS | Returned exact through EOS | Exact pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Neither, frozen direct baseline | 848 | 256/256 | 256/256 | 256/256 | 128/128 |
| Form 123 at offset 1 | 592 | 256/256 | 256/256 | 256/256 | 128/128 |
| Direct cursor advances | 256 | 256/256 | 256/256 | 256/256 | 128/128 |
| Both | 0 | 0/256 | 256/256 | 256/256 | 128/128 |

Each of the four groups (present stop, present continue, now stop, now continue) had 64 replies. The baseline and both single checks retried all 64 in each group. The combined arm retried none. All 16 ending × intent × wording groups retained 16/16 exact replies in every arm. No matched first or returned pass had a first wrong token. The combined policy reduced actual writer passes from 512 to 256 and emitted steps from 11,824 to 5,912. These counts measure duplicate generation. Elapsed-time and energy savings were not evaluated. [Paired results](evidence/outcomes.json) · [All 256 rows](evidence/rows.jsonl)

## Why the writer retried

At zero-based reply offset 1 the rank-0 form-123 pointer had no bound address. Form 9 actually emitted the literal ` job` (1541) without a source. The form check independently used typed `Next` from original-user address 8 to 9, the role word in the authenticated job declaration whose value begins at 11. It accounted for all 256 offset-1 events without rewriting the original pointer failure, winning entry or physical source. Each reply still had two to five unresolved form-1223 cursor events.

The advance check accounted for all 592 first-pass form-1223 events in verified repeated-job copies. It bound the observed incoming cursor and physical successor to the original user's job span through its period and release. On its own it left exactly the offset-1 miss on every row. The unchanged retry rule fires for any remaining miss. In the combined arm both families were accounted for on the first pass.

In the “now” stop case with job “black school” and home “black kitchen”, the writer entered the repeated job at address 11 (token 1588). At reply offset 16 it advanced **11 → 12**, emitting ` school` (1787). At offset 17 it advanced **12 → 13**, emitted the source period (16), and released at 13. It emitted EOS at offset 18. The home had the same first value token with a different successor. All four arms took the same physical path. [Example traces](evidence/examples.json)

## Where a wrong token can still be observed

Swapping the supplied stop/continue state left **0/256** returned replies exact. On expected continuations the first error was EOS (1) in place of ` You` (617). On expected stops it was ` You` in place of EOS. Within each group of 128, the error fell at zero-based offset 18 on 96 rows, and at 20, 21, 22 and 24 on eight rows each. The combined arm accepted all of those first passes without retry. Its evidence establishes the opening and the cursor provenance. Choosing the correct completion from the user's wording remains a separate problem. [Crossed-state token readback](evidence/crossed.json)

## Scope and controls

These are fixed-writer diagnostics on genuine stock-generated assistant histories. The ordinary client reached EOS on both stock turns for all 256 conversations and produced 0/256 complete reference replies unaided. The diagnostic used the inherited entry and supplied completion state. D11 and the writer's emission, direct handoff and retry policy were held fixed. No training or device performance comparison took place. The frozen predecessor and candidate baseline produced byte-identical raw results in both fixed states. [Capture and novelty](capture/README.md) · [Independent FIT](FIT.md) · [Replay](REPLAY.md)

Before fresh dispatch, a longer historical conversation exposed a static-floor error in the initial certificate. It left three valid advances unresolved when the context window moved. The sealed replacement used the writer's actual moving context floor, passed 91/91 runtime tests, and qualified on 24 historical calibration cells, including the off-role control. The longer row resolved at floors 1, 2 and 3 in both states. The original build and failure are retained in the archive. [Writer and finite controls](../../../../labs/question-causal-state/direct-retry/README.md)
