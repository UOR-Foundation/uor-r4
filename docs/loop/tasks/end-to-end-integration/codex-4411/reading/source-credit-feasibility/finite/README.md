# Four-lane source-credit omission fixture

This host fixture checks the signed snapshot, four-lane reduction and K/V-only omission arithmetic. It uses the source positions, prediction times and lane selectors from the first block of the authenticated [natural-credit packet](../../natural-credit-matches/packet/README.md). All gradient words and independent stock references are synthetic. The Wick runner reads the compact receipt and treatment projection only.

The five-word flat layout represents another bank, the contiguous K/V/Q banks, and a final other-bank word. One signed 64-bit word stands in for each bank. The fixture accumulates position contributions in backward time, then stores the unsigned after-minus-before difference at each original forward position, interpreted as signed `i64`. The host reducer uses wrapping addition, as the [4410 observer](../../../../codex-4410/device/observer.patch#L82) does when [reconstructing its isolated stock banks](../../../../codex-4410/device/src/main.rs#L340). This matches the [stock CUDA helper's unsigned 64-bit atomic addition on signed words](../../../../antigravity-7/butterfly-v4/src/butterfly_kernels_v4.cu#L191).

The per-lane observations must reconstruct each lane's K/V/Q words from four independently specified full flat references. Those full references must reduce to a separately specified stock group. An omission subtracts only the selected K and V contributions from that same group. Q and both other-bank sentinel words retain their exact bit patterns.

| Treatment | K removed | V removed | Resulting flat words |
| --- | ---: | ---: | --- |
| Null | 0 | 0 | `[46, 214, 8, 106, -46]` |
| Requested | 0 | 12 | `[46, 214, -4, 106, -46]` |
| Rival | 48 | 22 | `[46, 166, -14, 106, -46]` |

The requested K subtotal crosses the signed wrap boundary and cancels to zero with a nonzero contribution from every lane. Explicit before-and-after snapshots test both directions across that boundary. Four wrong-site positions also have valid, nonzero synthetic credit. The selector rejects this same-width decoy, and the fixture verifies that a width-only policy would produce the wrong witness. Opposite one-word corrections to two lane references preserve the full group exactly but fail individual conservation. Mutating an unrelated group word fails the full-group reconstruction.

## Wick reproduction

Stage `source_credit.rs` and `run-wick.sh` together and invoke:

```sh
./run-wick.sh /mnt/plexpool/uor-r4-corpus/runs/NEW-FINITE-SOURCE-CREDIT
```

The completed run is at `/mnt/plexpool/uor-r4-corpus/runs/codex-4411-natural-credit.nbwttXcj/finite-credit-run-v1`. Its member manifest SHA-256 is `64cc83c4b66eea0346402d7e0dcda88e1e576367e59d55f06ddc717a627df67f`. The text receipt SHA-256 is `a847792197e2457cd5d9a269ecdd524bfe2cd4bbb293f685a8dfbad9189f26e1`. The dependency-free Rust tool runs without a model or GPU and needs no held data.

## Physical device test still needed

[codex] Wick now has a compiled synthetic driver for this test at `/mnt/plexpool/uor-r4-corpus/runs/private-kv-omission-aot.VGc3lgec`. The whole-directory member manifest has SHA-256 `bea418c2fd34c58969aec97202a743c082354ca7188885bcbcae5f8e680590a0`. Its README records the stock inputs and reproducible build. The SM89 cubin (`c650119d7b634992d6431d5f07d966c9d55ba49c2ea1684552a5a28eb1174e04`) redirects layer-4 K and V parameter-gradient writes into a separate signed buffer for each lane at the selected original input times. The evaluation and optimizer kernel text and constants matched stock byte for byte. The compiled driver (`f62d025ed05c934b3eb8394dcab42b11caf497dca341f032e3632086c48a8c53`) admits synthetic inputs only. Its host checks rejected a same-width wrong site, EOS, padding and invalid mask bytes. A physical run must still establish nonzero credit at the planted sites and pass the gradient, carry and optimizer checks below before using this intervention on a learned checkpoint.

1. Use the pinned 4411 stock cubin and the 4410 observer rebased onto that exact CUDA source. For a physical finite fixture, measure four-block stock loss, supervision, final carry and shift, and the full flat gradient from reset. Then replay each of the four lanes independently from the same starting state. Compare each observer read with an uninstrumented one-block stock launch, including the full flat buffer, loss, count, and final state. The 4410 snapshot is valid only with a single block because the observed banks are shared across blocks.
2. Compare the observed per-time K/V/Q sums to each full isolated stock bank. Compare the wrapping sum of all four full isolated buffers to the observed four-block stock buffer word for word. Also compare per-lane loss/count and terminal state to their four-block counterpart. A cancellation or time-index error can preserve the complete sum, so qualify source membership independently. A planted nonzero same-width wrong-time control and a separate in-kernel finite subtraction or write-gate oracle should agree on the selected absolute times and banks.
3. For the physical omission test, leave the cached forward trajectory, aligned targets and ordinary masks intact. Subtract only the approved K/V writes and read back the entire flat gradient. Check null, requested, rival, and the planted signed-cancellation case against the independent device oracle. Verify Q and unrelated banks bit for bit. Before drawing a conclusion about effective updates, run the stock optimizer from identical parameters, moments, seed and step and compare saved state and rounded words. Model behavior and ordinary output require their own matched measurement.

The fixture establishes signed host arithmetic and fail-closed joins. A passing fixture does not establish the physical device attribution, optimizer response, or ordinary model behavior.

## [codex] Prepared path from training credit to ordinary output

[codex] A prospective Wick fitter now reads the sealed two-article packet, opens the frozen 4408 checkpoint, and restricts the stock optimizer to layer-4 K/V. The stock baseline, zero-redirection control, omit-requested and omit-rival fits use identical teacher histories, whole-answer supervision and natural EOS. Each update resets recurrent session state while preserving learned weights and optimizer moments. The zero-redirection control must reproduce stock. The readback distinguishes no source credit, cancellation, and a gradient change that never changes a saved weight. The fitter can serialize an ordinary checkpoint. Its physical qualification and real fits remain unrun. The source and offline binaries are retained at `/mnt/plexpool/uor-r4-corpus/runs/private-real-kv-fitter-v2.1.FSQonpvR` with reviewed member-manifest SHA-256 `a2713d5b00fea64365e4367ee39ebc6c3dfc1a878c3a377cf759fff78771dccc`.

[codex] The four directional blocks have strides 213, 213, 300 and 300. Over 32 sweeps, each fit has 128 optimizer updates, 130,816 causal lane transitions in one pass, and 3,072 supervised original IDs, including 512 EOS. The three redirected fits each run an additional stock backward pass per update to check the signed credit. All four together therefore schedule 896 grouped backward passes, equivalent to 915,712 causal lane transitions. Dividing by the earlier stock measurement of 357–358 transitions per second gives roughly **43 minutes** before extra comparison, hashing, transfer, qualification and ordinary scoring costs. That is a planning estimate. Wall time for the new fitter is unmeasured.

[codex] The cold ordinary outcome reader has a label-free projection, rejects wrong, truncated and duplicate captures, and counts all 12 unique replies once. A planted wrong-source predictor got 0/12, a planted 9/12 predictor still completed zero articles, and a perfect predictor got both articles through EOS. Wick stage `/mnt/plexpool/uor-r4-corpus/runs/codex-4411-credit-ordinary-reader.JWOkDgfE` has member-manifest SHA-256 `53c2191a064524604fb27501c203e2fbeb7d3c28caa20b7a5df7f36f5d4eb850`. These are TRAIN passages containing affirmative facts. The experiment can test question-specific use of a learned fact. Quotation, denial, role exclusion, fresh wording and open-ended conversation require their own evidence. [Packet and control ceilings](../../natural-credit-matches/packet/README.md)

[codex] The ordinary five-checkpoint launcher is staged on Wick at `/mnt/plexpool/uor-r4-corpus/runs/private-kv-ordinary-launcher-v2.KvcbOk9B`. The member list has SHA-256 `dec2d7fc69384a347196e5feb5a11916edb2fb1660d10581ce98c8b639c86cbb`. It handles the frozen parent without inventing a fit receipt and requires a separately bound saved artifact for each fitted arm. Each row starts a cold ordinary client with a 32-token cap. Host fixtures exercised a complete capture, wrong identities, and failure at row seven. All actual ordinary outcomes for these prospective fits remain unmeasured.
