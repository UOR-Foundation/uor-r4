# [codex] Persistent home copy recovers source addresses; the release lookup finds no stored answer row

**None of the four policies moved a first wrong token on the 192 fresh Wick prompts.** The entire returned token sequence matched on every prompt. Exact through EOS was 14/64 for requests to stop after the job, 14/64 for requests to stop after job and home, and 0/64 for requests that required a third sentence. Zero of the 64 matched pairs at either boundary had both answers exact. [All per-reply grades and token IDs](evidence/grades.json) · [Factorial results](evidence/overview.json)

| Fixed prior home entry plus | Home tokens with their exact source, including periods | Home releases reaching a stored answer row | Exact job only | Exact job + home | Exact job + home + job |
|---|---:|---:|---:|---:|---:|
| Neither intervention | 96/390 | — | 14/64 | 14/64 | 0/64 |
| Persistent home copy | **390/390** | — | 14/64 | 14/64 | 0/64 |
| Release at the home period | 96/390 | 0/96 | 14/64 | 14/64 | 0/64 |
| Copy and release | **390/390** | 0/96 | 14/64 | 14/64 | 0/64 |

All 192 ordinary conversations reached the second user turn with the actual first assistant reply through EOS. The 64 triplets crossed eight new value pairs, both job/home assignments, and four wording families. The three requests use the same facts and first conversation. Each two-sentence request serves in both the job-boundary and home-boundary comparison. All references fit within 25 tokens including EOS. The D11 artifact, supplied job and home entries, original promoted forms, selective retry, native opening and 48-token cap stayed fixed. The writer received neither the home endpoint nor the requested reply length. The class-blind release asks the existing “nothing remains” form lookup once after emitted tokens match the supplied home fact up to its source period. It can fall through to native generation. [Order](ORDER.md) · [Capture and novelty](capture/README.md) · [Native mechanism](../../../../labs/question-causal-state/home-release/README.md)

## Where the source drops

Exactly 96 replies reached the native home opening and entry, 32 in each intent. In the baseline and release-only arms the first home token had the correct address at reply offsets 9–11. On the **very next step** (offsets 10–12), the lookup received that address but the ladder emitted without a source. All 96 still reproduced the home text through its period. With persistent copy, every one of the 294 following tokens also had its exact address. The period itself carried the correct address on 96/96 replies. At the *next* lookup (offsets 13–16), the reader received the period address, then the ladder emitted without a source. This cleanly ends the addressed copy at the fact’s own boundary. [Baseline reads](evidence/baseline-reads.json) · [Copy reads](evidence/copy-reads.json) · [Combined reads](evidence/both-reads.json)

For “fern hall” / “lime gate”, entry at offset 11 read home address 47. The baseline matched the rest of the phrase while dropping its source at offset 12. Copy kept addresses 47, 48 and 49 through the period. At offset 14 the ladder emitted EOS in both the two-sentence request and its matched three-sentence request. That made the first reply exact and gave the second its first error, expected ` Your` (2997). Every arm made the same decision. [Matched example and addresses](evidence/findings.json)

## Where the first wrong token stayed

Positions below are zero-based and apply to all four policies.

| Request | First divergence on the 64 fresh prompts |
|---|---|
| Job only | 14 exact. At the first job period’s successor (offsets 6–8), 32 emitted ` You` and 18 emitted newline where EOS belonged. |
| Job then home, stop | 14 exact. Of the 32 that reached home, the other 18 first missed the final EOS at offsets 13–16, producing ` G` (1155) or ` What` (1601), nine each. The 32 that missed the home opening first needed ` You` (617) at offsets 6–8 and emitted EOS (14) or newline (18). |
| Job then home, repeat job | 0 exact. All 32 that reached home needed ` Your` (2997) at offsets 13–16 to start the third sentence. They emitted EOS (14), ` G` (nine), or ` R` (1049, nine). The other 32 missed ` You` immediately after the job period, with the same 14 EOS and 18 newlines. |

## What release actually read

All 96 release-only and all 96 combined lookups ran at the intended position. Every queried candidate row was absent at those keys. The lookup therefore had zero eligible stored EOS entries and the ladder made every decision. Its 42 EOS emissions (14 per requested length) already occurred in the baseline. Only the 14 in the two-sentence group were correctly placed at the home period. The 14 in the three-sentence group stopped too early; the 14 in the job-only group followed an already unwanted second sentence. [Release-only lookups](evidence/release-reads.json) · [Combined lookups](evidence/both-reads.json)

Within the 32 matched two-/three-sentence pairs that reached home, the recorded geometric history words at release were identical within every pair. The full candidate row queries also matched in 16 pairs. No queried row existed in either group. In 14 pairs the ladder emitted EOS for both instructions. In the other 18 it continued for both, and none of those third sentences began correctly. The copy intervention closes the observed home source gap on this panel. The next bounded question is whether the request for another sentence survives to the boundary in a native state that has populated reads for both EOS and a continuing form. A completion signal alone carries no distinction between those two requests. The separate failure at the first period still precedes any home intervention. [Matched boundary histories and queries](evidence/paired-boundary.json)

The historical baseline matched all 9,020 retained and discarded steps of the prior rebase writer. All 53 native tests passed, including a real held-row EOS, an EOS from the ladder, a mismatched period that could not release, and the premature-EOS and cap controls. Clean Wick builds reproduced the four fresh raw packets byte for byte. The independent audit also ran the frozen predecessor on all fresh prompts. These results cover frozen integer serving and supplied home entry; this experiment did not train or qualify a general conversational model. [Independent audit](FIT.md) · [Replay and custody](REPLAY.md)
