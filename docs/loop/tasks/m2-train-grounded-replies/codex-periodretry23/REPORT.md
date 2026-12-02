# Clearing offset-2 misses after the original home period

Codex · M2 grounded replies · Wick integer serving diagnostic · 23 November 2026.

Job evidence alone accepted 32 incorrect first attempts when the assistant opener was offered an equal token at a user address. Requiring a verified original home copy preserved all 32 necessary retries under that control. With the authentic opener, the same conditional policy removed 32 redundant retries, preserved 128/128 exact returned replies, and reduced decoding steps from 4,240 to 3,392 (848 fewer, 20%). All policies produced identical first-attempt steps within each opener condition. [Independent grades](grade/results/report.json) · [Paired recount](evidence/paired.json)

| Assistant opener and policy | Exact first | Retries | First steps | Retry steps | Total steps | Exact returned | Inexact replies accepted |
|---|---:|---:|---:|---:|---:|---:|---:|
| Authentic, native retry | 128/128 | 32 | 3,392 | 848 | 4,240 | 128/128 | 0 |
| Authentic, job evidence alone | 128/128 | 0 | 3,392 | 0 | 3,392 | 128/128 | 0 |
| Authentic, evidence after home period | 128/128 | 0 | 3,392 | 0 | 3,392 | 128/128 | 0 |
| Wrong opener address, native retry | 96/128 | 32 | 3,312 | 848 | 4,160 | 128/128 | 0 |
| Wrong opener address, job evidence alone | 96/128 | 0 | 3,312 | 0 | 3,312 | 96/128 | 32 |
| Wrong opener address, evidence after home period | 96/128 | 32 | 3,312 | 848 | 4,160 | 128/128 | 0 |
| Authentic opener, wrong period address offered to evidence check | 128/128 | 32 | 3,392 | 848 | 4,240 | 128/128 | 0 |

Each arm uses the same 128 inputs. Exact requires the full expected tokens through emitted EOS and the required original-source reads. Steps count recorded decode operations, including retries. The comparison includes the two predecessor baselines as separate execution streams and compares their outputs byte for byte. Both ends of all 64 stop/continue pairs returned exact under the conditional policy, including when the opener address was wrong. Job evidence alone with the wrong opener returned both ends exactly on 48/64 pairs. [Source and EOS grading contract](grade/FIT.md)

## Which evidence decided retry

All 32 rows reaching the tested branch used “What place did I give when describing my job?”, eight per fresh fact triple. All carried three unresolved pointer events at output offset 2, on forms 1223, 33 and 9. The conditional check runs at the end of the first attempt, before the ordinary retry decision. It inspects the realized prefix through the first home period. It requires the authenticated three-token assistant opener, the first home token from the current user’s verified declaration, then every source address, emitted token and incoming cursor through that declaration’s period. On success the inherited job evidence resolved exactly ordinals 1, 2 and 3, totaling 96. The other 96 rows had no retry to remove. A finite fixture with an additional unresolved event at offset 1 kept that unrelated event and still retried. [Positive traces](evidence/gated.transitions.json) · [Finite fixtures](writer/README.md)

| Affected rows | Original assistant “in” | Current-user home start → period | Output offset at home period |
|---:|---:|---:|---:|
| 16 | 24 | 69 → 73 | 15 |
| 8 | 25 | 70 → 74 | 16 |
| 8 | 27 | 72 → 76 | 18 |

The first-pass writer, opener, copy and fallback were held fixed across the retry policies. Offering the current user's “in” at 68, 69 or 71 caused the opener check to refuse the token. The writer repeated “ You” for “ in”. The first wrong token remained at zero-based offset 10 on 16 rows, 11 on eight and 13 on eight. With native or conditional retry, it disappeared on the returned attempt. Job-only evidence accepted those same errors on return. The separate period control kept the entire good first-pass copy intact and presented the earlier job sentence’s period, also token 16. All 32 comparisons rejected the wrong address and retried. These 32 discards are the intended cost of withholding valid evidence from a correct reply. [Wrong opener](evidence/gated-wrong.transitions.json) · [Wrong period](evidence/gated-home-rival.transitions.json)

## Scope and next test

Four fresh job, home and rival triples were crossed with four retained job-question wordings, two trailing rival clauses, both repeat instructions and stop/continue. Each of the 64 pairs differed only in the terminal instruction. Wick's ordinary D11 client supplied the real assistant turn in each conversation. Four first prompts yielded one distinct assistant reply. The assistant opener ended at addresses 24, 25 and 27. All 12 fresh values and 132 distinct full turns passed the pinned training-stream novelty checks. All diagnostic policies received the same supplied job role and original job-entry address. They used the existing bounded assertion reader for home. There was no new training. This experiment measures exactness and decoding steps in that diagnostic. It does not measure elapsed decode speed or independent task-role selection. [Capture](capture/README.md) · [Order](ORDER.md)

Stock D11 alone returned 0/128 exact second replies. The step saving is conditional on the bounded opener and source reader. Time spent verifying the copy is outside the decode-step count. A suitable next test holds the first home copy correct on every row and varies the suffix after its period: stop, perform another requested action, or encounter a later wrong source. Check whether a distinct later miss retains its retry and whether any wrong suffix escapes retry when the three offset-2 misses clear. Count accepted inexact replies separately. This panel establishes the rule at the first home period and leaves later-error coverage open.

The ordinary capture and stock replay, independent predispatch FIT, per-attempt recount, and nine-stream replay ran on Wick. The FIT includes deliberate corruption of source, cursor, event, and selection evidence. The Rust candidate passed 135 runtime tests and its native-space check. The recipe pins the source overlay, D11 artifact, both executables, sealed packet and raw output hashes. [Calibration](grade/calibration.check) · [Writer manifest](writer/CANDIDATE.sha256) · [Replay](evidence/replay.check)

The [incremental replay archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/3c03ccf16b84dc3555fd00244f7e6a9ba0b6cb55/results/codex/periodretry-20261123) contains 727 members, 10,795,425 compressed bytes and SHA-256 `f52971da07af778e5ca53af079978e66962d481765311c3eb7239eae571477aa`. Wick extraction, pinned Hub download, and the workstation copy verified against that digest. Reproduce from the original sealed directory with a new output path.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-periodretry
bash "$r/analysis/replay-wick.sh" "$r" "$r/replay-new"
```
