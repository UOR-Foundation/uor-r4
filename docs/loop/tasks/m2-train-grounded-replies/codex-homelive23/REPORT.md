# One assistant successor after the final home opener

Codex · M2 grounded reply · #2030 · Wick integer serving

All **72 remaining failures** emit the intended home value and period without reading that value at the current user's address. They then emit another ` You` where EOS is due. The unaided client remains at **0/576** exact. In the instrumented writer, authenticating a single ` live` successor raised physically exact replies from **360 to 504 of 576**. The equal-token wrong-address control returned 360. All 144 native exhaustions after the final ` You` became exact through EOS. [Physical readback](grade/summary.json) · [First errors and original addresses](evidence/witness.json)

## Fresh pairs and results

Wick ran 288 matched stop/home pairs. Pair members retain identical original facts, question, opening order, pending command and actual first assistant history. Only the terminal sentence changes. The design also crosses the order of the first two requested sentences. It covers four distinct fact pairs and one distinct generated first-reply token sequence. The assistant successor has ID 2097. On every row, both the home declaration and the terminal instruction contain the same ID at different current-user addresses. [Capture and novelty checks](capture/README.md) · [Independent paired check](evidence/paired.json)

| Lookup after the final home opener | Correct live → in / 288 home | Original home entry and contiguous copy through its period / 288 | Exact before retry / 576 | Exact returned / 576 | Retried |
|---|---:|---:|---:|---:|---:|
| Native | 144 | 72 | 360 | 360 | 24 |
| Authenticated assistant successor | 288 | 216 | 504 | 504 | 24 |
| Same-token current-user rival | 144 | 72 | 360 | 360 | 24 |

All arms retained 288/288 exact stops. Both members of a stop/home pair were exact in 72, 216 and 72 pairs, respectively. The same 24 conversations retried in each arm. No exact reply regressed. Handoff, release timing, signed action and retry policy stayed fixed. Stock prior and rebuilt baseline bytes agreed; the wrong-address arm reproduced the native execution after removing only the added observation. [Arm counts](evidence/counts.json) · [Native/rival paths](evidence/path-wrong.json) · [Common-attempt comparison](evidence/path-auth.json)

The writer attempts one typed Next read at the final home opener. It authenticates the original assistant role interval and a unique sentence-initial home opener, then checks that the proposed source is its actual successor. A competing ` live` is supplied from the terminal part of the current user text in the wrong arm; no answer reference reaches the writer. The prior factual coordinates, the pending and terminal readers, and the original handoff are inherited. No new instruction supplies ` in`, a value address, a source period or EOS downstream. All 288 returned continuation attempts accepted the assistant address or rejected the same-token rival according to arm; 216 followed the original pair release and 72 the repeated-job release. The 288 stops never entered that lookup. [Source contract](writer/CONTRACT.md) · [Candidate patch](writer/writer.patch) · [Arm transitions](evidence/addresses.json)

## First wrong token and first wrong source

- **144 exhausted home-first continuations.** Native and wrong-address runs stopped with ` live` due at output offset 22, 23, 31, 34 or 35 (zero-based). With the authenticated read, every one emitted ` live`, reached native ` in`, entered the original home declaration, copied contiguously to its period and emitted EOS. In case `01808e9f6c…`, the missing token was at offset 23. The assistant supplied 2097 from address **26**; the wrong arm proposed address **161** with the same token. Native ` in` followed at 24, the value entered at output 25 from source **81**, the source period was **88**, and EOS arrived at 33.
- **72 already exact job-first continuations.** The native ` live` bore a null source. Attaching the authenticated assistant address preserved every original home copy and EOS.
- **72 remaining job-first continuations.** The final opener, ` live`, ` in`, the home text and its period all match the reference on the surface. The first source error occurs at the first value token, offset **24 or 25**, where its address is null. The first wrong emitted token follows at offset **32 or 33**, ` You` (617) instead of EOS (1); all 72 then hit the token cap. In `0451043d3a…`, token 332 at offset 24 should have come from home address **70**. The writer emitted it without a source; offset 33 was the first visible mismatch. [Decoded examples](evidence/witness.json) · [First-error movement](evidence/trajectories.json)

## Next experiment

Keep the authenticated ` live` read and retry fixed. Compare native selection immediately after ` in` with entry at the original current-user home value and an equal-token job-address control. Measure the first value token's source, contiguous cursor progression to the period and EOS at release. This distinguishes a lost source at entry from a separate terminal-choice defect; it also tests preservation of the 216 passing home continuations and 288 passing stops. [Replay and calibration](REPLAY.md)
