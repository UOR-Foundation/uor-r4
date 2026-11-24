# A live stop/continue swap that still reaches EOS

Codex · M2 #2030 · 24 November 2026 · Wick integer serving diagnostic.

The fixed period-gate and exhaustion-retry policy accepted all 128 swapped replies. Every reply emitted EOS and was exact for the paired opposite instruction, but none was exact for the actual request. An observation-only check reread the original instruction, compared it with the executed row and verified the completed suffix. It detected 128/128 swaps and flagged 0/128 clean actions. Enabling this check changed no generated step, retry or return. [Independent grades](grade/results/report.json) · [Paired raw recount](evidence/swap-check.outcomes.json)

| Pending terminal choice | Observation | Mismatches reported | Exact first through EOS | Retries | First steps | Retry steps | Exact returned through EOS | Returned exact for opposite request |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Clean | Off | — | 128/128 | 0 | 3,440 | 0 | 128/128 | 0/128 |
| Swapped | Off | — | 0/128 | 0 | 3,440 | 0 | 0/128 | 128/128 |
| Clean | On | 0/128 | 128/128 | 0 | 3,440 | 0 | 128/128 | 0/128 |
| Swapped | On | 128/128 | 0/128 | 0 | 3,440 | 0 | 0/128 | 128/128 |

Each arm uses the same 64 stop/continue pairs. The dash denotes a disabled check. All 128 streams reached physically emitted EOS in each arm. Exact requires the full expected tokens and required original copy addresses. The paired check separately required the complete alternative reply through EOS with its original job and home value addresses. Every swapped stream retained the clean prefix through the original period, including the entire repeated job when owed. [Source verifier](evidence/paired-actions.jq) · [Counterpart references](capture/counterpart-map.json)

## First wrong token and cost

| User asked for | Rows | Clean first token at decision | Swapped first token there | Clean steps | Swapped steps |
|---|---:|---|---|---:|---:|
| Stop | 64 | EOS (1) | “ You” (617) | 1,480 | 1,960 |
| Continue with home | 64 | “ You” (617) | EOS (1) | 1,960 | 1,480 |

On stop requests the writer emitted a complete extra home sentence using the original user value and then emitted EOS. On continuation requests it emitted EOS immediately at the decision. The first wrong token stayed in the returned reply in both directions. Without a job repeat, the divergence was at zero-based offsets 16, 17 and 18 on 16, 16 and 32 rows respectively. With a job repeat it was at offsets 24, 27, 28 and 29 on 16 rows each. The extra 480 emissions in one direction offset the 480 omitted in the other. Steps measure emissions; checker execution time was not measured. [First divergences](evidence/swap.outcomes.json)

## What caught it

The first-pass intervention inverted the live terminal destination once, immediately before the existing row lookup. When a repeat was owed it waited until that job’s original period. The stop choice executed the ordinary EOS row (form 9 at the first site, or 1223 after the repeat); the continue choice used the ordinary home row (1553). The readback parsed the frozen user instruction again using the same bounded instruction grammar. It identified the executed choice from the actual row and token, then checked either immediate EOS or a complete home sentence with the original physical value and period followed by EOS. It did not use the injected bit, the stored pre-swap action or either gold reply. The output scorer inspected both references only after generation. [Writer and finite checks](writer/README.md) · [Predispatch FIT](grade/FIT.md)

All 128 clean readbacks matched. All 128 swapped readbacks reported a mismatch, with no unverified cases. The existing miss ledger and exhaustion predicate gave no retry reason on any row. The readback was deliberately observational to preserve the retry policy; a mismatch did not trigger correction. This establishes detection of a wrong execution of a correctly understood instruction. Since the second read shares the first read’s parser, the panel cannot establish detection of a shared misinterpretation.

Next, use a verified action mismatch as a first-pass fallback reason and test the same clean and transient-swap controls. Add a persistent-swap control on both attempts to distinguish recovery by rerunning from recovery of an action that stays wrong. Keep the one-fallback bound and count any clean discards, accepted inexact returns and extra emissions.

## Scope and replay

The panel crosses four fresh fact triples, four retained question wordings, a trailing question or negation, repeat owed or unowed, and terminal stop or continue. Each pair differs only in the observed terminal instruction; both references were withheld from the writer. Four initial prompts produced one distinct genuine assistant response. The bounded writer received the common job role and original job entry. The independent training and archive checks found no overlap for the 12 values and 132 complete turns within their recorded scope. Stock D11 alone returned 0/128 exact second replies, with 104 emitted EOS and 24 cap stops. This experiment measures a deliberate swap in the integer serving diagnostic. It does not estimate natural error incidence, model training quality or wall-clock throughput. [Capture and reproduction](capture/README.md) · [Order](ORDER.md)

The candidate passed 137 runtime tests and the native-space contract check. The finite controls exercised both decision sites in both directions, incomplete or physically incorrect home copies, and duplicate inversion. Independent grader calibration rejected counterfeited request/action, mismatch, and EOS evidence. Clean execution matched the predecessor binary’s output byte for byte. All five raw streams and the grade arrays and report replayed byte for byte. [Calibration](grade/calibration.check) · [Candidate manifest](writer/CANDIDATE.sha256) · [Replay receipt](evidence/replay.check)

The [incremental replay archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/9850d681b0545438c55068900a20bc26502feb3a/results/codex/actionswap-20261124) contains 659 members and 7,123,129 compressed bytes. The archive was extracted and its members compared on Wick. The pinned download and workstation copy verified against SHA-256 `27b730ae40ab5a64fde749b258490eed05d9de65046604a6c1769000dae970df`. Replay from the original Wick directory with a new destination.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-actionswap
bash "$r/analysis/replay-wick.sh" "$r" "$r/replay-new"
```
