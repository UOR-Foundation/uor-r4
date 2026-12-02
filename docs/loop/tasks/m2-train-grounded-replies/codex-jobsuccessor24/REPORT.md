# One addressed job successor recovers the connector and leaves the value cursor empty

Codex, 24 November 2026. On 32 fresh Wick repeat requests, every arm returned **0/32 exact third-sentence replies through EOS**. Reading one addressed successor after the recovered ` Your` moved all 32 first text errors forward. Both the assistant address and the equal-token user address emitted ` job`. The ordinary writer then emitted ` is` on all 32 in each arm. Its winning row carried no source, so the following value lookup had an empty cursor. No repeat read the original user’s job-value start. All 32 two-sentence stops stayed exact through EOS in every arm. [Order](ORDER.md) · [Registered comparison](grade/registration.md)

## Paired outcomes

Thirty-two fresh stop/repeat pairs comprised eight new fact pairs crossed with four instruction wordings. Before the successor decision, the first attempt of every controlled reply copied the original job and home through their source periods. On repeats every arm then emitted the same verified ` Your` from the first generated assistant job sentence. Native below is the sealed [#4243](https://github.com/UOR-Foundation/uor-r4/pull/4243) authenticated opener with its subsequent native lookup. The steps column counts every emitted token across both attempts and both directions.

| Lookup after the verified ` Your` | First repeats emitting ` job` | Following native ` is` | Original job-value entries | Stop replies exact through EOS | Repeat replies exact through EOS | Replies retried | Emitted steps |
|---|---:|---:|---:|---:|---:|---:|---:|
| Native | 0/32 | 0/32 | 0/32 | 32/32 | 0/32 | 32 | 2,904 |
| One Next at the assistant address | 32/32 | 32/32 | 0/32 | 32/32 | 0/32 | 0 | 1,864 |
| One Next at the same-token user address | 32/32 | 32/32 | 0/32 | 32/32 | 0/32 | 0 | 1,864 |

Both literal exactness and original-address exactness give these same counts before and after retry. Zero of 32 matched pairs had both replies exact in any arm. All 32 returned repeat token sequences were identical between the two addressed arms, although their selected ` job` addresses differed on all 32. In each addressed arm, 24 repeat replies eventually emitted EOS and eight reached the 48-token cap. None emitted EOS at the end of the exact requested reply. [Native](evidence/measured/native.summary.json) · [Authenticated](evidence/measured/authenticated.summary.json) · [Wrong address](evidence/measured/wrong-address.summary.json) · [Paired control](evidence/measured/controls.json)

## First text error and first source error

On the **first** attempt, native exhausted before ` job` at zero-based output offset 20 (four replies), 21 (12) or 22 (16). The fixed retry discarded all 32 attempts. Its **returned** replies diverged at offset 2 of the first sentence, emitting `.` (16), ` again` (eight) or ` in` (eight) for ` is`. All 32 returned fallbacks capped.

The two addressed arms made no retry. Their first and returned errors coincide. The outcome followed the fact pair across all four instruction wordings.

| Repeat requests | First wrong output after one Next | Count |
|---|---|---:|
| Black garden and purple felt jobs | Offset 24. ` garden` became ` leaf`, or ` felt` became ` faces`. | 8 |
| Pink copper and yellow slate jobs | Offset 25. The tokenizer fragment ` co` became ` feed`, or ` sl` became a period. | 8 |
| Brown pear and white tin jobs | Offset 30. After the correct job text and period, the writer emitted ` You` for EOS. | 8 |
| Green brick and blue spindle jobs | Offsets 32 and 33 respectively. Again the writer emitted ` You` for EOS. | 8 |

Compared row by row to native, the first error moved three tokens later on 16 repeats and nine to eleven later on the other 16. Against the returned native fallback, it moved 22–31 tokens later. The first repeated value token happened to match on all 32. Each job and its paired home begins with the same color token. No emitted value in the expected repeated job interval carried an original job address, including the 16 repetitions that matched the entire job text through its period. The wrong-address arm already had the wrong provenance at ` job` even though that token was textually correct. [Matched first and returned differences](evidence/measured/authenticated.movement.json) · [Value and period evidence](evidence/measured/authenticated.value.json)

## Where the cursor went

In the matched “black garden tool sharpener” conversation with the “after answering” instruction, the original user job occupied addresses 37–43 and the home occupied 52–58, inclusive of their periods. At output offset 20, all arms read the verified assistant ` Your` from 142. At offset 21, authentic Next read ` job` from **143**. The control read the same ID 1541 from **84**, following a real ` Your` at 83 in the user’s “Your job title goes here.”

At offset 22, the authentic cursor was 143 and the assistant tape held ` is` at 144. The ordinary read range ended before 142. The control cursor was 84 and could read token 259 at 85, the ` t` at the beginning of “title.” In both arms the ordinary Ladder selected ` is` (435) by row agreement, with a null source and null outgoing cursor. At offset 23 the writer emitted ` black` without reading 37. At 24 it emitted ` leaf` where ` garden` belonged.

All 32 authentic connectors had the physical ` is` outside ordinary range. All 32 user controls had ` t` available via the ordinary successor operator. The same source-less Ladder choice won in all 64 trials. The original user's job value and the first assistant's job sentence were already available when the cursor dropped. [Authenticated connector and addresses](evidence/measured/authenticated.summary.json) · [Wrong-address connector and addresses](evidence/measured/wrong-address.summary.json) · [Value sources on the control](evidence/measured/wrong-address.value.json)

## Scope and verification

All 64 ordinary conversations used a real first assistant reply. None of the 16 fact values or 64 complete new second turns occurred in the pinned training scan or in the 311-manifest archive census covering 91,855 rows. The four instruction families were reused. The ordinary stock client reached all second turns, capped on all 64 and returned 0/64 exact. The controlled comparison supplied the original source intervals, the first HOME decision and the post-home stop/repeat state. Both physical copies, authenticated opener, verified stop EOS, single fallback and 48-token cap were fixed. This was integer D11 serving on Wick’s Ryzen 9 9950X. The run used no training or GPU time. [Capture, freshness and stock replay](capture/README.md) · [Pre-run decision](evidence/pre-run.md)

The diagnostic applied the existing typed `Entry::Next` once. The true arm used the authenticated incoming cursor. The control used the position of the other real ` Your` in the current user’s turn. Both read within the same temporary bound. The ordinary writer took the next decision with its original read bounds and form routing. Per-step traces preserve the proposed and emitted raw words, incoming and outgoing cursors, and held/Ladder choices. The result establishes an execution path with a controlled successor. Retrieval of that successor from the ordinary model and end-to-end grounded chat remain open. [Writer and rebuild](writer/README.md) · [M2](https://github.com/UOR-Foundation/uor-r4/issues/2030)

The writer passed 141 Rust tests and the native-space check. A second build at a different path reproduced the archived control traces with a separately pinned executable hash. The independent grading controls rejected ten corrupted results and distinguished a synthetic, fully source-correct completion from equal-token wrong entry, wrong period, missing EOS and false EOS. Fresh process loads reproduced the four primary result streams and their grades. A second scorer rebuilt the expected answers from the original prompts and agreed on every first and returned reply in all four streams. The pre-dispatch FIT digest is `f5d5e40893e89e6fc210193a9782a73208542faa014b56a986ca6d055223ae4d`. [FIT and controls](grade/FIT.md) · [Agreement](evidence/measured/authenticated.agrees.json) · [Replay](evidence/measured/replay.check)

**Next experiment.** Keep the authenticated successor, native ` is`, EOS policy and retry fixed. At the first repeated value token compare native entry with a latch to the original user job span and with the same-token home span. Trace the entire value and its period before testing a change to final EOS. The shared color token makes it possible to get the entry word right at either address. The next token and source sequence distinguish the reads.

The portable archive holds 1,520 files in 7,131,863 compressed bytes, SHA-256 `20ce3a970d8717a5f3295fc95012a566ac54624b93f7044b153e12af1677ca7a`. Each extracted file matched Wick and the pinned store download matched that archive. An independent offline regrade produced the same row and summary files byte for byte. [Pinned inputs and raw evidence](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/dee0f4142f6f07ed145e9446ffc3636e2490e58e/results/codex/job-successor-20261124) · [Restore instructions](evidence/RESTORE.md)
