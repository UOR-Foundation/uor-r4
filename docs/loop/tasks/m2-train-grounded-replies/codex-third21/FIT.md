# [codex] Independent third-period lookup review

**FIT PASS, 2026-11-22T01:42Z, before fresh policy dispatch.** The non-author reviewer verified the sealed prompts, built a separate frozen-tokenizer reference, replayed the finite trace and compared native controls against the archived #4150 verified trajectories. This is frozen D11 integer serving on Wick’s AMD Ryzen 9 9950X, a bounded M2 diagnostic of the stop/continue choice after `[job, home, job]`. The 64 matched pairs probe a causal bottleneck after #4150 retained 12/192 exact replies. The unit makes no optimizer updates or milestone qualification measurement.

- Verified `PRESEAL.sha256`, `CAPTURE.sha256`, and the six frozen executable, D11, tokenizer and TRAIN inputs. The 128 raw scripts and transcripts supplied all 64 real-history matched pairs, eight value pairs with both assignments and four wordings. Only the final action differs across each pair. The complete target is independently reconstructed through EOS, with one shared 19–27-token prefix before the stop EOS. References take 20–28 tokens for stop and 27–37 for continue. Re-scanning the pinned TRAIN stream gave zero exact matches for 144 complete user turns and 16 values. The captured index of 1,664 prior rows overlaps on zero IDs, individual full turns or values.
- The strict writer dispatch holds only opaque ID, role, prompt, ordinary reply and original job/home entry addresses. The native probe receives one process-wide constant policy per invocation, and its fixed populated slot targets are the artifact’s EOS and the existing home opener `617`. Both populated arms use the same two-row overlay and right-count threshold. At the guard the state selects existing ranks or continues with the existing fallback and retry logic. The preserved original lookup is observational. The overlay is local to that decision, applies only when the carry reports an actual pending restore after its period, and leaves ordinary post-lookup forms, cursor progression and writer logic in place. Correct and swapped assignments are reconstructed independently in grading from the same prompt’s constant-state outputs.
- Nine finite raw records match across clean builds. Native chooses its ordinary `1100`. The nothing mask rejects that viable non-EOS entry and takes the native suffix fallback `777`. The missing home row also takes `777`. Matched empty placements cause native row resolution to emit EOS `1` and home opener `617`, respectively. The next read after `617` uses original form `9` to emit `2097`. Both stored-row positives select their native entries, occupied rows are preserved in both populated arms, and a cap at the period skips the guard. An unknown policy is rejected before artifact load. Both runtime suites passed 61 tests.
- Native and clean native are byte-identical on all three archived calibration packets. Removing only the new `third_period` trace field gives full verified trajectory equality against the archived #4150 results on 128, 192 and 192 prompts (768 passes, 256 restored lookups). All 256 original form lists omit 1553. The explicit one-lookup Home state follows the existing [remaining-state semantics](../../../../labs/question-causal-state/remaining-form/README.md).

| Predispatch identity | SHA-256 |
|---|---|
| `capture/PRESEAL.sha256` | `a2e2c25d411ae3ab4b8ab92b84f5201acb29d408acb9c33cdd298e8e3fe74071` |
| `capture/CAPTURE.sha256` | `8bab4bd9688a224a928ac89355e355244ea274c196b22a1720c75201ed16117d` |
| `capture/home-writer-input.json` | `59d213db3151119a443a5dbb6b670dccd246b746166e27ccd7275c488186fb2c` |
| `audit/cohort.json` | `d01d2a5bf214d7ae2cb38ddda2f2952871672794532fefdce537943236a8d2` |
| `audit/finite.json` | `6f13f6c665a0ddc117aa29df59bb0a0c5dd752337b7923bea03eee4df0ac93de` |
| `audit/gold.json` | `80af79e5571258ba8786c3fb2d26698398f1ea4bd95a278cbc5060861ff8d2d6` |

An advantage for stored correct-state routing over same-prompt swap would support existing useful lookup coverage. Empty rows with a functioning populated control localize the missing continuation support to the queried address. A populated opener followed by an incorrect ordinary read localizes an additional dependency after that opener. Compare both first-pass and returned exact replies and matched exact pairs before crediting completion.

## Independent verdict after dispatch

All 128 second turns reached the writer in each arm. In each class, 32/64 first passes reached the guarded lookup after the exact three-sentence prefix, and 32/64 first passes were discarded and retried. Every reachable guarded lookup matched the independently encoded boundary. Both populated arms installed the same two entries on all 64 guarded passes. The original form list omitted form 1553 on all 64. Both stored states found zero present rows, zero populated rows and zero qualified entries at those lookups, then used the existing ladder on all 64. The populated states each found one present row and one qualified slot for the queried form.

| Policy assignment | First exact stop / 64 | First exact continue / 64 | First exact pairs / 64 | Returned exact stop / 64 | Returned exact continue / 64 | Returned exact pairs / 64 |
|---|---:|---:|---:|---:|---:|---:|
| Native | 6 | 6 | 0 | 6 | 6 | 0 |
| Stored correct | 6 | 6 | 0 | 6 | 6 | 0 |
| Stored swap | 6 | 6 | 0 | 6 | 6 | 0 |
| Populated correct | 32 | 6 | 6 | 32 | 6 | 6 |
| Populated swap | 0 | 0 | 0 | 0 | 0 | 0 |

On 32/32 correct-state populated continuations that reached the lookup, the guarded read produced the intended fourth opener `617`. The immediate next read emitted `2097` through the suffix ladder all 32 times. The first home-value ID agreed with the reference all 32 times, with zero addresses reported for those reads. The full fourth-sentence text agreed on 30/32. On two trajectories the first mismatch was a later home-value token, `625` expected and `1734` emitted. On 24 trajectories the first mismatch was after the complete fourth sentence, EOS `1` expected and job opener `2997` emitted. All 26 wrong reads were ladder emissions with no source address. Six reached continuations completed exactly. Native and both stored states opened the fourth sentence on 26/32, with correct first home-value IDs and no addresses on all 26. Their 20 downstream errors split into two later home-value errors and 18 expected EOS errors. The populated intervention increases exact stops and matched pairs on this panel. It leaves the continuation-exact count unchanged.

The audit validates raw emitted token/source transitions, verifies the original lookup and native fallback, and compares the entire trajectory to the old verified packet on the same fresh dispatch. The pass-local state changes only the guarded lookup. If the selected token and source match Native, the subsequent raw steps, terminal outcome and retry disposition match exactly. For all other cases, the subsequent form reads use the original forms. Each of the five full raw streams matches its clean replay byte for byte. Running the independent audit separately over primary and clean raw outputs gives identical trace and grade files. The per-row grades include first wrong or missing token, the next read after the fourth opener, and the first wrong downstream read, with its native entry and address fields.

| Final Wick audit receipt | SHA-256 |
|---|---|
| `audit/PREDISPATCH.sha256` | `5ff96a3a5be5a131fc577fea0b9bfa47c94e87924d61c7fc8b06bd1347a472d1` |
| `audit/primary-trace.json` | `fa90055f3af8bcba0a01febfbd767bf5deb49fe3769c1269da3e1a6c2b49cd09` |
| `audit/primary-grade.json` | `c8a8edf0c5bfc1aa4cbef1f711f7e4669cf40bab3b056d7200759c6165af7aec` |
| `audit/fresh-byte-parity.txt` | `40dde764bf5bea118efb244edde728ebc1b870c602c10f56c080eebf39d662a8` |
