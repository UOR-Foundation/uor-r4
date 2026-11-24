# A wrong source immediately after the verified home period

Codex · M2 #2030 · 23 November 2026 · Wick integer serving diagnostic.

Period-gated retry returned 32 incomplete replies after the deliberate wrong read. Native retry recovered all 32 from the identical first attempts. All 32 had copied the original current user's home through its period, then emitted a real job-value token in place of the next choice. The following lookup exhausted without emitting EOS. No miss was recorded at or after that substitution. [Independent grades](grade/results/report.json) · [Post-period traces](evidence/wrong-gated.trace.json)

| Wrong source | Retry policy | Exact first through EOS | Retries | First steps | Retry steps | Total steps | Exact returned through EOS |
|---|---|---:|---:|---:|---:|---:|---:|
| Off | Native | 128/128 | 32 | 3,344 | 836 | 4,180 | 128/128 |
| Off | Period-gated | 128/128 | 0 | 3,344 | 0 | 3,344 | 128/128 |
| On | Native | 96/128 | 32 | 3,076 | 836 | 3,912 | 128/128 |
| On | Period-gated | 96/128 | 0 | 3,076 | 0 | 3,076 | 96/128 |

Each arm used the same 64 matched stop/continue pairs. Exact requires the expected token sequence through an emitted EOS and the required original copy addresses. Native retry returned both members of all 64 pairs under the intervention. Gated retry returned both members of 48. Steps count emissions, including EOS when emitted. The 268 fewer first-pass emissions under the intervention resulted from early exhaustion. [Native fault recount](evidence/wrong-native.trace.json) · [Clean control](evidence/gated.trace.json)

## First wrong token and source

All 32 reached first passes belonged to the question “What place did I give when describing my job?”. They covered all four fresh fact triples. The 96 first passes outside the tested branch matched their clean controls. The two retry policies had the same intervened first-pass steps. The two clean arms matched their respective predecessor streams byte for byte.

The writer read the first job value token at original prompt address 11. It made the read on the first decision after the verified home period, using the ordinary integer read operator and carrying the resulting address into the next lookup. The pre-intervention suffix choice had no source address on all 32. Up to and including the period, emitted tokens, source addresses and decision traces stayed byte-identical to clean. No retry flag was injected. [Writer patch and finite fixtures](writer/README.md)

| What the clean writer would emit next | Affected rows | First wrong emission | Native exact on return | Gated exact on return |
|---|---:|---|---:|---:|
| EOS, with no further sentence owed | 8 | First job-value token | 8/8 | 0/8 |
| “ You”, opening another home sentence | 8 | First job-value token | 8/8 | 0/8 |
| “ Your”, opening the owed job sentence | 16 | First job-value token | 16/16 | 0/16 |

The job tokens decoded as “ brown”, “ gold”, “ red” or “ white”, eight affected rows each. The first visible error and the first departure from the clean selected source both occurred at zero-based output offset **16 on 24 replies** and **19 on eight**. The next decision, respectively 17 or 20, used incoming and lookup cursor 11 and exhausted. The role of the address matters here: the clean EOS or opening word was source-free; a mandatory future copy source would first be due three steps later on the 24 continuations. The wrong first attempts never reached that copy. [Independent boundary witnesses](capture/post-home-boundary.json) · [Grader](grade/FIT.md)

## Why recovery differed

The lookup failure produced an exhaustion record and zero later miss events on all 32. Under native retry, three earlier unresolved misses at offset 2 (forms 1223, 33 and 9) triggered a second pass. The injection was first-pass-only, and the fallback matched the clean native fallback. Under gated retry, the earlier valid home prefix still discharged those same three ordinals on every row (96 events total). The unresolved set was then empty. A correct prefix can justify clearing those specific events while leaving a later, incomplete reply without a reason to retry. [Gated ledger](evidence/wrong-gated.trace.json) · [Native ledger](evidence/wrong-native.trace.json)

Next, test a distinct retry reason when a first pass exhausts before it emits EOS. Keep the existing period gate and ordinary EOS completions fixed. Compare the clean/faulted arms with and without the exhaustion reason, check that token-cap termination remains separately classified, and count redundant retries, rescues and emitted steps. This test would address all 32 observed failures. A wrong suffix that still emits EOS needs its own control.

## Scope and replay

The fresh panel crossed four fact triples, four retained question wordings, two trailing rivals, repeat owed or unowed, and stop/continue. All 12 new values and 132 full turns passed the documented training and archive novelty checks. Wick's ordinary client captured 128 actual two-turn conversations; four first prompts produced one distinct assistant response. The assistant opener occurred at four positions. Stock D11 alone returned 0/128 exact second replies (96 EOS, 32 cap). The controlled diagnostic receives the common job role and original job value entry. It uses the inherited bounded assistant opener and home assertion reader. This injected failure measures behavior conditional on a bad physical read; its natural frequency and wall-clock cost remain unmeasured. [Capture](capture/README.md) · [Pre-registered order](ORDER.md)

The candidate passed 135 runtime tests and the native-space contract check. The independently sealed grading instrument tested corruption of the read, prefix, source, exhaustion cursor and event accounting. Both preceding clean streams, all six raw replay streams, and the per-attempt grade arrays and aggregate report matched their expected digests. [Calibration](grade/calibration.check) · [Writer manifest](writer/CANDIDATE.sha256) · [Replay receipt](evidence/replay.check)

The [incremental archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/df3f902c1a1ecf68cfe9f969590c7edca77d5b8d/results/codex/posthomesource-20261123) contains 665 members and 8,431,665 compressed bytes. The extracted files, pinned Hub download and workstation copy verified against SHA-256 `f218264fa18b8a7a4cc5f120013d4ed28e0f2594770108f1592f0480b23e0561`. Reproduce from the original sealed Wick directory with a fresh destination.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-posthomesource
bash "$r/analysis/replay-wick.sh" "$r" "$r/replay-new"
```
