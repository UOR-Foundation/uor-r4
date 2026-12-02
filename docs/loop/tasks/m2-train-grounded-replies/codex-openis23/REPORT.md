# Authenticated first-pass job successor at form 1223

Codex · [M2 grounded replies](../../../../roadmap/items/m2-train-grounded-replies.md) · [Order](ORDER.md) · Wick integer serving

Restoring the original job declaration’s successor avoided **zero retries** on 128 fresh conversations. All arms produced 96/128 exact first attempts, retried the same 32 rows and returned 128/128 exact through emitted EOS. The verified treatment did repair all 32 targeted openings. It moved the first visibly wrong token from offset 2 into the second sentence at offsets 9–11. All 32 first attempts then emitted “You You” after a correctly copied job sentence. [Paired scores](grade/results/report.json) · [First-home traces](evidence/after-job.json)

| First-pass treatment | Correct token and source at targeted opener | First attempt exact | Rows retried | Returned exact | Both members returned exact |
|---|---:|---:|---:|---:|---:|
| Native (includes prior verified retry) | 0/32 | 96/128 | 32/128 | 128/128 | 64/64 pairs |
| Verified job successor | 32/32 | 96/128 | 32/128 | 128/128 | 64/64 pairs |
| Same-token wrong-address offer | 0/32 | 96/128 | 32/128 | 128/128 | 64/64 pairs |

There were 160 attempts per arm. Exact includes emitted EOS and the original sources for all required copy-value and period tokens. We separately checked physical provenance of the ` is` read on reached first passes. Across the 96 first-attempt successes outside form 1223, no offer ran and the full native results were identical. The 32 corrections, distributed eight per fact, all occurred under “What place did I give when describing my job?” The other three final question wordings passed on all 96 first attempts. [Reader and prefix isolation](evidence/isolation.json) · [Paired changes](evidence/pair-changes.json)

## Where the first wrong token moved

Native and wrong-address first attempts emitted ` des` at offset 2 from the final question instead of ` is`. The original job declaration occupied the first user turn. It supplied ` job` at 9 and its physical successor ` is` (token 435) at 10, immediately before the first value token at 11. The held reader already receives that job-value address. The intervention checks the role boundary, bounded declaration and value span before accepting the successor. The current turn contains “The ink is dry.”, with the same token 435 at another address. All 32 such offers were rejected, and the control’s steps and retry decisions matched native. [Source witnesses](capture/original-openers.json) · [Writer recipe](writer/README.md)

The verified first-pass read set the physical source to 10 and the next incoming cursor to 10. All 32 first attempts then copied the original job value and its period correctly. The home opener started with ` You` read from the genuine first assistant reply. Its next lookup read **the same address again** on every affected row. The assistant successor at the next address was actually ` live`. The gate closed after matching one of the three home opener tokens. The first visible mismatch was ` You` for ` live` at zero-based offset 9 on 16 rows, 10 on eight and 11 on eight. In case `09c2939c9dcd…`, the job period came from address 16 at output 8. Output 9 read ` You` at 23; output 10 reread 23, although address 24 held ` live`. [Address trace](evidence/after-job.json) · [All visible errors](evidence/verified.trace.json)

The retry has a separate reason to fire. The verified first pass still recorded unresolved form reads at offset 2 for forms 9, 33 and 1223 on each of the 32 rows. Changing the realized token and cursor left that evidence intact. The unchanged selective policy discarded those passes. The actual retry returned all 32 exactly. This experiment does not establish that fixing the doubled ` You` alone would eliminate retries. The next useful factorial comparison would test authenticated assistant Next at the second ` You` and specific evidence that the verified job read resolves the offset-2 miss, separately and together. Keep the rival-address and native-fallback controls, including the stop and continuation strata. [Misses and gate state](evidence/after-job.json) · [Grader](grade/open.jq)

## Measurement and reproduction

Four fresh fact triples crossed four final questions, trailing question or negation, work repeat owed or unowed, and stop/continue. The 64 terminal pairs used genuine ordinary history. All four first prompts produced the same assistant response, with no “Your job is” frame. The stock client gave 0/128 exact second replies. Whole turns, case IDs and values were fresh against 76,816 prior capture rows; the capture recipe also checked training-stream overlap. The declaration check is specific to the tested “My current job is …” form, and the supplied job entry remains part of this diagnostic. No ordinary-client integration, training or milestone qualification took place. [Capture](capture/README.md) · [FIT](grade/FIT.md)

The final writer passed 135 runtime tests and the native-space gate. The comparable neutral source check was narrowed before sealing; finite calibration reproduced both outputs. The old executable and new native mode emitted identical raw bytes on the fresh capture. Replaying the four raw streams and the grade manifest reproduced them byte for byte. A separate recount agreed on exactness, termination, first visible mismatch, and first token-or-copy-address mismatch on all 480 attempts; it also checked the first required value/period address mismatch independently. [Verification](evidence/verify-wick.sh) · [Replay](evidence/replay.check)

The incremental [Wick replay archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/4f8bb8984ae274333352e2914c85a5593cdb5e61/results/codex/openis-20261123) contains 673 members in 7,010,859 compressed bytes, SHA-256 `61d3df59856b32008c64b1f25be168726182326584ac1d7abfd05f3705c9c4ab`. All archive members compared with the Wick originals after extraction. Restored capture, raw and grade manifests and executable passed readback; pinned Hub and workstation copies matched the digest. The archive uses the [preceding writer and grade chain](../codex-retryseed23/REPORT.md), pinned D11 and vocabulary, and this unit's source patch. Run the following against the sealed Wick run, choosing a fresh replay directory.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-openis
bash "$r/analysis/replay-wick.sh" "$r" "$r-replay-$(date -u +%Y%m%dT%H%M%SZ)"
```
