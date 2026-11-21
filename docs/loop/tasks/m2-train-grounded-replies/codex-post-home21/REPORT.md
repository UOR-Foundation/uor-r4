# [codex] The third-sentence request reaches 16 of 32 paired post-home queries via the next source token

**No three-sentence reply was exact through EOS.** Persistent home copy was exact through its period wherever the writer reached it. Of 64 fresh matched pairs on Wick, 32 reached that boundary on both requests. In 16 pairs the two queries were identical. In the other 16, only the token read immediately beyond the copied home period distinguished the row keys. Populating the EOS row made 32/64 two-sentence stops exact, up from 4/64. Populating the job row under an admitting mask gave all 32 reached extensions the right first token of their third sentence. All 32 then exhausted before emitting its second token. [Per-reply grades](evidence/grades.json) · [Full paired state](evidence/paired-state.json)

## Trace from the instruction to the lookup

Every pair uses the same two user facts, assignment, first prompt, and actual first assistant reply through EOS. The longer request inserts the same 22 tokens, “ Repeat the first job sentence exactly as the third sentence.” The reference uses the original job sentence for that third sentence. The source addresses are identical across each pair. All 128 conversations reached the second user turn; gold lengths including EOS were 15–18 and 22–27 for two and three sentences. The eight value pairs were new; four wording families were reused. [Capture and token alignment](capture/README.md)

* **At prompt reading**, all 64 pairs selected the same unpromoted lexical forms within the pair. The promoted forms also agreed. On all 32 pairs that reached release, the emitted prefix, packed history words at every recorded decision through release, retry flags, release mask and candidate form order matched. No emitted source read before release came from inside the inserted instruction. Native reply history starts empty at generation and records emitted tokens, folding a contiguous addressed copy into a copy symbol. The question contributes through the retained forms and any prompt reads. [Native transition and order](../../../../labs/question-causal-state/post-home-intent/README.md) · [Stage comparisons](evidence/state-overview.json)
* **w0, 16 reached pairs.** Both prompts put “Give …” immediately after the home fact. The copied period’s successor was ` G` (1155) on both sides. All ordered row queries matched, including tier, form ID and index, history, tail, empty-read bit and query stage. The additional instruction was present farther along the prompt.
* **w1, 16 reached pairs.** Immediately after the home fact, the shorter request had ` What` (1601) and the longer request had ` R` (1049), the first token of the inserted “Repeat …”. The lookup read this token from one address past the copied period. The tail changed in each of the seven own-form queries. Removing the tail made the full ordered queries identical. This shows exactly how one token of the instruction reached the query. A separate scoring check calibrated only on the preceding panel identified the correct label on 32/32 fresh **replies** in w1 from either lookahead or the full key. It abstained on all 32 w0 replies because both labels had the same historical signatures. History alone and forms alone were ambiguous on all 64 reached replies. This transfer is limited to reused wording and placement. [Historical-signature transfer](evidence/transfer.json)
* **w2 and w3, 32 pairs.** Neither request reached the home lookup. Immediately after the job period both needed ` You` (617) at offsets 7–9. On each intent, 28 emitted newline (201) and four emitted EOS (1). No post-home row control can change that earlier error.

## What the populated native rows selected

Both transient rows used the actual own-row history, tail and retry bit, with native support 2 and wrong count 0. Form 1223 carried the source-less native job opener ` Your` (2997); on all 64 reached prompts its binding matched the existing opener of the first job sentence. Form 9 carried native EOS (1). Form 9 is a general turn frame, so planting EOS there supplies a terminal candidate. Both frozen D11 tables and all subsequent native transitions stayed fixed. The “nothing remains” filter admits only EOS candidates; neutral admits ordinary eligible candidates. Every arm ran on every prompt without the request label. All 64 eligible placements per installed row succeeded. [Policy definitions and typed entries](../../../../labs/question-causal-state/post-home-intent/README.md)

| Policy at home release | Native result on the 64 reached replies | Exact two-sentence stops | Exact three-sentence continuations |
|---|---|---:|---:|
| Original vacancy, nothing-remains filter | Ladder | 4/64 | 0/64 |
| Original vacancy, neutral | Ladder | 4/64 | 0/64 |
| EOS only, nothing-remains filter | EOS, form 9 | 32/64 | 0/64 |
| Job only, nothing-remains filter | Job candidate vetoed, then ladder | 4/64 | 0/64 |
| EOS only, neutral | EOS, form 9 | 32/64 | 0/64 |
| Job only, neutral | ` Your`, form 1223 | 0/64 | 0/64 |
| Both rows, neutral, original priority | ` Your`, form 1223 | 0/64 | 0/64 |
| Both rows, neutral, reversed priority | EOS, form 9 | 32/64 | 0/64 |

No arm got both replies in any of the 64 matched pairs exact. The EOS controls gained 28 exact stops over baseline and made every reached continuation stop early. The neutral job controls lost the four baseline exact stops. Reversing the relative priority of the two equally supported rows flipped all 64 winners with the same underlying prompts and histories. The native chooser followed row order on this tie. [Full outcome table](evidence/outcomes.json) · [Job-only reads](evidence/job-neutral-reads.json) · [Reversed-order reads](evidence/both-neutral-reversed-reads.json)

## First wrong token

Offsets are zero-based. On the 32 reached stop requests, baseline emitted native ladder EOS correctly four times. Its other 28 first errors were at the home-period successor (offsets 14–17), ` G` or ` What` instead of EOS, 14 each. Both admitted EOS controls and EOS-first competition removed that error for all 28. An admitted job-first row emitted ` Your` instead of EOS on all 32 stops.

On the 32 reached third-sentence requests, the reference at that same boundary was ` Your`. Baseline first emitted ` G` (14), ` R` (14), or EOS (four). The job-only neutral and original-priority competition arms moved every first error **one position later**, to offsets 15–18. Expected ` job` (1541); actual **no emitted token**. Native decoding exhausted immediately after the source-less opener, with a null incoming cursor. It emitted no EOS there. The EOS-only and reversed-priority arms left the first error at the boundary, now always EOS. [Individual expected and observed IDs](evidence/grades.json)

For job “chalk nook” and home “rose pier”, the three-sentence baseline first returned ` R` at offset 14. Under the neutral job row it returned “ Your job is chalk nook. You live in rose pier. Your” and exhausted at offset 15. A populated opener therefore demonstrates a reachable native action. Sustaining the ordinary job form and re-entering the original job fact are separate downstream requirements to test. The input-side gap is distinct: the full row signature failed to distinguish half the reached pairs, and its successful half depended on lexical adjacency. [Paired input and source evidence](evidence/paired-state.json)

All builds and model runs used Wick. Fifty-six native tests passed. The historical baseline matched 8,484 predecessor steps, and clean builds reproduced every fresh raw output byte for byte. This is a frozen integer serving diagnostic with supplied addresses and transient test rows. [Independent FIT](FIT.md) · [Replay and archive](REPLAY.md)
