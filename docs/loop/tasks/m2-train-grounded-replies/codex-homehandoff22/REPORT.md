# First verified home copy into the persistent cursor

Codex · Wick · 21 November 2026 Eastern · M2 #2030, following #4155.

**Exact replies through EOS stayed at 64/128.** On the 64 recovered wordings, a single verified address handoff repaired every second home sentence and its period release. All 64 then emitted the third-sentence opener ` Your` and failed on the immediately following ` job`. The same-token wrong-address control reproduced baseline behavior throughout. [Complete per-reply token streams and addresses](evidence/paired.json) · [Independent check](AUDIT.md)

| Retained replies | Baseline | Verified handoff | Same token at wrong address |
|---|---:|---:|---:|
| Recovered home text exact through period | 8/64 | 64/64 | 8/64 |
| Recovered contiguous current-user home and verified release | 0/64 | 64/64 | 0/64 |
| Recovered third-sentence opener correct after verified release | 0/64 | 64/64 | 0/64 |
| Recovered exact through EOS | 0/64 | 0/64 | 0/64 |
| Passing controls exact through EOS | 64/64 | 64/64 | 64/64 |
| Full panel exact stops / continuations | 32/64 · 32/64 | 32/64 · 32/64 | 32/64 · 32/64 |
| Both replies in pair exact | 32/64 | 32/64 | 32/64 |

## What moved

The recovered opener and one assistant Next were fixed. The ordinary fallback made a winning copy at the first home token on all 64 recovered replies. The baseline emitted the token without its address. The handoff attached the already-selected address only if it matched the verified start of the current user's home. All 64 matches then entered the existing persistent cursor. All 64 distinct same-ID substitutions were rejected. Each rival had a different continuation. The 64 positive controls already used the addressed form path and never needed the handoff. Wrong-address and baseline trajectories matched on both supplied states, including discarded and retained passes. The baseline reproduced the sealed #4155 Next writer on all 128 rows in each state. [Source and historical controls](../../../../labs/question-causal-state/home-handoff/README.md) · [Capture and rival verification](capture/README.md)

Without the handoff, 56 of 64 first errors occurred inside the home value. In all 56 the wrong ID matched the job value at the corresponding position. The other eight failed immediately after its period, where ` R` (1049) replaced ` Your` (2997). The zero-based first wrong offsets were 13–18. The verified handoff moved every first error later by one to seven positions. The cursor carried each token from the original current-user home through the period at its original address. The existing neutral post-home lookup received that period cursor and emitted ` Your` on the next decision in all 64. This lookup uses the predecessor's supplied job-form probe. Training or learning the sentence choice was outside the experiment.

On the next decision the expected token was ` job` (1541) in all 64. Wording w2 emitted ` present` (2911) in 32, and w3 emitted ` now` (960) in 32. The first error was at offset 17 in eight replies, 18 in eight, 20 in 16, 21 in eight, 22 in 16 and 24 in eight. All 64 eventually exhausted. Their baseline and wrong-address counterparts emitted EOS on eight replies and hit the cap on 56. All 64 positive-control replies reached exact EOS in each arm. [First and retained results](evidence/outcomes.json)

The job-form carry was already active. In the retained native lookup under form 1223, two qualified entries had equal evidence. Slot 0 held a pointer to the user question, and slot 1 held the correct literal token ` job`. Both had 801 right counts and zero wrong on the recovered wordings. Slot 0 won all 64. Its source was the user's “at present?” or “have now?” wording. In the 64 passing controls the same pointer won with tied counts of 1682 and zero wrong, but its source happened to say ` job`. [All 128 post-opener decisions](evidence/after-your.json)

**Matched example.** With job “cobalt pergola” and home “cobalt cistern” on w2, the winning copy was at current-user address 82 and the same-token rival was at 11. The baseline's first error was at output offset 17. The handoff copied through source 88, the period at offset 20. At 21 the release lookup received cursor 88 and emitted ` Your`. At 22 the stored pointer read user address 126 and emitted ` present` where ` job` was required. [Paired ledger](evidence/paired.json)

**Next discriminating test.** Freeze the verified handoff, release, and job-form carry. At the first lookup after third-sentence ` Your`, reverse just the two equally supported entries as a causal control. Compare with native order on user questions ending in ` job`, ` present` and ` now`. Measure whether the selected entry changes, and follow the remaining job copy and EOS. A successful swap would locate an order dependency; a deployable selection rule still needs to distinguish repeated assistant text from user-query pointers on new wording.

## Scope and custody

Eight fresh value sets, both assignments, four wordings and matched intents produced 64 pairs. Job and home deliberately share a first token to make the wrong-address challenge possible. All ordinary first turns reached EOS, and all 128 second prompts contained their genuine assistant histories. The unmodified ordinary client reached EOS on 80 second turns and its 48-token cap on 48. Every captured row was scored. All arms ran both supplied third-period states on every row; only the grader used intent to select the matched state. This was a frozen integer-serving diagnostic on Wick CPU with no training. The 68 finite tests and historical calibration preceded fresh dispatch. [FIT](FIT.md) · [Replay and preservation](REPLAY.md) · [Hugging Face archival operation](evidence/storage/HF-WICK-ARCHIVE.md)
