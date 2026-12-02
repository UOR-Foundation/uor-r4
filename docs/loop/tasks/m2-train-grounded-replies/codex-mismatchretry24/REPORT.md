# One fallback on a verified stop/continue mismatch

Codex · M2 #2030 · Wick integer serving diagnostic · 24 November 2026

When the stop/continue action was inverted on both attempts, the checker identified the second mismatch on all 128 replies. The writer still returned 128 complete replies for the opposite instruction. Repeating the decode doubled the emitted steps and recovered zero replies in this condition. When the same fault was confined to the first attempt, one fallback recovered all 128 original replies. Enabling the fallback on clean conversations discarded zero replies. [Independent grades](grade/results/report.json) · [Policy and finite controls](writer/README.md)

| Physical action swap | Retry on verified mismatch | First exact | Replies retried | First steps | Fallback steps | Total steps | Returned exact through EOS | Returned exact for opposite instruction |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Clean | Off | 128 | 0 | 3,824 | 0 | 3,824 | 128 | 0 |
| Clean | On | 128 | 0 | 3,824 | 0 | 3,824 | 128 | 0 |
| First pass only | Off | 0 | 0 | 3,824 | 0 | 3,824 | 0 | 128 |
| First pass only | On | 0 | 128 | 3,824 | 3,824 | 7,648 | 128 | 0 |
| Every reached pass | Off | 0 | 0 | 3,824 | 0 | 3,824 | 0 | 128 |
| Every reached pass | On | 0 | 128 | 3,824 | 3,824 | 7,648 | 0 | 128 |

Each arm used the same 128 conversations in 64 pairs. Each actual attempt emitted EOS. Exactness requires the original request's whole answer through emitted EOS and the required physical copy addresses. The alternative was separately scored against the other member's whole reference and addresses. One step is one emitted token, including EOS. All first-pass generation steps matched between the two policies within each fault condition.

## Where the reply diverged

The original job and home copies, their periods and any owed job repeat agreed through the shared prefix in every case. The first wrong token came at the next terminal lookup. On all 64 stop requests the swap emitted “ You” (617) in place of EOS (1), completed the extra home sentence and then emitted EOS. On all 64 requests for another home sentence it emitted EOS in place of “ You”. Both directions had the same zero-based first-wrong index distribution.

| Before the terminal decision | Rows in each direction | First wrong index (rows in each direction) | First-pass-only swap after fallback | Persistent swap after fallback |
|---|---:|---|---|---|
| No job repeat owed | 32 | 18 (16), 19 (8), 22 (8) | No wrong token through EOS | Same token at the same index |
| Job repeat owed | 32 | 27 (8), 28 (8), 29 (8), 34 (8) | No wrong token through EOS | Same token at the same index |

The aggregate first-pass cost is equal because both directions occur in every pair. The clean stop replies took 1,624 emitted steps and clean continue replies took 2,200. Inverting the action exchanged those totals. Each new first-pass retry was triggered solely by the verified mismatch. On the second attempt, 32 of 128 rows in each retrying arm also recorded unresolved read misses. Those 32 transient returns were exact. Their persistent counterparts again executed the opposing action. No second attempt scheduled a third. The independent predecessor produced a fallback on 32 of these same inputs. All 32 transient fallbacks matched its generation and prior evidence after removing the new observations. All 128 persistent fallbacks matched the transient fallback steps up to the terminal choice, where the control inverted the physical action again. [Transient traces](evidence/transient-on.outcomes.json) · [Persistent traces](evidence/persistent-on.outcomes.json) · [Matched reference offsets](capture/counterpart-map.json)

## What this establishes

A completed-action mismatch adds a retry reason that catches errors which ended normally at EOS. On this panel the fallback repaired a one-attempt inversion with no clean discards. The retained last-attempt policy can still return a reply already verified to contradict the user. A next experiment can test the same terminal choice before emission on fallback. Authenticate the original instruction, compare it with the actual selected EOS/home row, then test selecting the consistent row. Cross persistent inversion with a deliberately incorrect instruction witness and record abstentions separately from exact replies. Keep the same writer and one-fallback bound.

The panel varied four new fact triples, four retained question wordings, a trailing question or negation, an owed or unowed job repeat, and stop versus home. Four distinct first turns generated one distinct genuine assistant response. The blind diagnostic received the common job role and original job entry at 11. Its shared bounded instruction parser can agree with itself on a misinterpretation. The fault was deliberately introduced at the live choice. These counts measure recovery from that fault under Wick integer serving. They do not measure natural error prevalence, training transfer or latency. Stock D11 on the ordinary client returned 0/128 second replies exactly through EOS, with 96 EOS and 32 token-cap stops. [Capture and novelty](capture/README.md) · [Predispatch registration](grade/FIT.md) · [Order](ORDER.md)

## Verification and reproduction

Wick passed 137 runtime tests and the native-space check. Finite controls exercised genuine exhaustion, a token cap, incomplete or unavailable checks, and a zero-attempt case. Seven deliberately corrupted readback cases failed grading. The clean and first-pass-only observation controls reproduced the predecessor byte for byte on this fresh panel. The independent raw recount checked source-address and token grades per attempt. Reproduce on Wick from the sealed run with a new output directory.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-mismatchretry
bash "$r/analysis/replay-wick.sh" "$r" /path/to/new-output
```

All nine raw arrays replayed byte for byte. Two graders agreed on the literal and physical first divergence on all 1,024 attempts in the six experimental arms. The extracted Wick archive, pinned Hub download and workstation copy verified against SHA-256 `9b10444202bdd8f50175a08463e06b9fcfb7978d515471bca3a01869eee30526`. The incremental archive contains 719 members and 11,251,937 compressed bytes. [Replay receipt](evidence/replay.check) · [Archive readback](evidence/store.check) · [Pinned evidence archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/13c78fcfbf86ebb4f06a6eedb6fc429a3cf6eceb/results/codex/mismatchretry-20261124)

## Adversarial review of the mismatch measurement

The original FIT rejected single-field corruptions but accepted two coordinated counterfeits on a real persistent fallback. One interchanged authentic verb spans and changed the request, status and cause together, making an actual stop appear consistent with a request for home. The other erased both the second swap and its check and reported that the check was unavailable. The original raw traces and FIT are preserved so both weaknesses can be reproduced.

A separate Wick recount derived the requested action from the paired reference and the executed action from the physical writer step. It required a check on every reached terminal decision. Across 1,024 attempts, the readback found 128 second matches in the first-pass-only arm and 128 second mismatches in the persistent arm. [Independent readback](evidence/action-readback.jsonl) · [Verifier](evidence/verify-action-readback.jq)

A hardened grader independently checked the requested action and the exact verb and object spans in the original user text. A reached physical decision required an actual check and the swap appropriate to that attempt. All four counterfeits passed the original grader and failed the hardened one. All six genuine row arrays and the report matched their original bytes on both the sealed outputs and a new replay. The correction and its receipt are dated after dispatch. [Audit and reproduction](audit/README.md) · [Counterfeit controls](audit/compact/audit.json) · [Pinned audit archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/65e7b1709a7cd586fef5d295d34648261faa4eb9/results/codex/mismatchretry-20261124/review-audit)
