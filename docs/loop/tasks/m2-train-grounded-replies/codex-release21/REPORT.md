# [codex] Clearing the completed value cursor did not separate stop from continue

On Wick, the value-complete signal changed **zero of 128 retained token sequences**. It produced 6/64 exact stop replies and 0/64 exact continuation replies, the same as the frozen combined-copy baseline. The signal fired on 96 retained replies. At every one of those decision points the writer fell through to the native suffix ladder. The ladder selected the same next token on both members of all 48 eligible stop/continue pairs.

## Where the first wrong token occurs

| Request and arm | Reached question | First sentence exact through period | Correct next token after that period | Complete reply exact through EOS |
|---|---:|---:|---:|---:|
| Stop, combined baseline | 64 | 48 | 6 | 6 |
| Stop, native release signal | 64 | 48 | 6 | 6 |
| Stop, forced EOS control | 64 | 48 | 48 | 48 |
| Continue, combined baseline | 64 | 48 | 0 | 0 |
| Continue, native release signal | 64 | 48 | 0 | 0 |
| Continue, forced EOS control | 64 | 48 | 0 | 0 |

* **Stop.** Baseline and signal matched through the job period on 48 requests. Six emitted EOS (ID 1) exactly there. The other 42 emitted newline (ID 201) in place of EOS, at zero-based offsets 8–12. Those six exact replies cover two swapped job values, “plum bell tower” and “plum bookcase”, across three wordings. Forcing EOS recovered exactly the other 42.
* **Continue.** On the 48 replies that matched the first sentence, the required next token was ID 617, “ You”, the opening of “ You live in <home>.” The first mismatch was immediately after the period at offsets 7–12: 42 emitted newline and six emitted EOS. The forced arm emitted EOS in all 48. On those 42 newline rows, the baseline and signal actually generated a new `Assistant:` marker. Twelve then produced the correct home sentence after that marker, but all twelve continued without a terminal EOS. None qualified as exact under the specified reference.
* **Before release.** The 16 pairs sharing the familiar final question “What is my current job?” first failed at offset 2, where the reference required “ is”. The stop prompts emitted a period and the continue prompts emitted “ question”. None armed retained release. All 32 remain in the denominators. Their differing output shows that matching the final question did not make the two prompts identical to the writer.

For the matched pair with job **ivy pavilion** and home **ivory trestle**, the writer produced “ Your job is ivy pavilion.” in both cases. At offset 11, stop required EOS and continue required “ You”. Baseline and signal emitted newline in both, then produced “Assistant: You live in ivy pavilion.” The forced control made the stop reply exact and ended the continuation reply before the required second sentence.

Across all four wording families, baseline and signal had **6/128 exact**, and the unconditional control had **48/128 exact**. Each arm scored **0/64 pairs** with both replies exact. Forcing a stop makes the unconditioned aggregate look better while leaving every two-sentence request wrong. [Per-reply first offsets, IDs, pieces and text](evidence/grades.json) · [Per-intent and wording counts](evidence/summary.json)

## What the signal reached

The diagnostic latches one completion bit only when the existing combined-copy path actually copies its terminating period. For the next native lookup it clears the incoming source cursor; the period's token and address remain in the writer history. The same frozen D11 makes the next choice, including EOS or exhaustion. No signal bit is inferred from a reference or request label. The forced control preserves the baseline lookup and replaces a non-EOS proposal with EOS at that single decision. The home continuation itself is left to the existing writer.

Both baseline and signal made 96 retained release decisions, with 12 EOS and 84 newline proposals. All used native step kind 2 (ladder) and no held form. The form lookup runs before that fallback. The fallback calls `ladder.next` on the local token window, without the source cursor. On these pairs, the source address was cleared at the intended step and the winning fallback still saw the same token context. No retained release decision exhausted or reached the cap with completion pending. The signal changed form rank, form ID and row tail on 32 **discarded** decisions; neither the emitted ID nor the source changed there. Each arm had 128 retained and 128 discarded passes. [Decision-by-decision trace](evidence/decisions.json) · [Native fallback](../../../../../crates/uor-r4-discrete/src/conjunction.rs) · [Instrument and guard](../../../../labs/question-causal-state/release-cursor/README.md)

## Evidence and scope

There were 64 matched pairs over eight new job/home value pairs, both assignments, and four pairs of wordings. Both requests contained the same home fact and required job first. Only continuation required a second sentence giving the home. All 128 ordinary client invocations reached the question after a genuinely generated assistant reply and EOS. No histories were supplied by hand. The fourth wording family was selected and separately sealed before fresh intervention results to test an identical familiar question ending with the intent cue earlier. All 128 original job spans were verified, including standalone tokenized spaces. The unit supplies the already calibrated job role and original entry address, keeping D11, form promotion and combined copy fixed.

All model runs and builds ran on Wick. The old combined executable matched the new baseline on every pass and raw step. Forty-one reader-runtime tests passed. The historical control changed actual native proposal tokens, establishing that clearing the cursor can affect the writer; this fresh result is specific to these requests and this encoding of completion. The independent audit verified the timing, native proposals, cap, exhaustion, retries and all exactness decisions. The scorer recognized genuine one- and two-sentence token sequences and rejected premature EOS or missing terminal EOS in its bound-tokenizer control. A clean build reproduced the complete fresh prediction file byte for byte (SHA-256 `c548d96fd63bae640b1d7392263b70fdad692f1634def27e02fbc95cca48c745`).

[Original capture](capture/README.md) · [Common-ending capture](capture-familiar/README.md) · [Independent checks](FIT.md) · [All native trace words](evidence/steps.jsonl) · [Reproduction](REPLAY.md) · [Wick run pins](evidence/run.sha256)

## Next experiment

Keep the fixed copy and punctuation release. At the following **form lookup**, record the actual held-form candidates, their read failures and the remaining requested role. First supply “no remaining fact” versus “home remains” as a controlled input for that one decision, with a swapped-role control, and score both members of each pair. That separates lack of a usable EOS/home transition from loss of the request during copying. If the supplied role separates the two requests, test deriving it from the user question; the current experiment establishes neither ability.
