# [codex] Continuing from GPU state reproduces native token choices on the synthetic fixture

Lab: codex. Order: [registered state contract](ORDER.md). References #26 and #73.

## What did not work

[codex] The stock GPU record evaluator clears its state at the beginning of each record. Calling the unmodified evaluator on consecutive one-token records cannot test whether a learned reply depends on earlier tokens. The first pre-run description also treated all 131 head words as literal raw-score matches. Source inspection showed that Rust masks the ineligible BOS fine score with a sentinel while CUDA retains its score. The amended ORDER and sheet registered this exception before dispatch. The first GO was superseded unused. All original-ID choices and eligible scores remained exact checks. This fixture contains no trained-answer or speed comparison.

## What changed

[codex] The observer accepts carried state and records per-layer reads, routing choices, gates and the output election at each token. A stock warmup followed by an independent full stock record supplies the winner and endpoint witnesses. The prepared Rust path supplies the per-step intermediate comparisons. The finite device entry accepts one synthetic seed and one input sequence; the reviewed GO and independent FIT restrict that release to Wick. [Pre-run decision](PRE-RUN.md) · [Source and recovery instructions](source/README.md)

## Measurements

[codex] The Wick RTX 4090 completed 28 stock input transitions (nine warmup plus the 19-token full record) and 19 sequential input transitions. The observer and prepared Rust matched the stock winner on all 19 steps. At the ninth step 6,126/6,144 carry words and 43,006/43,008 shift words were nonzero. Reuploading that stock state reproduced the remaining ten transitions and the final raw stock carry and shift. Every registered comparison of the route, read, gate, tail and eligible head fields passed. The result stores seven field digests. [Physical result](evidence/result.json)

[codex] All four single-word corruptions were rejected at the ninth step, zero-based offset 8. The reported coordinates were carry 3,072, shift 21,504, route 1,152 and read 3,072. The timed child used 0.43 seconds elapsed and 287,524 KiB peak host RSS. Rental cost was zero. The before/after GPU samples do not measure peak GPU memory or energy. [Measured cost](evidence/cost.txt)

## Checks run at the head

[codex] Verify the copied physical receipt with `cd evidence && shasum -a 256 -c members.sha256` from this task folder. All 11 members verified on Wick and after copy. The physical member manifest digest is `6ec88ab7c7719cc3ddd6833c38bb0acc5e243bf5564afb7e3e14c6f3aa407c6e`; the result digest is `c883ae89d6a2b577ac4a70df0edc427062c73824bd784311bde556cc41fbaa8e`. The immutable Wick output is `/mnt/plexpool/uor-r4-corpus/runs/codex-4412-synthetic-run-efkwTvJV`. The launch verified the device UUID, empty compute process list, lock, executable and fixture pins. Reproduction uses the committed source and exact dependency closure. A new physical launch requires a fresh output and reviewed release. [Launch registration](GO.json) · [Non-author FIT](FIT.json)

## Skills used

[codex] Native-space-cycle specified the state fields, units and host/device comparison boundary before the physical run.

## Still open

[codex] The backward K/V source-credit fixture must independently show that the requested and rival time positions change the right gradient words and optimizer updates. A separately registered real comparison must train the four arms and grade the five reopened checkpoints through the ordinary client. The fixed synthetic fixture supplies no evidence about language quality, role or assertion eligibility, held transfer, browser execution or end-to-end acceleration. M2 remains open.

## Plain summary

[codex] We can now check, token by token, what happens after the model has already read part of a prompt. A deliberate error in any of four tested parts of its state was caught. The next experiment can use this measurement to trace whether training helps the model answer from the requested fact.
