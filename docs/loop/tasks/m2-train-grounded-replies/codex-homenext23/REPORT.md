# First home continuation and job-opener evidence on Wick

Codex · [M2 grounded replies](../../../../roadmap/items/m2-train-grounded-replies.md) · [Order](ORDER.md)

Enabling both changes reduced exact returned replies from 128/128 to 96/128. The assistant successor corrected the first bad token in all 32 reached first attempts. The next lookup immediately returned to the start of the same assistant phrase. Job-opener evidence suppressed all 32 retries without changing a single first-pass emission. Each suppressed retry had been rescuing an inexact reply. All 32 accepted wrong replies nevertheless emitted EOS. [Grade report](grade/results/report.json) · [Matched operator checks](evidence/operator-check.json)

| First-pass treatment | First exact | Retried | Inexact first replies retained | Returned exact | Both terminal variants exact |
|---|---:|---:|---:|---:|---:|
| Native with verified job opener | 96/128 | 32 | 0 | 128/128 | 64/64 pairs |
| Authenticated assistant successor | 96/128 | 32 | 0 | 128/128 | 64/64 |
| Verified job evidence | 96/128 | 0 | 32 | 96/128 | 48/64 |
| Successor and job evidence | 96/128 | 0 | 32 | 96/128 | 48/64 |
| Same-token user address offered for the assistant successor | 96/128 | 32 | 0 | 128/128 | 64/64 |
| Same-token neutral address offered for job evidence | 96/128 | 32 | 0 | 128/128 | 64/64 |

Exact requires the complete expected token sequence through physically emitted EOS, original copy-value and period addresses and the audited opener sources on the targeted path. Text-only scores agreed. No exact first attempt was discarded. The 96 previously passing first attempts were unchanged in all arms. The 32 reached cases used “What place did I give when describing my job?”, eight per fresh fact triple. Both terminal instructions and both trailing rival types were represented equally. The other three wordings passed on all 96 first attempts. These figures are paired outcomes on repeated factors. [Design](capture/design.json) · [Paired counts and terminal strata](grade/results/report.json)

## Where the first wrong token moved

Native first attempts emitted a second ` You` where ` live` was due at zero-based output offsets 9 (8 replies), 10 (16) or 11 (8). The authenticated assistant successor made all 32 reads from the next address in the actual assistant turn. The new first error was ` You` for ` in`, one step later in each reply: offset 10 (8), 11 (16) or 12 (8). Both successor arms matched two home-opening tokens before the home gate closed; neither reached the current user's home value on any of these first passes. The job-evidence-only arm kept the native first error. Both wrong-address offers were refused on every reached row, and removing their diagnostic receipt reproduced the native pass traces. [Native errors](evidence/native.factorial.json) · [Combined errors](evidence/both.factorial.json) · [Home-source progress](evidence/both.home-read.json)

In case `04c9625764fa…`, output 9 copied the original job period from address 17. Output 10 read ` You` at assistant address 24. Output 11 correctly advanced to ` live` at 25. At output 12, with incoming cursor 25, form 67 selected 24 again, emitting ` You` instead of ` in` at 26. The source tape at 24–26 held the complete three-token opener. [Original steps and addresses](evidence/both.home-read.json)

## Why retries fell

After the verified job opener at output 2, the job was copied from the original fact through its period. The evidence arm authenticated that physical copy and marked the specific competing form misses (1223, 33 and 9, three per row) as accounted for by the verified alternative job read. The original failed pointer candidate was preserved in each receipt. Across 32 rows that changed 96 event dispositions and left zero unresolved misses. The earlier retry rule still retried exactly when the first attempt had an unresolved miss. It had no remaining signal for the later broken home opener. Evidence had identical first-pass token/source steps to native; adding it to the successor likewise preserved all first-pass steps of the successor-only arm. Each evidence-enabled arm used 128 attempts; the other arms used 160 each. No speed gain was measured. [Per-event evidence](evidence/evidence.factorial.json) · [Isolation](evidence/operator-check.json) · [Guard and finite stale-address calibration](writer/README.md)

Keep native selective retry as the comparison baseline. The next test should carry the verified assistant opener’s bounded span through its final ` in`, release at that endpoint, and trace whether the existing writer enters the verified **current-user** home address. A wrong-role ` in` address with the same token can check the boundary. Record the gate and cursor at release and continue to score the entire reply through EOS. Reconsider job-based retry suppression only alongside evidence that later required reply work completed. This experiment supplied no such evidence.

## Scope, replay and archive

All scoring ran on Wick against the same frozen integer artifact. The ordinary client produced 0/128 exact second replies. Four first prompts yielded one distinct actual first-assistant response. The diagnostics receive the inherited job-value coordinate and use the tested job declaration and home-opener forms. The two wrong sources exist in every prompt. Previously captured values, turns and IDs did not overlap this panel; full utterances and source value strings were checked against the pinned training stream. This is a serving diagnostic with no training, deployment or milestone change. [Capture](capture/README.md) · [Predispatch FIT](grade/FIT.md)

The original binary and the rebuilt native mode agreed byte for byte. A new-output-directory replay reproduced all seven raw streams, six sets of per-attempt grades and the paired report. An independent value/period source recount agreed on the exactness, first visible mismatch, first token-or-copy-address mismatch and termination of 896 attempts across the six comparison arms. The dedicated grader also checked the physical addresses of the targeted assistant and job opener reads. All 135 inherited runtime tests passed. [Readback](evidence/replay.check) · [Independent comparison](evidence/verify-wick.sh)

The incremental [replay archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/02ef34f6be3eec5d08e64a0aab921ca1a728e776/results/codex/homenext-20261123) has 711 members, 9,178,062 compressed bytes and SHA-256 `f16aa58a274ca511506c2fb03ba023a436961cc5ac34973c9e60234fc31d9c65`. Member comparison and capture, raw, grade and binary checks passed on extraction. The pinned Hub download and workstation copy matched the checksum. The [previous experiment](../codex-openis23/REPORT.md) identifies the source overlay, D11 and vocabulary lineage. To replay from the sealed Wick directory, choose a new destination.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-homenext
bash "$r/analysis/replay-wick.sh" "$r" "$r-replay-$(date -u +%Y%m%dT%H%M%SZ)"
```
