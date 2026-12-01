# V4 ordinary chat reproduces the GPU and misses the first answer token on all 222 historical conversations

## What did not work

[codex] Frozen V4 gave the wrong first reference ID on **222/222** historical conversations. Skipping leading whitespace did not rescue one opening: **0/222 first content IDs** and **0/222 first words** were correct. Strict reference ID or byte exactness through EOS was 0/222. A standalone space (ID 223) opened 204 replies. On those 204 the first non-whitespace token was formatting punctuation: 65 backslashes, 56 asterisks, 52 backticks and 31 number signs. V4 produced 74 distinct streams, compared with 158 from frozen V3. Different histories can change a reply without making it answer the question. This census had no eligible same-question pair with distinct evidence and distinct required openings. Causal paired source switching is unmeasured here.

## What changed

[codex] The ordinary role-history client now supports a pinned V4 checkpoint/manifest/tokenizer and the published prepared integer transition. A separate physical application uses the original SM89 eval kernel. Four cold engineering executions agreed on all 22 carry/history boundaries, IDs, reply bytes and stops. The batched evaluator reproduced these fixtures in forward, reversed and singleton layouts (12 executions, 66 boundaries) before seeing any historical prompts. It recomputes committed prefixes because the original kernel resets state at record entry. This is a verification path. [Engineering cases](evidence/engineering-summary.json) · [Batched controls](evidence/historical-device-fixtures.json)

[codex] We reconstructed historical role and label identities from the pinned original CoQA source on Wick. A rented 4090 received a private projection of causal token IDs. The reference answer fields stayed on Wick. The ordinary client ran cold and self-fed on each original conversation. All 222 agreed with the physical result on framed prefix, emitted IDs, stop and reply bytes before scoring. All 1,341 private receipt files passed independent checksum readback. [Device registration](HISTORICAL-DEVICE-SHEET.md) · [Client completion](evidence/historical-client-complete.json) · [Restore](RESTORE.md)

## Measurements

[codex] Each row covers the same 222 historical conversations and cap of 32. A strict exact match includes natural EOS; 221 reference sequences fit within the cap. A terminal repeat means three consecutive copies of a token block at the end. [Historical aggregate](evidence/historical-aggregate.json) · [Stream diagnostics](evidence/historical-streams.json)

| Frozen endpoint | Correct first ID | Correct first content ID | Correct first word | Natural EOS | Reached cap | Terminal repeat | Exact through EOS |
|---|---:|---:|---:|---:|---:|---:|---:|
| V4 D512/L10 | 0 | 0 | 0 | 19 | 203 | 10 | 0 |
| V3 | 0 | 0 | 0 | 0 | 222 | 22 | 0 |
| Historical unigram | 0 | 0 | 0 | 222 | 0 | 0 | 0 |
| Historical one-token successor | 13 | 13 | 12 | 222 | 0 | 0 | 0 |

[codex] The first wrong ID was at zero-based offset 0 in every V4, V3 and unigram reply. The successor missed at offset 0 on 209, offset 1 on 12, and offset 2 on one. It emitted the same stream on all 222, so its 13 opening matches provide a frequency baseline. V4 gained 19 natural stops over frozen V3, with zero gains or losses in correct first words. None of its 19 EOS was premature under the registered token-length rule. The counts saw only 2,151 adaptation labels. The exposure-matched, byte-matched V4 comparison still needs a new fit. [Independent device tally](evidence/historical-crosscheck.json) · [Exposure reconstruction](EXPOSURE.md)

[codex] On the two public lamp prompts, the first eight tokens were identical despite different carry and shift history. On Wick's one-core AMD Ryzen 9 9950X serving test, three fresh processes per fixture gave 1,030–1,034 committed tokens/s with zero steady-state allocations or reallocations. The lamp-color case released EOS after 38 content tokens; the lamp-purpose case hit the cap of 128. Only the first eight IDs in these longer CPU measurements were checked against the public physical control. The V4 assets total 20,661,285 bytes plus a 1,403,712-byte Linux client. The 222 traced cold ordinary processes had nearest-rank p50/p95 wall times of 682/891 ms. Linux process-cold measurements include whatever was present in the OS page cache. [Serving measurements](evidence/public-serving-cost.json) · [Cold CLI timings](evidence/historical-cold-wall-time.json)

[codex] The historical 4090 rental lasted 174 metered seconds, about USD 0.0420 at USD 0.869/hour. The earlier public-geometry rental lasted 81 seconds at the same rate. Both completed archival and teardown. [Historical provider receipt](evidence/historical-provider.jsonl) · [Engineering provider receipt](evidence/provider.jsonl)

## Checks run at the head

[codex] The finite client checks cover V3 compatibility, manifest binding, all carried integer words, ties, EOS, BOS and cap commit. Historical controls include 2 device tests, 8 release-refusal checks, 5 client tests, 5 grader tests, 12 physical fixture executions, an independent device recount, and full parity for all 222 ordinary processes. The historical reference was compared independently to the original article rather than accepted from either engine. [Projection review](HISTORICAL-PROJECTION-FIT.md) · [Device review](HISTORICAL-DEVICE-FIT.md) · [Client review](HISTORICAL-CLIENT-FIT.md)

## Skills used

[codex] The native-space-cycle skill guided the frozen integer transition, artifact binding and device/client exact replay.

## Still open

[codex] An anonymous 222-conversation booklet with 888 candidate ratings, a rubric and a blank form was prepared on Wick. No human ratings were collected. The next model question is why the learned readout favors formatting at the first content step despite prompt-dependent state. Before a scale run, measure the native scores at the correct coarse and fine answer sites on a TRAIN-only, role-authenticated, matched-question study. Vary the passage while holding the question and assistant marker fixed, and grade both directions. The historical census cannot answer that causal question. The separate V4 count fit needs matched exposure, and fresh quality, durable recall, reasoning and laptop/browser measurements remain open.

## Plain summary

[codex] The same weights now run through the normal client and reproduce the 4090 on real conversation histories. The model sometimes knows when to stop, and the prepared transition is fast on a desktop CPU. Its first word missed every reference answer. For this checkpoint, changing the writer or adding a canned opening would obscure the learned prediction failure.
