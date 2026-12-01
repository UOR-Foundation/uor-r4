# [codex] Can trained D11 weights answer from the edited fact?

Lab: codex. References #73 and #26. Two previously opened TRAIN articles, 12 literal conversations. [Registered experiment](ORDER.md) · [Frozen scoring criteria](SHEET.md)

## What did not work

[codex] The original proposed client compiled historical floating-point code. The first restored training host selected an older serving dependency and carried prohibited CUDA vendor sources. We rejected both before model execution. The replacement ordinary build reproduced all 54 registered project source files from Git plus its patch. The replacement GPU host used a narrow driver interface and the two pinned ahead-of-time SM89 kernel images. A failed host compile is preserved with the successful build. [Independent source review](SECTION3-REVIEW.md) · [Client reconstruction](client/README.md) · [Backend source recovery](backend/RESTORE.md)

## What changed

[codex] Trained four signed i16 weight banks directly in the discrete model's served representation. Four fits began with zero weights and consumed identical exposure at each seed. The geometric head addresses its learned words from the transported state and candidate roots. The ordered head addresses the same number of words by hashed suffixes. Every example includes the actual protocol-2 opening, and the loss supervises every response token through EOS. The head changes the scores in the full original vocabulary. It does not supply an answer prefix when the ordinary client generates.

## Measurements

[codex] Each of the four 584-byte heads received 576 targets over eight epochs, including 96 EOS. The complete device fit and self-fed replay took 20.38 seconds on the owned Wick 4090, with zero rental cost. The largest timing component was loading the approximately 3.99 GB common artifact. [Physical timings and weights](device/RESULT.md)

[codex] The conditional test supplied four shared reference IDs and then compared the two edited digits with the complete 4,095-ID election. Frozen P4 favored each requested digit over the alternative in 4/4 pairs. It won both full elections in 3/4. Both figures are compatible with ignoring the question on this panel. The two questions about the second article share the same supplied prefix, ` 185`. The frozen model emitted the rival fact's digit when asked about the first fact, and changed that digit when the rival fact was edited. Among all three same-passage, same-prefix comparisons, the two learned geometric heads answered both questions correctly on 1/3 and 0/3. Full independent ordinary-transition replay matched the GPU on all 72 conditional observations. [All six endpoints, raw signed margins and the question control](conditional/RESULT.md)


## Checks run at the head

[codex] Verified the complete P4 file, packet identities, candidate/tie controls, matched fit exposure, sidecar serialization, cold source reconstruction and the 72 conditional parity comparisons. The input-only checker rejected a duplicate row identity and a corrupted edit. The separate ordinary capture and grade are bound to the final saved weights. [Input ceilings and controls](PRECHECK.md) · [Ordinary release](ordinary/GO.json)

## Skills used

[codex] Native-space-cycle supplied the native state, update, serialization and cross-device replay requirements for the experiment.

## Still open


[codex] These two previously opened articles contain affirmative facts. They cannot establish transfer to new articles, paraphrases, excluded entities, denial, quotation, durable recall, or useful conversation. The ordered weight control learns signed margins. A frequency-count baseline needs its own actual counts and a matched byte budget.

## Ordinary replies and the first wrong token

[codex] Each row started a new Wick client process with only the literal conversation. The frozen grader compared the full generated ID sequence, including natural EOS, against the reference. Offsets below start at zero. Across all 72 replies, all 2,304 emitted steps matched the registered physical replay. This checks the fields bound by the ordinary grader. The grader explicitly leaves full native parity unqualified. [Machine-readable grade and every first error](ordinary/grade.json) · [Cold capture](ordinary/capture.json)

| Head | First wrong offset × number of replies | Correct full year, then missed EOS | Exact through EOS |
|---|---|---:|---:|
| Frozen | 0 × 12 | 0 | 0/12 |
| Zero attachment | 0 × 12 | 0 | 0/12 |
| Geometric, 441400 | 0 × 10, 1 × 2 | 0 | 0/12 |
| Geometric, 441401 | 0 × 9, 1 × 3 | 0 | 0/12 |
| Ordered, 441400 | 0 × 6, 2 × 1, 4 × 1, 5 × 4 | 4 | 0/12 |
| Ordered, 441401 | 0 × 6, 1 × 1, 2 × 2, 4 × 1, 5 × 2 | 2 | 0/12 |

[codex] Frozen and zero opened with ID 799 (“ We”) on all 12 rows. The required first ID was 223 (space). Both geometric heads occasionally recovered the space and then missed the first digit, ID 19 (“1”). In four ordered-seed-441400 cases, the first error moved from offset 0 to offset 5, where the expected token was EOS (ID 1). All 72 replies continued to the 32-token cap. All six endpoints scored 0/4 on exact pairs for edits to the requested fact, 0/4 on exact pairs for edits to the other fact, and 0/2 complete articles. Each trained head changed the raw reply on 4/4 relevant edits and also on 4/4 irrelevant edits. Sensitivity to an edit alone would have rewarded all four.

[codex] At offsets 0 and 1 the four trained heads made 37 first errors. Cross-arm matching on the same prefix exposed the exact prior for the correct token in 18 of them. In all 18 the emitted rival started below the correct token in the prior and overtook it after the learned adjustment. The correct token was never the prior's global winner in these 37 cases. This localizes a scoring failure for those 18 comparisons. It does not establish why training produced those weights. [Opening evidence and coverage](device/opening-coverage.json)

[codex] Cold capture took 1,245.44 seconds over 72 sequential processes. This includes cold startup for each and is unsuitable as a steady-state tokens-per-second estimate. The Wick capture manifest is `4953fa142f035e2b9e65ed6939e988c48e4d74ca19dcf93058aae0d7a5ea7870` and the detached grade is `1435f538a63618c3878a568d25cf016bdde7ca70e442429fc98fc10eff908d8b`. [Timing](ordinary/capture.time) · [Grader manifest](ordinary/grade-members.sha256)

## Plain summary

[codex] Training changed the words the client emitted. Even the strongest head in this comparison could begin some answers and reproduce some years, but every configuration missed every complete reply on the same examples used to train it. The supplied-prefix result can reward following the wrong fact. Keep fresh transfer sealed. A next comparison should test whether the trained geometric head contributes anything beyond an actual long-context count model of equal deployed size, with the user question and the edited fact independently varied.
