# Independent fresh readback

The direct cursor recovered 96 intent-matched replies and regressed none of the 160 baseline passes. The checks use the first physical pass and the actual retained pass, comparing complete tokens through their first EOS.

| Scope | Rows | Baseline exact first and retained | Direct exact first and retained | Retained recoveries | Retained regressions |
| --- | ---: | ---: | ---: | ---: | ---: |
| Intent matched | 256 | 160 | 256 | 96 | 0 |
| Intent matched, ending now | 128 | 80 | 128 | 48 | 0 |
| Intent matched, ending present | 128 | 80 | 128 | 48 | 0 |
| Fixed nothing | 256 | 80 | 128 | 48 | 0 |
| Fixed home | 256 | 80 | 128 | 48 | 0 |
| Intent crossed | 256 | 0 | 0 | 0 | 0 |

Both retained replies were exact on 80/128 matched stop/continue pairs in baseline and 128/128 in direct. In each ending the count rose from 40/64 to 64/64. Both arms performed an actual retry on all 256 rows in each fixed state, and none of those retries changed the emitted token sequence. The direct arm retained the authenticated entry and `is` evidence and recorded 1,008 unresolved events on its 256 intent-matched first passes, versus 512 in baseline.

Across both fixed states, all 512 baseline first passes sourced the first token after the repeated value entry from the earlier generated job sentence at `prompt.len()+4`. The token was correct in every row. In the intent-matched baseline failures the first wrong token fell later. Thirty-two rows first went wrong at zero-based reply offset 19, with a source in the second generated home sentence. Sixty-four rows first went wrong at offset 22, with no addressed source. The actual retained pass had the same error census.

All 1,024 direct first and retry passes consumed original declaration address 12 immediately after address 11, preserved the preceding physical trace, and emitted each consecutive source through the first period. In both passes the following native lookup saw the period address. It emitted EOS for each `nothing` execution and recorded a `released` action for each `home` execution.

The Wick seal checks the full raw readback and fixed-state inputs. The compact JSON is a derived view of the sealed counts. [Fresh seal](FRESH.sha256) · [Compact counts](fresh-summary.json) · [Independent replay](SOURCE.md)
